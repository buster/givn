Feature: Managed upgrade and legacy project migration

  @e2e @apply-a-managed-upgrade
  Scenario: A clean project without migration requirements receives one managed upgrade commit
    Given  a clean Git project with stale generated integration and a committed checkpoint
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  the project config identifies the current Givn version
    And  exactly one allowlist-only managed revision exists and no migration change is created
    And  no automatic configuration migration or embedded 0.x migration route is applied
    And  project specifications, extensions, and custom replacements are unchanged
    And  the terminal transcript is captured for this scenario

  @apply-a-managed-upgrade
  Scenario: An unclean project is protected from automatic migration commits
    Given  a Git project with uncommitted user changes
    When  the consumer runs `givn upgrade`
    Then  the command fails before changing project files and names the dirty paths
    And  no revision is created and user changes remain byte-for-byte unchanged

  @apply-a-managed-upgrade
  Scenario: Repeating the upgrade does not duplicate the migration
    Given  a disposable project fixture already prepared by the synthetic migration route from 1.0 to the simulated target 1.1
    And  the same synthetic route and target remain supplied through the test-only seam
    When  the consumer runs `givn upgrade` again
    Then  the command does not overwrite the migration change
    And  no second migration commit is created
    And  the command reports that the project is already prepared for migration

  @apply-a-managed-upgrade
  Scenario: A project outside Git is protected from a partial automatic migration
    Given  a project without either a Git worktree or a Fossil checkout
    When  the consumer runs `givn upgrade`
    Then  the command fails before changing project files
    And  the diagnostic explains that a version-controlled checkpoint is required

  @apply-a-managed-upgrade
  Scenario: An existing migration plan is never overwritten
    Given  a clean disposable project fixture with a synthetic 1.0 version marker
    And  a synthetic migration route to the simulated later target 1.1 is supplied through the test-only seam
    And  an existing migration proposal and design for that synthetic route
    When  the consumer runs `givn upgrade`
    Then  the existing proposal and design remain byte-for-byte unchanged
    And  the report identifies the existing migration change

  @apply-a-managed-upgrade
  Scenario: The migration change remains honest until the project review passes
    Given  a disposable project fixture with an automatically created migration change for the synthetic route from 1.0 to the simulated target 1.1
    And  that route and target were supplied through the test-only seam
    When  an LLM opens the migration change
    Then  the change asks for project-specific task derivation
    And  it does not contain a fabricated design-review pass
    And  it does not contain a fabricated implementation commit
    And  the normal Givn review and archive gates remain required

  @e2e @apply-a-managed-upgrade
  Scenario: A completed maintenance migration can be archived without a product specification
    Given  a completed no-behavior-change maintenance migration change prepared manually in a disposable project
    And  its review and archive gates are satisfied without a product specification
    When  the consumer archives the maintenance migration
    Then  the command reports that the maintenance migration was archived successfully
    And  the permanent specification tree contains no migration feature
    And  the terminal transcript is captured for this scenario

  @e2e
  Scenario: A consumer invoking a retired engine command is told it does not exist
    Given  an installed Givn binary
    When  the consumer invokes the retired `givn spec index` command
    Then  the command exits non-zero
    And  the error reports "spec index" is not an available command
    And  the error output stays free of "embedding" and "download" wording

  @apply-a-managed-upgrade
  Scenario: A clean Fossil project receives the same managed upgrade revision shape
    Given  a clean Fossil project with stale generated integration and a committed checkpoint
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports one allowlist-only managed check-in
    And  no migration change is created
    And  project specifications, extensions, and custom replacements are unchanged

  @apply-a-managed-upgrade
  Scenario: A Fossil project with uncommitted changes is protected from automatic migration commits
    Given  a Fossil project with uncommitted user changes
    When  the consumer runs `givn upgrade`
    Then  the command fails before changing project files and names the dirty paths
    And  no revision is created and user changes remain byte-for-byte unchanged

  @apply-a-managed-upgrade
  Scenario: A local-only upgrade publishes rule removals without AGENTS.md
    Given  a clean checkpointed project using local-only rules and a current-version configuration
    And  a tracked generated skill and a committed human-authored AGENTS.md
    When  the consumer runs `givn upgrade`
    Then  the command exits 0
    And  the managed revision removes the generated skill from tracking while leaving its refreshed skill on disk
    And  the revision does not modify AGENTS.md or human-authored instructions

  Scenario: The upgrade reports rules that survive in reachable history
    Given  a committed project root with givn/ initialised
    And  a generated rule committed in an earlier revision at ".opencode/skills/givn-propose/SKILL.md"
    When  the user runs `givn upgrade`
    Then  the command exits 0
    And  stdout contains "reachable revision(s) still contain a rule"

  Scenario: An upgrade reconciles full-copy guidance to the direction
    Given  a committed project root with givn/ initialised
    And  a tracked full-copy generated rule at ".opencode/skills/givn-propose/SKILL.md"
    When  the user runs `givn upgrade`
    Then  the command exits 0
    And  the revision shows ".opencode/skills/givn-propose/SKILL.md" rewritten to the direction

  Scenario: An upgrade leaves the project's extensions untouched
    Given  a committed project root with givn/ initialised
    And  the project records an extension for the proposal instruction
    When  the user runs `givn upgrade`
    Then  the command exits 0
    And  the upgrade revision carries no extension content
    And  the recorded extension is unchanged

  Scenario: A project-owned replacement stays byte-for-byte across an upgrade
    Given  a committed project root with givn/ initialised
    And  a project-owned replacement for the proposal instruction
    When  the user runs `givn upgrade`
    Then  the command exits 0
    And  the project-owned replacement is byte-for-byte unchanged
    And  the upgrade revision carries no injected text for the replacement

  @e2e
  Scenario: A consumer invoking the retired history rewrite command is told it does not exist
    Given  an installed Givn binary
    When  the consumer invokes the retired `givn rewrite-history` command
    Then  the command exits non-zero
    And  the error reports "rewrite-history" is not an available command

  @apply-a-managed-upgrade
  Scenario Outline: Pre-1.0 projects require manual transition instead of embedded migration plans
    Given  a clean "<backend>" project created with Givn "<version>"
    And  the project retains recognized retired configuration keys requiring manual transition
    When  the consumer runs `givn upgrade`
    Then  the report names 1.0 as the supported migration baseline and explains manual transition
    And  the report does not treat the 0.x version marker alone as an unsupported configuration format
    And  no embedded pre-1.0 migration route or aggregate plan is applied
    And  no automatic compatibility aliases convert absolute_mode, grill_me, or grill_with_docs
    And  project specifications and user-owned files are not destroyed
    Examples:
      | backend | version |
      | Git | 0.7.0 |
      | Fossil | 0.7.0 |
      | Git | 0.2.0 |

  @apply-a-managed-upgrade
  Scenario Outline: Unsupported old configuration is refused before upgrade writes
    Given  a clean checkpointed project with a 0.x version marker and "<configuration defect>"
    When  the consumer runs `givn upgrade`
    Then  the command refuses before changing project files because of "<configuration defect>", not the version marker
    And  the diagnostic identifies the malformed configuration or recognized retired keys
    And  the diagnostic explains manual communication_policy, challenge, and skills-only transitions where applicable
    And  no automatic configuration migration or compatibility alias is applied
    Examples:
      | configuration defect |
      | malformed configuration |
      | the recognized retired absolute_mode key |
      | the recognized retired grill_me key |
      | the recognized retired grill_with_docs key |

  @apply-a-managed-upgrade
  Scenario Outline: Upgrade failures report actual partial state and operator recovery
    Given  a clean checkpointed "<backend>" project ready for a managed upgrade
    And  the upgrade will fail "<failure>"
    When  the consumer runs `givn upgrade`
    Then  the command exits nonzero and names the failed operation
    And  the report identifies the checkpoint, completed writes, and revisions actually published
    And  the report accurately describes any best-effort restoration and the remaining partial state
    And  the report distinguishes pending work from completed upgrade work
    And  recovery guidance offers operator-controlled restoration or fix-forward from that checkpoint
    And  no automatic version-control reset, clean, or history rewrite is performed
    And  no complete rollback is promised
    Examples:
      | backend | failure |
      | Git | after some managed files are written |
      | Git | while publishing the managed revision |
      | Fossil | after some managed files are written |
      | Fossil | while publishing the managed revision |

  @apply-a-managed-upgrade
  Scenario Outline: Future supported migration routes remain reviewable
    Given  a clean checkpointed disposable "<backend>" project fixture with a synthetic 1.0 version marker
    And  a synthetic migration route to the simulated later target 1.1 is supplied through the test-only seam
    When  the consumer requests the managed upgrade to the simulated target
    Then  version detection selects the synthetic route from 1.0 to 1.1
    And  the migration plan records the actual managed upgrade revision
    And  no removed pre-1.0 route is needed to produce the plan
    Examples:
      | backend |
      | Git |
      | Fossil |

  @apply-a-managed-upgrade
  Scenario: Upgrade reconciles only recognizable generated commands to skills
    Given  a clean checkpointed project with recognizable generated legacy commands beside customized command replacements
    When  the consumer runs `givn upgrade`
    Then  recognizable generated legacy commands are removed without generating new command files
    And  selected targets receive thin skills directing authors to served instructions
    And  customized commands remain byte-for-byte unchanged and are reported for manual transition

  @apply-a-managed-upgrade
  Scenario: An upgrade writes and stages the Ise configuration when ise is effective and it is absent
    Given  a clean Git project with a committed checkpoint and ise effective and no Ise configuration
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  exactly one allowlist-only managed revision exists and no migration change is created
    And  the revision contains the path "givn/ise.yaml"
    And  the Ise configuration names keep, e2e, source, and default guidance
    And  the Ise configuration declares no e2e entry
    And  the Ise configuration declares no source entry
    And  the report names the Ise configuration as written
    And  the Ise configuration keeps exactly 6 paths
    And  the Ise configuration keeps "givn/commands.yaml"
    And  the Ise configuration keeps "givn/config.yaml"
    And  the Ise configuration keeps "docs/glossary.md"
    And  the Ise configuration keeps "docs/domain-model.md"
    And  the Ise configuration keeps "docs/arc42/02-architecture-constraints.md"
    And  the Ise configuration keeps "docs/arc42/03-context-and-scope.md"

  @apply-a-managed-upgrade
  Scenario: An upgrade preserves an edited Ise configuration
    Given  a clean Git project with a committed checkpoint and ise effective and a project-edited Ise configuration declaring guidance and default rebuild whose bytes are recorded
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  the revision carries no diff for the path "givn/ise.yaml"
    And  the Ise configuration bytes equal the recorded bytes
    And  the report names the Ise configuration as project-owned

  @apply-a-managed-upgrade
  Scenario: An upgrade writes no Ise configuration when ise is not effective
    Given  a clean Git project with a committed checkpoint and ise disabled and a leftover Ise configuration whose bytes are recorded
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  the revision contains no path "givn/ise.yaml"
    And  the Ise configuration bytes equal the recorded bytes

  @apply-a-managed-upgrade
  Scenario: Repeating an upgrade after the Ise configuration scaffold creates no second revision
    Given  a clean Git project with a committed checkpoint and ise effective and an upgrade-written Ise configuration with default guidance
    When  the consumer runs `givn upgrade`
    Then  the command reports the project is current
    And  no second managed revision is created
    And  the Ise configuration bytes are unchanged

  @apply-a-managed-upgrade
  Scenario: An Ise configuration scaffold write failure reports the path and the completed writes
    Given  a clean Git project with a committed checkpoint and ise effective and the path "givn/ise.yaml" is a directory
    When  the consumer runs `givn upgrade`
    Then  the command exits nonzero and names "givn/ise.yaml"
    And  the report identifies the completed writes and the checkpoint
    And  no complete rollback is promised

  @apply-a-managed-upgrade
  Scenario: An upgrade names the remaining built-in-core keys and the runner contract
    Given  a clean project whose configuration declares built-in-core addon keys
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  the report names each built-in-core key as built-in core and removable
    And  the report names the two-level runner contract and `givn instructions testrunner`

  @apply-a-managed-upgrade
  Scenario Outline: An upgrade without built-in-core keys adds no transition report
    Given  a clean project whose configuration declares no built-in-core addon keys
    And  the configuration version marker is "<marker>"
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  the report carries no manual 1.0 transition section
    Examples:
      | marker |
      | 0.9.20 |
      | 0.7.0 |

  @apply-a-managed-upgrade
  Scenario: A repeated upgrade still reports the remaining transition work
    Given  a clean project whose configuration declares built-in-core addon keys
    And  the managed files are already current
    When  the consumer runs `givn upgrade`
    Then  the command reports that the managed files are already up to date
    And  the report still names each built-in-core key as built-in core and removable

  @e2e @apply-a-managed-upgrade
  Scenario Outline: Instructions surface an unfinished 1.0 transition
    Given  a project whose configuration declares built-in-core addon keys
    And  the project has <active changes> active changes
    When  the user invokes `givn instructions`
    Then  the instructions name the built-in-core keys and the removal action
    And  the instructions name the two-level runner contract and `givn instructions testrunner`
    And  the terminal transcript is captured for this scenario
    Examples:
      | active changes |
      | 0 |
      | 2 |

  @apply-a-managed-upgrade
  Scenario: Instructions stay silent when no built-in-core key remains
    Given  a project whose configuration declares no built-in-core addon keys
    When  the user invokes `givn instructions`
    Then  the instructions carry no manual 1.0 transition advisory

  @apply-a-managed-upgrade
  Scenario: The machine-readable instructions path carries no transition advisory
    Given  a project whose configuration declares built-in-core addon keys
    When  the user invokes `givn instructions` as machine-readable output
    Then  the machine-readable report carries no manual 1.0 transition advisory

  @apply-a-managed-upgrade
  Scenario: An upgrade backfills default guidance into an existing Ise configuration without guidance
    Given  a clean Git project with a committed checkpoint and ise effective and a project-edited Ise configuration without guidance
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  the revision contains the path "givn/ise.yaml"
    And  the Ise configuration preserves the edited keep, e2e, and source entries and adds default guidance with comments
    And  the report names the Ise configuration as updated with default guidance

  @apply-a-managed-upgrade
  Scenario: An upgrade backfills the default rebuild setting into an existing guidance block
    Given  a clean Git project with a committed checkpoint and ise effective and a project-edited Ise configuration declaring guidance without default rebuild
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  the revision contains the path "givn/ise.yaml"
    And  the Ise configuration preserves the declared guidance values and adds the default rebuild setting with false
    And  the report names the Ise configuration as updated with default guidance

  @apply-a-managed-upgrade
  Scenario: A project below 1.1.0 receives a managed upgrade and a prepared visual migration change
    Given  a clean checkpointed legacy project with configuration version "1.0.0"
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  the project config identifies the current Givn version
    And  a separate prepared visual migration commit exists after the managed upgrade revision
    And  the visual migration change "migrate-visual-contract-1-1-0" exists
    And  the visual migration metadata records source version "1.0.0", target version "1.1.0", tool version "1.1.0", and the managed upgrade revision
    And  the prepared visual migration change has a proposal and a config lock
    And  no file under "docs/design" is created or changed
    And  no project specification, extension, or custom replacement is changed
    And  stdout contains "ACTION REQUIRED"
    And  stdout contains "Givn 1.1.0"
    And  stdout contains "legacy visual path"
    And  stdout contains "Prepared visual migration change"
    And  stdout contains "migrate-visual-contract-1-1-0"
    And  stdout contains "givn status --change migrate-visual-contract-1-1-0"

  @apply-a-managed-upgrade
  Scenario: Repeating the upgrade does not duplicate the prepared visual migration change
    Given  a clean checkpointed legacy project already prepared with visual migration change "migrate-visual-contract-1-1-0"
    When  the consumer runs `givn upgrade` again
    Then  the command does not overwrite the visual migration change or its metadata
    And  no second migration commit is created
    And  the command reports that the project is already prepared for migration
    And  stdout names "migrate-visual-contract-1-1-0"

  @apply-a-managed-upgrade
  Scenario: An existing visual migration change is never overwritten
    Given  a clean checkpointed legacy project with an existing visual migration change "migrate-visual-contract-1-1-0"
    And  its proposal and metadata files are recorded
    When  the consumer runs `givn upgrade`
    Then  the existing proposal and metadata remain byte-for-byte unchanged
    And  the report identifies the existing visual migration change
    And  no new visual migration commit is created

  @apply-a-managed-upgrade
  Scenario: The prepared visual migration change remains honest until the project review passes
    Given  a clean checkpointed legacy project with an automatically prepared visual migration change
    When  an LLM opens the visual migration change
    Then  the change asks for project-specific task derivation
    And  it does not contain a fabricated design-review pass
    And  it does not contain a fabricated implementation commit
    And  it creates no tokens, screen descriptions, canonical references, or visual reference steps
    And  the normal Givn review and archive gates remain required

  @apply-a-managed-upgrade
  Scenario: A pending release migration is preserved instead of preparing a visual migration change
    Given  a clean checkpointed project with a synthetic release migration route to the simulated target 1.1
    And  an existing or pending release migration plan owns the upgrade
    When  the consumer requests the managed upgrade to the simulated target
    Then  the release migration route and plan remain authoritative
    And  no visual migration metadata file is created
    And  no visual migration change is prepared

  @apply-a-managed-upgrade
  Scenario: An upgrade preserves project-authored visual contract files byte-for-byte for a declared web project
    Given  a clean checkpointed declared web project with project-authored visual contract files
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  every project-authored token, design-system, screen-description, and canonical-reference file is byte-for-byte unchanged
    And  the upgrade revision carries no diff for any file under "docs/design"

  @apply-a-managed-upgrade
  Scenario: An upgrade reports an unretained docs/design contract without rewriting the Ise configuration
    Given  a clean checkpointed declared web project with ise effective and a project-edited Ise configuration lacking "docs/design/**" in keep
    And  the Ise configuration bytes are recorded
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  stdout contains "docs/design/**"
    And  stdout contains "keep"
    And  the Ise configuration bytes equal the recorded bytes
    And  the upgrade revision carries no diff for the path "givn/ise.yaml"

  @apply-a-managed-upgrade
  Scenario: An upgrade does not invent missing visual contract artifacts for a declared project
    Given  a clean checkpointed declared web project without "docs/design/tokens.json"
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  stdout names "docs/design/tokens.json"
    And  no file "docs/design/tokens.json" exists
    And  no screen description is created

  @apply-a-managed-upgrade
  Scenario Outline: A declared non-visual project needs no screen reference scaffold
    Given  a clean checkpointed project declaring `user-interfaces: [<interface>]` with configuration version "1.0.0"
    And  the project-owned files are recorded
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  no file under "docs/design" is created
    And  the project-owned files are byte-for-byte unchanged
    Examples:
      | interface |
      | none |
      | cli |

  @apply-a-managed-upgrade
  Scenario: Malformed visual migration metadata is refused without overwriting it
    Given  a clean checkpointed legacy project with malformed visual migration metadata
    And  the malformed metadata bytes are recorded
    When  the consumer runs `givn upgrade`
    Then  the command exits non-zero naming the malformed visual migration metadata
    And  the malformed metadata bytes equal the recorded bytes
    And  no new visual migration change is prepared

  @apply-a-managed-upgrade
  Scenario: A visual migration preparation failure reports the published managed revision and partial state
    Given  a clean checkpointed legacy project with configuration version "1.0.0"
    And  preparing the visual migration change will fail while publishing the prepared change
    When  the consumer runs `givn upgrade`
    Then  the command exits nonzero and names the failed visual migration preparation operation
    And  the report identifies the managed upgrade revision already published
    And  the report identifies any partial change files and pending work
    And  recovery offers operator restoration or fix-forward from the checkpoint
    And  no automatic reset, clean, or complete rollback is performed

  @apply-a-managed-upgrade
  Scenario Outline: Malformed visual migration metadata variants are refused without overwriting them
    Given  a clean checkpointed legacy project with malformed visual migration metadata "<variant>"
    And  the malformed metadata bytes are recorded
    When  the consumer runs `givn upgrade`
    Then  the command exits non-zero naming the malformed visual migration metadata
    And  the malformed metadata bytes equal the recorded bytes
    And  no new visual migration change is prepared
    Examples:
      | variant |
      | unsupported schema_version |
      | wrong kind |
      | empty source_version |

  @apply-a-managed-upgrade
  Scenario Outline: A project with a missing or unparseable configuration version receives the prepared visual migration change
    Given  a clean checkpointed legacy project with configuration version marker "<marker>"
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  the project config identifies the current Givn version
    And  a separate prepared visual migration commit exists after the managed upgrade revision
    And  the visual migration change "migrate-visual-contract-1-1-0" exists
    And  the visual migration metadata records source version "<source>", target version "1.1.0", tool version "1.1.0", and the managed upgrade revision
    Examples:
      | marker | source |
      | (absent) | unknown |
      | incompatible | incompatible |
      | 1.2.3.4 | 1.2.3.4 |

  @apply-a-managed-upgrade
  Scenario: A visual migration metadata file in another active change prevents a second prepared change
    Given  a clean checkpointed legacy project with visual migration metadata in another active change "other-migration"
    And  its proposal and metadata files are recorded
    When  the consumer runs `givn upgrade`
    Then  the existing proposal and metadata remain byte-for-byte unchanged
    And  the report identifies the existing visual migration change
    And  no new visual migration commit is created
    And  no new visual migration change is prepared

  @apply-a-managed-upgrade
  Scenario: An upgrade accepts a retained docs/design contract without a retention advisory
    Given  a clean checkpointed declared web project with ise effective and a project-edited Ise configuration retaining "docs/design/**"
    And  the Ise configuration bytes are recorded
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  stdout does not contain "advisory: the durable visual contract under docs/design/** is not retained"
    And  the Ise configuration bytes equal the recorded bytes
    And  the upgrade revision carries no diff for the path "givn/ise.yaml"

  @apply-a-managed-upgrade
  Scenario: An upgrade reports the missing retention entry when no durable visual files exist
    Given  a clean checkpointed declared web project with ise effective, no durable visual files, and an Ise configuration lacking "docs/design/**" in keep
    And  the Ise configuration bytes are recorded
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  stdout contains "advisory: the durable visual contract under docs/design/** is not retained"
    And  stdout contains "docs/design/tokens.json"
    And  no file "docs/design/tokens.json" exists
    And  the Ise configuration bytes equal the recorded bytes
    And  the upgrade revision carries no diff for the path "givn/ise.yaml"

  @apply-a-managed-upgrade
  Scenario: An upgrade reports an unreadable Ise configuration advisory without rewriting it
    Given  a clean checkpointed declared web project with ise effective and an unreadable Ise configuration
    And  the Ise configuration bytes are recorded
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  stdout contains "could not be read to check docs/design/** retention"
    And  the Ise configuration bytes equal the recorded bytes
    And  the upgrade revision carries no diff for the path "givn/ise.yaml"

  @e2e @apply-a-managed-upgrade
  Scenario: A project command refuses an older configuration and directs to upgrade
    Given  a checkpointed Givn project whose configuration records Givn version "1.0.0"
    When  the user runs `givn status`
    Then  the command exits non-zero
    And  stderr names configuration version "1.0.0", the installed Givn version, and "givn upgrade"
    And  no project files, revisions, or development record changed
    And  the terminal transcript is captured for this scenario

  @apply-a-managed-upgrade
  Scenario: A matching configuration version allows a project command
    Given  a checkpointed Givn project whose configuration records the installed Givn version
    When  the user runs `givn new demo`
    Then  the command exits 0
    And  the configuration records the installed Givn version
    And  the directory givn/changes/demo/ exists

  @apply-a-managed-upgrade
  Scenario: A mutating project command refuses an older configuration before creating a change
    Given  a checkpointed Givn project whose configuration records Givn version "1.0.0"
    When  the user runs `givn new demo`
    Then  the command exits non-zero
    And  stderr names configuration version "1.0.0", the installed Givn version, and "givn upgrade"
    And  no change directory has been created

  @apply-a-managed-upgrade
  Scenario: Initialization refuses an existing older configuration
    Given  a checkpointed Givn project whose configuration records Givn version "1.0.0"
    When  the user runs `givn init --agents opencode`
    Then  the command exits non-zero
    And  stderr names configuration version "1.0.0", the installed Givn version, and "givn upgrade"
    And  no project files, revisions, or development record changed

  @apply-a-managed-upgrade
  Scenario Outline: A newer configuration refuses every project command
    Given  a checkpointed Givn project whose configuration records Givn version "99.0.0"
    When  the user runs `<command>`
    Then  the command exits non-zero
    And  stderr names both Givn versions and says the configuration is newer than this binary
    And  no project files, revisions, or development record changed
    Examples:
      | command |
      | givn status |
      | givn upgrade |

  @apply-a-managed-upgrade
  Scenario Outline: A configuration without a readable version marker requires upgrade
    Given  a checkpointed Givn project whose configuration version marker is <marker>
    When  the user runs `givn status`
    Then  the command exits non-zero
    And  stderr names the unreadable configuration version marker and "givn upgrade"
    And  no project files, revisions, or development record changed
    Examples:
      | marker |
      | absent |
      | incompatible |

  @apply-a-managed-upgrade
  Scenario: The upgrade command remains available for an older configuration
    Given  a checkpointed Givn project whose configuration records Givn version "1.0.0"
    When  the user runs `givn upgrade`
    Then  the command exits 0
    And  the configuration records the installed Givn version
    When  the user runs `givn status`
    Then  the command exits 0

  @apply-a-managed-upgrade
  Scenario Outline: Global commands remain available with an older configuration
    Given  a checkpointed Givn project whose configuration records Givn version "1.0.0"
    When  the user runs `<command>`
    Then  the command exits 0
    And  stdout is not empty
    Examples:
      | command |
      | givn --help |
      | givn --version |
      | givn completions bash |
