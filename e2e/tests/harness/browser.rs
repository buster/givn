//! The Rust side of the `@e2e` browser tier.
//!
//! One [`BrowserDriver`] owns the JSON-line driver process
//! (`e2e/browser/browser-driver.mjs`) for the scenario's lifetime: it spawns it,
//! sends one command at a time, and reads one reply. A non-zero driver exit, a
//! timeout, or an `{"ok": false, "error": …}` reply fails the step — it is
//! never turned into a skipped one — and the process is killed on drop, so a
//! stray browser cannot survive a failing scenario. The scenario's `TempDir`
//! removal is what deletes the report the browser read.

use std::fmt;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

/// How long one driver command may take before the step fails. Playwright's own
/// action timeouts are shorter; this one covers a driver that never answers at
/// all, which is the failure that must never become a skip.
const COMMAND_TIMEOUT: Duration = Duration::from_secs(60);

/// One canonical screen reference named by a `record visual reference` step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreenReference {
    pub screen: String,
    pub width: u32,
    pub height: u32,
    pub state: String,
    pub extension: String,
}

impl ScreenReference {
    /// Parse `docs/design/screens/<screen>/<size>--<state>.<ext>`.
    pub fn parse(canonical: &str) -> Self {
        let relative = canonical
            .strip_prefix("docs/design/screens/")
            .unwrap_or_else(|| panic!("canonical screen reference path: {canonical}"));
        let mut parts = relative.split('/');
        let screen = parts.next().unwrap_or_default();
        let filename = parts.next().unwrap_or_default();
        assert!(
            !screen.is_empty() && !filename.is_empty() && parts.next().is_none(),
            "canonical screen reference {canonical} must name <screen>/<size>--<state>.<ext>"
        );
        let (size, tail) = filename
            .split_once("--")
            .unwrap_or_else(|| panic!("canonical screen reference {canonical} has no size--state"));
        let (state, extension) = tail
            .rsplit_once('.')
            .unwrap_or_else(|| panic!("canonical screen reference {canonical} has no extension"));
        let (width, height) = size.split_once('x').unwrap_or_else(|| {
            panic!("canonical screen reference {canonical} has no <width>x<height> size")
        });
        let width: u32 = width.parse().unwrap_or_else(|_| {
            panic!("canonical screen reference {canonical} has an invalid width")
        });
        let height: u32 = height.parse().unwrap_or_else(|_| {
            panic!("canonical screen reference {canonical} has an invalid height")
        });
        assert!(
            !state.is_empty() && !extension.is_empty(),
            "canonical screen reference {canonical} has no state or extension"
        );
        Self {
            screen: screen.to_string(),
            width,
            height,
            state: state.to_string(),
            extension: extension.to_string(),
        }
    }

    /// The `<screen>/<size>--<state>.<ext>` path relative to a screen root.
    pub fn relative(&self) -> String {
        format!(
            "{}/{}x{}--{}.{}",
            self.screen, self.width, self.height, self.state, self.extension
        )
    }
}

/// The `@e2e` tier's browser driver: one `node` process, one browser, one
/// context, one page per scenario.
pub struct BrowserDriver {
    /// The `node` process running `e2e/browser/browser-driver.mjs`.
    child: Child,
    /// The driver's stdin: one JSON command per line.
    stdin: ChildStdin,
    /// The driver's replies, one JSON line each, in order.
    replies: Receiver<String>,
    /// The next command's id, so a reply can be matched to its request.
    next_id: u64,
}

