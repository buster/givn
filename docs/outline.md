# Outline addon

**TL;DR:** The `outline` addon is enabled by default and produces an advisory report for production Rust, Python, Java, TypeScript, and JavaScript. Read a unit's outline (a per-component call tree of method declarations, signatures, and calls, without bodies or data) to explain its responsibility and call order. Use it once per behavior batch during REFACTOR for changed supported components and relevant neighbors, and reuse relevant reports during review. Metrics are hints.

> **Advisory boundary.** The report never blocks review or archive and changes no exit code. It needs no per-unit verdict, metric waiver, second reviewer, or justification artifact, and it stores no baseline, watchlist, cache, or classification history. The blocking outline gate of earlier releases is retired. The schema, thresholds, and classifications may change; the report is not a product guarantee.

## Outline comprehension: the core idea

The addon is not a size counter. A reader given only a unit's outline should be able to state (a) what the unit is responsible for and (b) why its calls happen in that order. That is the comprehension test: state the responsibility in one sentence and the ordered call flow from declarations, signatures, and call order alone, without bodies or comments.

The names are the contract. Unit and type names, method names, parameter names and types, return types, and called type names state the domain operation in the project's vocabulary. A generic or machinery name where a domain noun exists (`handle`, `process`, `data`, `item`, `manager`, `util`, `helper`) is a readability finding. A clean metric never excuses an unreadable outline.

The outline judges the operation narrative and its signature vocabulary, not data-model completeness: fields and enum variants are absent, so a complete data model is not visible here.

## What the report contains

The outline lists the unit's method declarations and signatures, their order, and the calls each method makes. The unit is the root: every method is a first-level branch, and same-unit calls nest under their caller. A call to another component is a leaf tagged with the target component; its callee's calls stay in that component's outline. The report never prints reverse callers. Data (fields and enum variants) is not part of the outline, and neither are method bodies or comments. `givn outline report` prints the outline for every unit; `--json` keeps the flat per-unit methods and their call-resolution labels under `units[].outline`. The nested tree is the human rendering, not the JSON shape. Human text is the default; `--json` emits schema version 5; `--out` writes the selected form to a path, and nothing else is written.

Example, abridged from the report:

```text
WITHIN-LIMITS type  src/engine.rs  type:src/engine.rs::Engine within-limits
  outline:
    method [public] fn build(&self) -> Engine
      -> [same_file, private, Engine] validate
      -> [same_file, private, Engine] compile
      -> [same_file, public, module] normalize
    method [private] fn validate(&self) -> Result<()>
    method [private] fn compile(&self) -> Engine
  metrics (hint): code lines 120; methods 3; public methods 1; fields 0; LCOM4 1; tight class cohesion 1.000; method complexity 4; method nesting 2
```

The names and call order state the unit's job: build an `Engine` by validating, then compiling, with normalization delegated to the module component `module:src/engine.rs`. The metric line is support, not the point.

### Reading the call tree

- The unit is the root. Every method is a first-level branch, in the outline's order.
- A same-unit call nests under its caller. A call to another component is a leaf tagged with its resolution, the target's visibility, and its component, for example `-> [same_file, public, module] normalize`. A same-unit method implemented in another file is labelled `project_other_file` and still nests, because nesting follows unit membership, not the file label. Its own calls are in the target component's outline, not here.
- The tree is forward-only. It never prints callers; there is no reverse index. To answer "who calls this private method?", read the caller's component.
- A method's calls are deduplicated and kept in source order. A recursive edge prints `[cycle]` instead of expanding without end.
- `[ambiguous]` means the name matched more than one compatible method, so the edge is not expanded. Calls to functions outside the analyzed sources are omitted.
- `[name_only]` means a unique project method has this name, but the receiver type is unknown, so the report does not claim the call is resolved. It keeps the candidate target for inspection and is always a leaf; it never nests and never joins methods for cohesion.

Calls are resolved by call shape, not name alone, for every supported language. A free function call with no qualifier can target a module function; a qualified call (`Type::method`, `crate::module::function`) must match that owner; a method call must match `self`/`cls` or a named receiver. A method call on an unknown receiver stays `name_only`; several compatible candidates are `ambiguous`; an explicit qualifier that contradicts the only candidate is `external`. `same_file` means the target is declared in the caller's file, not necessarily the same unit. Rust also visits expression-list macro arguments (`format!`, `println!`, `vec!`), so a call inside `format!` belongs to the enclosing method. The JSON labels are `same_file`, `project_other_file`, `name_only`, `ambiguous`, `dynamic`, and `external`; each JSON call also names its `target` when one is resolved or is the unique name-only candidate.

