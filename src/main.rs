use givn::{cli, history};

use std::path::PathBuf;

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum};
use clap_complete::{Shell, generate};

/// givn — from Given to done.
///
/// A single-binary, Gherkin-first spec-driven workflow tool.
#[derive(Parser)]
#[command(name = "givn", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scaffold givn/ and generate skills.
    Init {
        /// Overwrite existing files.
        #[arg(long)]
        force: bool,
        /// Do not enable addons.
        #[arg(long)]
        no_addons: bool,
        /// Agents to install skills to, comma-separated
        /// (e.g. `opencode,claude`, `omp`, `maki`, or `all`). Skips the interactive
        /// prompt. Only takes effect on fresh config creation (or with
        /// `--force`), same as the prompt it replaces.
        #[arg(long, value_delimiter = ',')]
        agents: Vec<String>,
        /// User interfaces to declare, comma-separated (`web`, `tui`, `cli`,
        /// `none`). Validated before the first write; skips the interface
        /// prompt. Only takes effect on fresh config creation (or with
        /// `--force`).
        #[arg(long, value_delimiter = ',')]
        user_interfaces: Option<Vec<String>>,
    },
    /// Create one attributed revision through the selected SCM backend.
    ///
    /// Records only the explicitly named paths and commits them.
    /// The managed attribution trailer is appended when the harness exports
    /// attribution context (GIVN_ATTRIBUTION_ACTIVE); otherwise the message
    /// is committed unchanged. Fails when the checkout has no pending
    /// changes or no backend owns the project.
    Commit {
        /// Revision message.
        #[arg(short, long)]
        message: String,
        /// Explicit paths to record; required.
        paths: Vec<String>,
    },
    /// Create a new change scaffold.
    New {
        /// Change identifier (kebab-case).
        id: String,
        /// Artifact ids to skip (comma-separated, e.g. `proposal,design`).
        /// Writes `.givn-skip` so `givn status` shows them as ⊘ skipped.
        #[arg(long, value_delimiter = ',')]
        skip: Vec<String>,
    },
    /// Show instructions. With an artifact id, prints that artifact's
    /// writing instructions (unchanged). Without one, prints context-aware
    /// generic guidance: what to run next, given the project's current state.
    Instructions {
        /// Artifact id (e.g. proposal, specs, design, tasks, review).
        /// Omit for context-aware generic guidance on what to do next.
        artifact: Option<String>,
        /// Change identifier.
        #[arg(long)]
        change: Option<String>,
        /// Output as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Static check of .feature files (syntax, @wip, delta tags). Runs NO tests.
    Lint {
        /// Change identifier — limit check to givn/<id>/specs/.
        #[arg(long)]
        change: Option<String>,
        /// Paths to check (default: all .feature files under givn/).
        paths: Vec<String>,
        /// Emit findings as a JSON array on stdout.
        #[arg(long)]
        json: bool,
    },
    /// Run an artifact's post hooks (e.g. the test suite via verify.command).
    Check {
        /// Artifact id whose hooks to run (default: all artifacts with output).
        artifact: Option<String>,
        /// Change identifier.
        #[arg(long)]
        change: Option<String>,
    },
    /// Show lifecycle state: artifact checklist, current stage, next required and optional steps.
    Status {
        /// Change identifier (default: all active changes).
        #[arg(long)]
        change: Option<String>,
        /// Output as JSON (machine-readable, for use by commands and scripts).
        #[arg(long)]
        json: bool,
    },
    /// Kokomo knowledge base: validate the vault under `knowledge/` and report
    /// discovery progress. Available while the `kokomo` addon is enabled.
    Kokomo {
        #[command(subcommand)]
        command: KokomoCommands,
    },
    /// Read the development record (ADR-073): one change's or topic's recorded
    /// entries — or, with the `ingest` subcommand, the agent intake that
    /// appends one reported payload's events.
    ///
    /// Reading never records: the read view and the `settings` mode query run
    /// without a recorder, so the store keeps exactly the lines it had. The
    /// intake records normally.
    History {
        /// The intake subcommand; without it the command is the read view.
        #[command(subcommand)]
        command: Option<HistoryCommands>,
        /// Change identifier — limit the read to that change.
        #[arg(long)]
        change: Option<String>,
        /// Ideation topic identifier — limit the read to that topic.
        #[arg(long)]
        topic: Option<String>,
        /// Emit the record as JSON (the machine-readable view).
        #[arg(long)]
        json: bool,
    },
    /// Render the development report (ADR-073) into one self-contained HTML
    /// document and print its path.
    ///
    /// Reading never records: this command runs without a recorder, so the
    /// store keeps exactly the lines it had.
    Timeline {
        /// Change identifier — report that change.
        #[arg(long)]
        change: Option<String>,
        /// Ideation topic identifier — report that topic.
        #[arg(long)]
        topic: Option<String>,
        /// Write the report here (default: `givn/history/reports/<change-or-topic-or-project>.html`).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Archive a completed change (gated: runs hooks of apply.requires artifacts).
    Archive {
        /// Change identifier.
        #[arg(long)]
        change: String,
        /// Stream every gate command's output with [HH:MM:SS] prefixes, so a
        /// hang is visible at the exact line it stopped on.
        #[arg(long)]
        verbose: bool,
    },
    /// Write an embedded default facet into the project for editing.
    Eject {
        /// Target to eject, e.g. "design:template", "skill:givn-propose", "manifest".
        target: String,
        /// Overwrite if the target already exists.
        #[arg(long)]
        force: bool,
    },
    /// Manage optional addon artifact sets (arc42, etc.).
    Addons {
        #[command(subcommand)]
        command: AddonsCommands,
    },
    /// README enforcement: deterministic completeness check.
    Readme {
        #[command(subcommand)]
        command: ReadmeCommands,
    },
    /// Regenerate generated skills.
    Skills {
        #[command(subcommand)]
        command: SkillsCommands,
    },
    /// Work with the permanent spec corpus: duplicate report, tree overview,
    /// lexical scenario search, and proposal routing.
    Spec {
        #[command(subcommand)]
        command: SpecCommands,
    },
    /// Re-render managed config scaffold, preserve user overrides, bump version.
    Upgrade,
    /// Measure code coverage for selected Gherkin scenarios.
    Coverage {
        /// .feature files or directories resolved relative to the project root.
        paths: Vec<String>,
        /// Boolean tag expression over feature and scenario tags.
        #[arg(long)]
        tags: Option<String>,
        /// Case-insensitive substring match against scenario titles (repeatable).
        #[arg(long)]
        title: Vec<String>,
        /// Knowledge record ID resolved to its linked acceptance criteria (repeatable).
        #[arg(long)]
        knowledge: Vec<String>,
        /// Print the JSON report.
        #[arg(long)]
        json: bool,
        /// Print the selected scenarios and level without running coverage.
        #[arg(long)]
        dry_run: bool,
    },
    /// Read the advisory code-structure report.
    Outline {
        #[command(subcommand)]
        command: OutlineCommands,
    },
    /// Start the product declared in the run block of givn/commands.yaml.
    Run {
        /// Caller-provided port, handed to the product through run.port_env.
        #[arg(long)]
        port: Option<u16>,
        /// Print one sh-eval-able start line without executing.
        #[arg(long)]
        print: bool,
    },
    /// Remove replaceable source and confirm the frozen Specification.
    Ise {
        #[command(subcommand)]
        command: IseCommands,
    },
    /// Request, approve, or reject human visual approval for a change.
    Visual {
        #[command(subcommand)]
        command: VisualCommands,
    },
    /// Sentinel default verify.command: prints setup guidance and exits non-zero.
    #[command(name = "missing-testrunner", alias = "missing-e2e-runner", hide = true)]
    MissingTestrunner,

    /// Write the four-count runner result to `GIVN_RESULT_FILE`.
    #[command(name = "test-result")]
    TestResult {
        /// Cucumber JSON report to read scenario outcomes from.
        #[arg(
            long,
            value_name = "PATH",
            conflicts_with_all = ["total", "passed", "failed", "skipped"]
        )]
        cucumber_json: Option<PathBuf>,
        /// Total scenarios executed.
        #[arg(long, required_unless_present = "cucumber_json")]
        total: Option<u64>,
        /// Passed scenarios.
        #[arg(long, required_unless_present = "cucumber_json")]
        passed: Option<u64>,
        /// Failed scenarios.
        #[arg(long, required_unless_present = "cucumber_json")]
        failed: Option<u64>,
        /// Skipped scenarios.
        #[arg(long, required_unless_present = "cucumber_json")]
        skipped: Option<u64>,
    },

    /// Sentinel default run.command: prints setup guidance and exits non-zero.
    #[command(name = "missing-run-command", hide = true)]
    MissingRunCommand,

    /// Generate shell completion script and print it to stdout.
    ///
    /// Add to your shell profile:
    ///   bash:  eval "$(givn completions bash)"
    ///   zsh:   eval "$(givn completions zsh)"
    ///   fish:  givn completions fish | source
    #[command(name = "completions")]
    Completions {
        /// Shell to generate completions for.
        shell: Shell,
    },
    /// Internal commit-attribution helpers used by generated integrations.
    #[command(hide = true)]
    Attribution {
        #[command(subcommand)]
        command: AttributionCommands,
    },
}