// Two commands, `press` and `scroll_into_view`, have no scenario in the moved
// corpus yet; every other command is reached from `e2e/tests/steps/`.
#[allow(dead_code)]
impl BrowserDriver {
    /// Start the driver for one scenario: the repository's driver script, run
    /// with `node` resolved from `PATH` (the design does not pin Node).
    pub fn start() -> BrowserDriver {
        let package_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let script = package_dir.join("browser").join("browser-driver.mjs");
        let mut child = Command::new("node")
            .arg(&script)
            .current_dir(package_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap_or_else(|error| {
                panic!(
                    "start the browser driver {} (is `node` on PATH?): {error}",
                    script.display()
                )
            });
        let stdin = child.stdin.take().expect("the driver's stdin is piped");
        let stdout = child.stdout.take().expect("the driver's stdout is piped");
        let (sender, replies) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                match line {
                    Ok(line) => {
                        if sender.send(line).is_err() {
                            return;
                        }
                    }
                    Err(_) => return,
                }
            }
        });
        BrowserDriver {
            child,
            stdin,
            replies,
            next_id: 1,
        }
    }

    /// One command, one reply: returns the reply's `value`. A reply that is not
    /// `ok`, an answer that never comes, or a driver that died before answering
    /// panics — a failing step, never a skipped one.
    fn command(&mut self, command: &str, fields: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        let mut request = json!({ "id": id, "command": command });
        if let Value::Object(fields) = fields {
            for (key, value) in fields {
                request[key] = value;
            }
        }
        writeln!(self.stdin, "{request}")
            .unwrap_or_else(|error| panic!("send `{command}` to the browser driver: {error}"));
        self.stdin
            .flush()
            .unwrap_or_else(|error| panic!("send `{command}` to the browser driver: {error}"));
        let line = match self.replies.recv_timeout(COMMAND_TIMEOUT) {
            Ok(line) => line,
            Err(RecvTimeoutError::Timeout) => panic!(
                "the browser driver did not answer `{command}` within {}s",
                COMMAND_TIMEOUT.as_secs()
            ),
            Err(RecvTimeoutError::Disconnected) => panic!(
                "the browser driver exited before answering `{command}` ({}): {}",
                self.child
                    .try_wait()
                    .map(|status| status.map_or_else(|| "running".to_string(), |s| s.to_string()))
                    .unwrap_or_else(|error| error.to_string()),
                self.stderr_hint(),
            ),
        };
        let reply: Value = serde_json::from_str(&line).unwrap_or_else(|error| {
            panic!("the browser driver's reply is not JSON ({error}): {line}")
        });
        assert_eq!(
            reply["id"].as_u64(),
            Some(id),
            "the browser driver answered another command: {line}"
        );
        if reply["ok"] != json!(true) {
            panic!(
                "the browser driver failed `{command}`: {}",
                reply["error"].as_str().unwrap_or("no error message")
            );
        }
        reply["value"].clone()
    }

    /// The driver's own last words, for a failure message: the child's stderr is
    /// inherited, so the tail is already on the test output.
    fn stderr_hint(&self) -> &'static str {
        "(the driver's stderr is part of this output)"
    }

    /// Navigate to `url` — always a `file://` URL of the generated report.
    pub fn goto(&mut self, url: &str) {
        self.command("goto", json!({ "url": url }));
    }

    /// Resize the one context's page to a contract viewport. Never a second
    /// context: the scenario's state (zoom, open panel) survives.
    pub fn viewport(&mut self, width: u32, height: u32) {
        self.command("viewport", json!({ "width": width, "height": height }));
    }

    /// Click the element `selector` names — a real browser click.
    pub fn click(&mut self, selector: &str) {
        self.command("click", json!({ "selector": selector }));
    }

    /// Press `key`, optionally focusing `selector` first — the keyboard path
    /// (`Tab` reachability, `Enter`/`Space` activation, `Escape` closing).
    pub fn press(&mut self, selector: Option<&str>, key: &str) {
        self.command("press", json!({ "selector": selector, "key": key }));
    }

    /// The rendered text of the element `selector` names.
    pub fn text(&mut self, selector: &str) -> String {
        self.command("text", json!({ "selector": selector }))
            .as_str()
            .unwrap_or_else(|| panic!("the browser returned no text for {selector}"))
            .to_string()
    }

    /// How many elements `selector` matches — the DOM-level absence check.
    pub fn count(&mut self, selector: &str) -> u64 {
        self.command("count", json!({ "selector": selector }))
            .as_u64()
            .unwrap_or_else(|| panic!("the browser returned no count for {selector}"))
    }

    /// One attribute of the element `selector` names.
    pub fn attribute(&mut self, selector: &str, name: &str) -> Option<String> {
        self.command("attribute", json!({ "selector": selector, "name": name }))
            .as_str()
            .map(str::to_string)
    }

    /// Run `script` in the page and return its value — reading the state the
    /// page's own script produced (the visible range), never a fetch.
    pub fn evaluate(&mut self, script: &str) -> Value {
        self.command("evaluate", json!({ "script": script }))
    }

    /// Capture `path`: the driver settles the page first and disables
    /// animations, so the capture never depends on timing.
    pub fn screenshot(&mut self, path: &Path) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .unwrap_or_else(|error| panic!("create {}: {error}", parent.display()));
        }
        self.command("screenshot", json!({ "path": path.display().to_string() }));
        let bytes = std::fs::metadata(path)
            .unwrap_or_else(|error| panic!("read the capture {}: {error}", path.display()))
            .len();
        assert!(
            bytes > 0,
            "the browser wrote an empty capture: {}",
            path.display()
        );
    }

    /// Bring `selector` into view: the report's own scrolling, so a state that
    /// sits below the fold is the state a capture then shows.
    pub fn scroll_into_view(&mut self, selector: &str) {
        self.command(
            "evaluate",
            json!({
                "script": format!(
                    "document.querySelector({selector:?}).scrollIntoView({{ block: 'start' }})"
                )
            }),
        );
    }

    /// Whether evidence capture is enabled. The release workflow sets
    /// `GIVN_EVIDENCE_CAPTURE=0` while it verifies a release: captures carry
    /// measured durations and would otherwise dirty the tested tree with
    /// changes the release commit must not carry.
    fn capture_enabled() -> bool {
        std::env::var("GIVN_EVIDENCE_CAPTURE").ok().as_deref() != Some("0")
    }

    /// Record one canonical screen reference: set its declared viewport, scroll
    /// to the state's anchor when the screen declares one, and capture the
    /// change evidence under `evidence/visual/screens/`.
    pub fn record_visual_reference(&mut self, canonical: &str) {
        if !Self::capture_enabled() {
            return;
        }
        let reference = ScreenReference::parse(canonical);
        self.viewport(reference.width, reference.height);
        if let Some(anchor) = state_anchor(&reference.screen, &reference.state) {
            self.scroll_into_view(anchor);
        }
        self.screenshot(&screen_evidence_path(canonical));
    }

    /// Ask the driver to close its browser and exit.
    pub fn quit(&mut self) {
        let _ = writeln!(
            self.stdin,
            "{}",
            json!({ "id": self.next_id, "command": "quit" })
        );
        let _ = self.stdin.flush();
        let _ = self.child.wait();
    }
}