### Metrics are hints

Metrics find candidates for a reviewer's attention, but they do not decide. Both directions are valid:

| Outline | Metrics | Interpretation |
|---|---|---|
| Readable | clean | No structural concern. |
| Readable | flag | The outline explains the shape; the metric is a hint. |
| Unreadable | clean | The responsibility or call order is still unclear. |
| Unreadable | flag | The metric and the outline agree that the shape needs attention. |

An unreadable outline is a prompt to improve the code. The implementer fixes the unit in REFACTOR; if the unit cannot be fixed within the batch, the reviewer records a substantive readability finding. The report supplies no verdict; the review finding is about the changed code and can reject PASS until the unit is made readable.

## Workflow

### Once per behavior batch

During REFACTOR, generate one report for the changed supported components and their relevant neighbors. Ask the substantive questions against the outline: does each changed unit have one cohesive responsibility; is its public surface narrow enough; does dependency direction point toward stable contracts; is the decomposition understandable in method names and call order? Confirm suspected concerns against the source. Reuse the report until later structural changes make it stale. The canonical REFACTOR cadence is owned by `givn instructions steps`; review refers to this evidence and does not trigger another audit loop.

Unsupported production languages receive direct source assessment using the same questions.

### Review

Final review reuses relevant outline reports from implementation while they are current and reruns only when structural changes make the evidence stale. The outline supports a source-confirmed architecture review. A report that could not cover some components is disclosed and assessed from source. The review procedure is owned by `givn instructions review`; this page owns the report's scope and limits.

| Phase | Produced by the addon | Checked by the addon |
|---|---|---|
| Proposal / design | Nothing automatic. You may run the report as evidence. | Nothing. |
| Implement / REFACTOR | One advisory report per behavior batch for changed supported components and relevant neighbors. | Nothing. |
| Review | Reused reports as context for substantive architecture review. | Nothing. |
| Archive | Nothing new. | Nothing. |

### Guidance is served only when enabled

The steps REFACTOR block and the review advisory block render only when the `outline` addon is enabled. With the addon disabled, no served instruction and no generated skill carries outline guidance, and the review template carries no outline verdict phrase. Project instruction overrides remain the project's responsibility.

## Source scope

| Aspect | Rule |
|---|---|
| Files | Production `.rs`, `.py`, `.java`, `.ts`, `.tsx`, `.js`, `.mjs`, and `.cjs` under `src/` (or explicit `--path` roots); `src/bin/**` is included. |
| Excluded roots | `tests/`, `benches/`, `examples/`, `target/`, and Python cache, virtualenv, build, and dependency directories (`__pycache__`, `.venv`, `venv`, `.tox`, `.mypy_cache`, `.pytest_cache`, `build`, `dist`, `node_modules`). |
| Excluded test source | `#[cfg(test)]` items; Python `test_*.py` and `*_test.py`; Java test and build roots; TypeScript and JavaScript test, spec, build, and dependency roots (`*.test.js`, `*.spec.js`, and the `.mjs`/`.cjs` forms). |
| Units | A type (struct, enum, trait, union, or type alias) or a module, with its methods. A unit with no methods has an empty outline and no special obligation. |
| Type metrics | Over 500 code lines: a trait or a type with more than 50 public methods is `interface`; a struct or enum with at most one method is `data-only`; LCOM4 over 2 or TCC below 50% is `god-type`; otherwise `cohesive-large-type`. |
| Module metrics | Over 1,000 code lines is `module`; 500-1,000 with at least two declared types is `multi-type-module`; 500-1,000 otherwise is `module`. A module outline lists its member types as type items, interleaved with its free functions in source order. |
| Method metrics | Over 100 code lines or over 50 flow complexity is a `method-length` finding. |
| Line accounting | A file's `code_lines` excludes inline `#[cfg(test)]` spans; a unit's `physical_lines` is the union of its own spans. Unit `code_lines` also excludes recorded test spans. |
| Signatures | Keep path segments, generic arguments, references, tuples, slices, arrays, and pointers; not reduced to the final path segment or a bare `Result`. |
| Unavailable measurements | `unavailable` in text and `null` in JSON, never zero. LCC is not implemented and is omitted; TCC is never relabelled as LCC. |
| Diagnostics | An unreadable file, parse failure, unsupported construct, or missing `python3` is reported by path and kind; the report continues with the analyzable units. A wholly unsupported unit is not classified and no data is invented. |