#[derive(Subcommand)]
enum AttributionCommands {
    /// Best-effort stamp of a Git commit message file.
    Stamp {
        #[arg(long)]
        message_file: PathBuf,
    },
    /// Convert a Claude Code Bash hook payload into an optional command update.
    ClaudePreToolUse,
}

#[derive(Subcommand)]
enum IseCommands {
    /// Remove the replaceable source from the working tree.
    Clean {
        /// Component paths: a tracked file or a directory's tracked files.
        paths: Vec<String>,
        /// Report the removal count without deleting anything.
        #[arg(long)]
        dry_run: bool,
    },
    /// Confirm the Specification stayed unchanged since a base revision.
    Check {
        /// The base revision the rebuild started from.
        #[arg(long)]
        since: String,
        /// Component paths that define the rebuild scope; omit for the whole
        /// system.
        paths: Vec<String>,
    },
}

#[derive(Subcommand)]
enum VisualCommands {
    /// Refresh `visual-diff.md` and write the pending visual approval request.
    Request {
        /// Change identifier.
        #[arg(long)]
        change: String,
    },
    /// Record an approved visual approval receipt for the pending request.
    Approve {
        /// Change identifier.
        #[arg(long)]
        change: String,
        /// Channel that recorded the decision (`agent-mediated` by default).
        #[arg(long, value_enum, default_value_t = VisualChannelArg::AgentMediated)]
        channel: VisualChannelArg,
        /// Optional decision note.
        #[arg(long)]
        note: Option<String>,
    },
    /// Record a rejected visual approval receipt for the pending request.
    Reject {
        /// Change identifier.
        #[arg(long)]
        change: String,
        /// Channel that recorded the decision (`agent-mediated` by default).
        #[arg(long, value_enum, default_value_t = VisualChannelArg::AgentMediated)]
        channel: VisualChannelArg,
        /// Optional decision note.
        #[arg(long)]
        note: Option<String>,
    },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum VisualChannelArg {
    #[value(name = "agent-mediated")]
    AgentMediated,
    Tty,
}

impl From<VisualChannelArg> for givn::visual::approval::ApprovalChannel {
    fn from(channel: VisualChannelArg) -> Self {
        match channel {
            VisualChannelArg::AgentMediated => Self::AgentMediated,
            VisualChannelArg::Tty => Self::Tty,
        }
    }
}

/// The `history` command's subcommands: the read view is the command itself.
#[derive(Subcommand)]
enum HistoryCommands {
    /// Read one reported payload from stdin (the agent intake) and append the
    /// events it accepts.
    ///
    /// `--with-full-content` raises this payload's effective capture mode to
    /// `full` for one invocation (`on`/`full` scope): the complete tool
    /// input/output, assistant/thinking text, prompts, and summaries the
    /// reporter sent, under the intake's content caps. It is ignored under the
    /// `off` mode with one warning and exit 0 — a durable privacy decision is
    /// never bypassed by a one-shot flag.
    Ingest {
        /// Raise this payload's effective mode to `full` (tests and manual
        /// capture); ignored under `off`.
        #[arg(long)]
        with_full_content: bool,
    },
    /// Map one raw harness hook payload from stdin (the process-per-hook
    /// entry point: the harness runs every hook as its own process, so the
    /// generated shim pipes its payload here).
    HarnessHook {
        /// The harness whose payload is read (`claude`).
        #[arg(long)]
        harness: String,
    },
    /// Report the project's resolved record mode and where it came from.
    ///
    /// Human output is `record mode: <mode> (source: <config|default>)`;
    /// `--json` prints `{"mode": …, "source": …}`. A read view: the query
    /// appends no `command` entry, so a reporter's mode discovery never
    /// changes the record.
    Settings {
        /// Emit the machine-readable payload.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum OutlineCommands {
    /// Analyse production sources and print the advisory report.
    Report {
        /// Emit the schema-v3 JSON document instead of human text.
        #[arg(long)]
        json: bool,
        /// Write the report to this path and print nothing on stdout.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Analyse this project-root-relative directory tree (repeatable);
        /// defaults to `src/`.
        #[arg(long = "path")]
        paths: Vec<PathBuf>,
    },
}

#[derive(Subcommand)]
enum AddonsCommands {
    /// List all available addons and their enabled/disabled status.
    List,
    /// Enable an addon in givn/config.yaml.
    Enable {
        /// Addon name (e.g. arc42).
        name: String,
        /// Operator override for an active change; requires an interactive terminal.
        #[arg(long)]
        operator: bool,
        /// Reason recorded with an operator override.
        #[arg(long)]
        reason: Option<String>,
        /// Change whose lock the override updates when several are active.
        #[arg(long)]
        change: Option<String>,
    },
    /// Disable an addon in givn/config.yaml.
    Disable {
        /// Addon name (e.g. arc42).
        name: String,
        /// Operator override for an active change; requires an interactive terminal.
        #[arg(long)]
        operator: bool,
        /// Reason recorded with an operator override.
        #[arg(long)]
        reason: Option<String>,
        /// Change whose lock the override updates when several are active.
        #[arg(long)]
        change: Option<String>,
    },
}

#[derive(Subcommand)]
enum SkillsCommands {
    /// Regenerate skills from current templates.
    Sync,
    /// Manage the configured skill/command install targets.
    Targets {
        #[command(subcommand)]
        command: TargetsCommands,
    },
}

#[derive(Subcommand)]
enum KokomoCommands {
    /// Validate frontmatter, IDs, wikilinks, ownership, and vaultdb schema.
    Check {
        /// Emit the validation report as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Report Kokomo discovery progress derived from the knowledge vault.
    Status {
        /// Emit the discovery state as JSON.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum TargetsCommands {
    /// Add agent target(s) to the existing selection in givn/config.yaml
    /// and sync. Only the `skills: targets:` line is touched.
    Add {
        /// Agents to add, comma-separated (e.g. `claude,agents`, or `all`).
        #[arg(value_delimiter = ',')]
        agents: Vec<String>,
    },
}

#[derive(Subcommand)]
enum ReadmeCommands {
    /// Report open placeholders, remnants, and managed-block damage; exit 1
    /// while findings remain.
    Check,
}

#[derive(Subcommand)]
enum SpecCommands {
    /// Report duplicate and related permanent scenarios.
    Duplicates {
        /// Output format.
        #[arg(long, value_enum, default_value_t = SpecFormat::Text)]
        format: SpecFormat,
    },
    /// Walk the permanent spec corpus by group: Actor/Goal per group,
    /// scenario and @e2e counts per capability, phrasing reuse ratio per
    /// group. Deterministic — no embeddings, no network, no score.
    Tree {
        /// Output format.
        #[arg(long, value_enum, default_value_t = SpecFormat::Text)]
        format: SpecFormat,
    },
    /// Lexical (not semantic) search over permanent scenario titles and
    /// step text — parsed from the AST, so docstring payload cannot create
    /// phantom hits. No ranking model, no fuzzy matching.
    Find {
        /// Substring to search for (case-insensitive).
        query: String,
    },
    /// Route a proposal against the permanent corpus: ranked
    /// EXTEND/NEW candidates with evidence. Advisory only — the decision is
    /// recorded in the proposal's Capability Routing table, never derived
    /// from this output at review time.
    Route {
        /// Active change whose proposal.md to route.
        #[arg(long)]
        change: Option<String>,
        /// Proposal file to route (alternative to --change).
        #[arg(long)]
        file: Option<PathBuf>,
    },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum SpecFormat {
    Text,
    Json,
}

fn main() {
    let matches = command_tree().get_matches();
    let command_name = matches.subcommand_name().unwrap_or("givn").to_string();
    let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());

    if let Err(error) = enforce_version_gate(&cli.command) {
        eprintln!("error: {error:#}");
        std::process::exit(1);
    }

    // The recording wrapper: one `command` entry per invocation, measured
    // around dispatch and written after it, best-effort (src/history.rs). It
    // is not entered at all for the two reading commands.
    let recorder =
        records(&cli.command).then(|| history::install(&command_name, &invocation_label()));
    let result = dispatch(cli);
    let (outcome, exit_code) = if result.is_ok() {
        ("ok", 0)
    } else {
        ("failed", 1)
    };
    let error_text = result.as_ref().err().map(|error| format!("{error:#}"));
    if let Some(recorder) = &recorder {
        recorder.observe_artifacts();
        recorder.finish(outcome, exit_code, error_text.as_deref());
    }

    if let Err(e) = result {
        eprintln!("error: {e:#}");
        std::process::exit(1);
    }
}

/// Whether this invocation records. The record's read views — `givn history`
/// without its intake subcommand, `givn history settings` (a reporter's cheap
/// mode query), and `givn timeline` — are deliberately not recorded: an
/// inspection that appended an entry about itself would put the newest entry
/// into every report it produced (design-review Q8). Every other command
/// records normally, the agent intake included — a reported payload is
/// activity Givn recorded on the agent's behalf.
fn enforce_version_gate(command: &Commands) -> anyhow::Result<()> {
    let scope = match command {
        Commands::Completions { .. } | Commands::Attribution { .. } => {
            givn::config::version::GateScope::Global
        }
        Commands::Upgrade => givn::config::version::GateScope::Upgrade,
        _ => givn::config::version::GateScope::Project,
    };
    let project_root = std::env::current_dir()?;
    givn::config::version::enforce(&project_root, env!("CARGO_PKG_VERSION"), scope)
}

fn records(command: &Commands) -> bool {
    match command {
        Commands::Timeline { .. } => false,
        Commands::History { command, .. } => {
            !matches!(command, None | Some(HistoryCommands::Settings { .. }))
        }
        _ => true,
    }
}

/// The invocation's own text (arguments after the program name), the command
/// entry's bounded subject label.
fn invocation_label() -> String {
    std::env::args().skip(1).collect::<Vec<String>>().join(" ")
}

/// The clap tree for this invocation.
///
/// A project that disables `ise` or `kokomo` must behave as if the command did
/// not exist: top-level help, `givn help`, `givn help <name>`, `givn <name>
/// --help`, parsing, and shell completions all treat the word as an
/// unrecognized subcommand. The addon-management surface is never touched. A
/// manifest read failure keeps the full tree so a broken configuration cannot
/// hide commands.
fn command_tree() -> clap::Command {
    let command = Cli::command();
    let Ok(manifest) = givn::config::overlay::load_effective() else {
        return command;
    };
    let command = if manifest.addons.ise {
        command
    } else {
        without_subcommand(command, "ise")
    };
    if manifest.addons.kokomo {
        command
    } else {
        without_subcommand(command, "kokomo")
    }
}

/// Rebuild a root command without one subcommand.
///
/// clap 4 has no remove-subcommand API. Reusing the derived root and renaming
/// the command to a hidden placeholder leaves a reachable name and leaks that
/// name into generated completions, so the root is reconstructed from its own
/// metadata and the surviving subcommand trees instead.
fn without_subcommand(command: clap::Command, removed: &str) -> clap::Command {
    let mut root = clap::Command::new(env!("CARGO_PKG_NAME"))
        .version(env!("CARGO_PKG_VERSION"))
        .subcommand_required(command.is_subcommand_required_set())
        .arg_required_else_help(command.is_arg_required_else_help_set());
    if let Some(about) = command.get_about() {
        root = root.about(about.clone());
    }
    if let Some(long_about) = command.get_long_about() {
        root = root.long_about(long_about.clone());
    }
    root.subcommands(
        command
            .get_subcommands()
            .filter(|subcommand| subcommand.get_name() != removed)
            .cloned(),
    )
}

fn dispatch(cli: Cli) -> anyhow::Result<()> {
    match cli.command {
        Commands::Init {
            force,
            no_addons,
            agents,
            user_interfaces,
        } => cli::init::run(force, no_addons, &agents, user_interfaces.as_deref()),
        Commands::Commit { message, paths } => cli::commit::run(&message, &paths),
        Commands::New { id, skip } => cli::new::run(&id, &skip),
        Commands::Instructions {
            artifact,
            change,
            json,
        } => cli::instructions::run(artifact.as_deref(), change.as_deref(), json),
        Commands::Lint {
            change,
            paths,
            json,
        } => {
            let code = cli::lint::run(change.as_deref(), paths, json)?;
            if code != 0 {
                std::process::exit(code);
            }
            Ok(())
        }
        Commands::Check { artifact, change } => {
            cli::check::run(artifact.as_deref(), change.as_deref())
        }
        Commands::Status { change, json } => cli::status::run(change.as_deref(), json),
        Commands::Kokomo { command } => match command {
            KokomoCommands::Check { json } => {
                let code = givn::kokomo::check(json)?;
                if code != 0 {
                    std::process::exit(code);
                }
                Ok(())
            }
            KokomoCommands::Status { json } => givn::kokomo::status(json),
        },
        Commands::History {
            command,
            change,
            topic,
            json,
        } => match command {
            Some(HistoryCommands::Ingest { with_full_content }) => {
                // The intake's machine contract: only an unreadable payload is
                // a non-zero exit, and the process exits before the recording
                // wrapper runs, so a refused payload records nothing.
                let code = cli::history::ingest(with_full_content)?.exit_code();
                if code != 0 {
                    std::process::exit(code);
                }
                Ok(())
            }
            Some(HistoryCommands::HarnessHook { harness }) => cli::history::harness_hook(&harness),
            Some(HistoryCommands::Settings { json }) => cli::history::settings(json),
            None => cli::history::run(change.as_deref(), topic.as_deref(), json),
        },
        Commands::Timeline { change, topic, out } => {
            cli::timeline::run(change.as_deref(), topic.as_deref(), out.as_deref()).map(|_| ())
        }
        Commands::Archive { change, verbose } => cli::archive::run(&change, verbose),
        Commands::Eject { target, force } => cli::eject::run(&target, force),
        Commands::Addons { command } => match command {
            AddonsCommands::List => {
                // A broken enabled addon exits 1 without being an error: the
                // listing itself succeeded (ADR-080).
                if cli::addons::run_list()? {
                    std::process::exit(1);
                }
                Ok(())
            }
            AddonsCommands::Enable {
                name,
                operator,
                reason,
                change,
            } => cli::addons::run_enable(&name, operator, reason.as_deref(), change.as_deref()),
            AddonsCommands::Disable {
                name,
                operator,
                reason,
                change,
            } => cli::addons::run_disable(&name, operator, reason.as_deref(), change.as_deref()),
        },
        Commands::Readme {
            command: ReadmeCommands::Check,
        } => {
            let code = cli::readme::run_check()?;
            if code != 0 {
                std::process::exit(code);
            }
            Ok(())
        }
        Commands::Skills { command } => match command {
            SkillsCommands::Sync => cli::skills::run_sync(),
            SkillsCommands::Targets {
                command: TargetsCommands::Add { agents },
            } => cli::skills::run_targets_add(&agents),
        },
        Commands::Spec { command } => match command {
            SpecCommands::Duplicates { format } => {
                cli::spec::run_duplicates(matches!(format, SpecFormat::Json))
            }
            SpecCommands::Tree { format } => {
                cli::spec::run_tree(matches!(format, SpecFormat::Json))
            }
            SpecCommands::Find { query } => cli::spec::run_find(&query),
            SpecCommands::Route { change, file } => {
                cli::spec::run_route(change.as_deref(), file.as_deref())
            }
        },
        Commands::Upgrade => cli::upgrade::run(),
        Commands::Coverage {
            paths,
            tags,
            title,
            knowledge,
            json,
            dry_run,
        } => cli::coverage::run(paths, tags, title, knowledge, json, dry_run),
        Commands::Outline { command } => match command {
            OutlineCommands::Report { json, out, paths } => {
                cli::outline::run_report(json, out, paths)
            }
        },
        Commands::Run { port, print } => std::process::exit(cli::run::execute(port, print)),
        Commands::Ise { command } => {
            let project_root = std::env::current_dir()?;
            let exit_code = match command {
                IseCommands::Clean { paths, dry_run } => {
                    cli::ise::clean(&project_root, &paths, dry_run)
                }
                IseCommands::Check { since, paths } => {
                    cli::ise::check(&project_root, &since, &paths)
                }
            };
            if exit_code != 0 {
                std::process::exit(exit_code);
            }
            Ok(())
        }
        Commands::Visual { command } => match command {
            VisualCommands::Request { change } => cli::visual::request(&change),
            VisualCommands::Approve {
                change,
                channel,
                note,
            } => cli::visual::approve(&change, channel.into(), note.as_deref()),
            VisualCommands::Reject {
                change,
                channel,
                note,
            } => cli::visual::reject(&change, channel.into(), note.as_deref()),
        },
        Commands::MissingTestrunner => cli::missing_testrunner::run(),
        Commands::TestResult {
            cucumber_json,
            total,
            passed,
            failed,
            skipped,
        } => {
            if let Some(path) = cucumber_json {
                cli::test_result::run_cucumber_json(&path)
            } else {
                cli::test_result::run(
                    total.expect("clap requires --total without --cucumber-json"),
                    passed.expect("clap requires --passed without --cucumber-json"),
                    failed.expect("clap requires --failed without --cucumber-json"),
                    skipped.expect("clap requires --skipped without --cucumber-json"),
                )
            }
        }
        Commands::MissingRunCommand => cli::missing_run_command::run(),
        Commands::Completions { shell } => {
            let mut cmd = command_tree();
            generate(shell, &mut cmd, "givn", &mut std::io::stdout());
            Ok(())
        }
        Commands::Attribution { command } => match command {
            AttributionCommands::Stamp { message_file } => {
                cli::attribution::stamp_message(&message_file)
            }
            AttributionCommands::ClaudePreToolUse => cli::attribution::claude_pre_tool_use(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_subcommand_removes_only_the_named_command() {
        let command = clap::Command::new("givn")
            .subcommand(clap::Command::new("ise"))
            .subcommand(clap::Command::new("addons"));
        let rebuilt = without_subcommand(command, "ise");
        let names: Vec<&str> = rebuilt
            .get_subcommands()
            .map(|subcommand| subcommand.get_name())
            .collect();
        assert_eq!(names, vec!["addons"]);
    }
}