impl Drop for BrowserDriver {
    /// The scenario owns its driver: a failing step must never leave a browser
    /// behind, so the child is killed when the state that holds it is dropped.
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl fmt::Debug for BrowserDriver {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("BrowserDriver")
            .field("driver", &"e2e/browser/browser-driver.mjs")
            .field("pid", &self.child.id())
            .finish()
    }
}

/// The `file://` URL of one report inside the scenario's temporary project
/// root: the report is one self-contained file, so the browser needs no server.
pub fn file_url(path: &Path) -> String {
    let absolute = path
        .canonicalize()
        .unwrap_or_else(|error| panic!("resolve {} for a file:// URL: {error}", path.display()));
    format!("file://{}", absolute.display())
}

/// The declared visual state's anchor in the development-report screen.
fn state_anchor(screen: &str, state: &str) -> Option<&'static str> {
    if screen != "development-report" {
        return None;
    }
    Some(match state {
        "generated" => "#report-title",
        "opened" => "#report-title",
        "linked-group" => "#hybrid-ideation",
        "expanded" => ".phase-card[data-phase=\"implement\"] .phase-region",
        "selected" => "#lane-log-implement",
        "zoomed" => ".phase-card[data-phase=\"implement\"] .phase-region",
        "empty" => "#report-empty-state",
        "lifecycle-actions" => "#report-title",
        "machine-readable" => "#report-title",
        "reported-activity" => "#report-title",
        other => panic!("no state anchor is declared for development-report state `{other}`"),
    })
}

/// Resolve a canonical screen reference to its change evidence path.
///
/// A delta run (`GIVN_FEATURES=.../givn/changes/<id>/specs`) writes under the
/// active change's `evidence/visual/screens/`; the permanent corpus run falls
/// back to the gitignored `target/visual-evidence/` tree.
pub fn screen_evidence_path(canonical: &str) -> PathBuf {
    let reference = ScreenReference::parse(canonical);
    let features = std::env::var("GIVN_FEATURES").unwrap_or_default();
    let change = features
        .rfind("givn/changes/")
        .map(|at| &features[at + "givn/changes/".len()..])
        .and_then(|rest| rest.split('/').next())
        .filter(|id| !id.is_empty());
    let root = super::binary::product_root();
    match change {
        Some(change) => root
            .join("givn/changes")
            .join(change)
            .join("evidence/visual/screens")
            .join(reference.relative()),
        None => root
            .join("target/visual-evidence")
            .join(reference.relative()),
    }
}