## Language scope

The addon analyzes production Rust, Python, Java, TypeScript, and JavaScript. This is the analyzer's present capability, not the guidance rule: guidance says supported and unsupported.

| Language | Adapter |
|---|---|
| Rust | In-process `syn`. |
| Python | A `python3` subprocess running a bundled standard-library `ast` extractor, started only when the report scope contains at least one `.py` file, so a Rust-only project never needs Python. The extractor parses source text; it never imports or executes project code. Python 3.10 or newer. |
| Java, TypeScript, JavaScript | In-process bundled Tree-sitter grammars. `.tsx` selects the TSX grammar; `.js`, `.mjs`, and `.cjs` use the JavaScript grammar. Class expressions and unnamed function expressions are reported as unsupported constructs, not units. |

| Input | Report |
|---|---|
| Supported file with an unsupported construct | Named in `unsupported` and reported; not a failure by itself |
| Supported file that cannot be parsed | Named as a parse failure; other units continue |
| Python file when `python3` is unavailable | Named `analyzer-unavailable`; the report continues |
| Non-source file under production roots | Ignored |
| Python test module (`test_*.py`, `*_test.py`) | Excluded as test source |
| Go or JSX production source | Not analyzed; assessment is source-based |

Python's dynamic nature limits the outline: a call through a dynamic attribute or an inferred type is not resolved precisely, so it appears as `name_only` when one project method has the name, and as `ambiguous` or `external` otherwise. Both analyzers use the same neutral resolver and tree renderer. Supporting another language needs another adapter behind the neutral `SourceAnalyzer` Component interface (ADR-074); no adapter pretends to understand another language's syntax.

## Limitations

- Structural call order is not a complete runtime trace; dynamic dispatch, macros, conditional compilation, and Python type inference leave edges uncertain or missing.
- `syn` cannot expand item-position macros or read non-UTF-8 files; those files are diagnostics and wholly unsupported units are never classified.
- Conditional code is counted as written: non-test `#[cfg(...)]` branches are counted together, and a parent `mod tests;` declaration's `#[cfg(test)]` is not propagated to its file.
- The report covers the project-root `src/` tree by default; other layouts name explicit `--path` roots. Workspace members outside the requested roots are not scanned.
- LCOM4 and TCC use visible, resolved same-unit edges only. Thresholds can produce false positives and false negatives; the outline, not the metric, decides what deserves attention.
- Metrics are not a project-quality score; two runs under different `rules_version` values are not directly comparable.

The current limits and deferred improvements are tracked in [chapter 11](arc42/11-risks-and-technical-debt.md).

## Enable and disable

```sh
givn addons disable outline        # opt out
givn outline report
givn outline report --json --out outline.json
givn outline report --path crates/app --path tools/check.py
givn addons enable outline         # opt back in
```

When disabled, `givn outline report` exits non-zero with the named reason. The served review guidance omits its advisory-outline section, and the implementation guidance's conditional REFACTOR sentence no longer applies; no other behavior changes. Givn itself does not depend on the report.

## References

- Report specification: [`givn/specs/assess-code-structure/outline-report.feature`](../givn/specs/assess-code-structure/outline-report.feature)
- Use-case contract: [`givn/specs/assess-code-structure/usecase.md`](../givn/specs/assess-code-structure/usecase.md)
- Neutral analyzer Component interface: [`docs/arc42/adr/ADR-074-neutral-source-analyzer-port.md`](arc42/adr/ADR-074-neutral-source-analyzer-port.md)
- Known risks and post-1.0 backlog: [`docs/arc42/11-risks-and-technical-debt.md`](arc42/11-risks-and-technical-debt.md)
- REFACTOR and review guidance: `givn instructions steps` and `givn instructions review`

*[Documentation index](INDEX.md)*
