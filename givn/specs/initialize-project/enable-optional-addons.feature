Feature: enable-optional-addons

  @enable-optional-addons
  Scenario: givn init --no-addons produces no skill or command addon files
    Given  a project root without a givn/ directory
    When  the user runs `givn init --no-addons --agents opencode`
    Then  every configured addon including communication_policy and outline is explicitly disabled
    And  no optional addon skills or generated commands exist
    And  the mandatory dialog-policy startup obligation remains installed
    And  the file "docs/glossary.md" does not exist
    And  the file "docs/domain-model.md" does not exist

  @enable-optional-addons
  Scenario: givn addons enable generates skill and command files
    Given  an initialized addon-free project selecting opencode
    When  the user enables domain_modeling and arc42
    Then  the selected target receives the domain-modeling skill
    And  no generated command files are written
    And  unselected targets receive no skills

  Scenario: givn addons disable removes generated skill files
    Given a project root with givn/ initialised
    And givn addon "domain_modeling" is "true"
    And the skill "givn-domain-modeling" exists in all targets
    When the user runs `givn addons disable domain_modeling`
    Then the command exits 0
    And the directory ".agents/skills/givn-domain-modeling" does not exist
    And the directory ".claude/skills/givn-domain-modeling" does not exist
    And the directory ".opencode/skills/givn-domain-modeling" does not exist

  @enable-optional-addons
  Scenario: givn addons disable removes generated command files
    Given  an initialized project with domain_modeling enabled
    And  recognizable generated grill-me and grill-with-docs commands beside custom commands
    When  the user runs `givn addons disable domain_modeling`
    Then  the generated givn-domain-modeling skill and recognizable generated legacy commands are removed
    And  custom commands remain byte-for-byte unchanged

  Scenario: givn addons disable when already disabled is idempotent
    Given a project root with givn/ initialised
    And givn addon "domain_modeling" is "false"
    When the user runs `givn addons disable domain_modeling`
    Then the command exits 0

  @enable-optional-addons
  Scenario: givn skills sync includes skill and command addons when enabled
    Given  a project with domain_modeling and arc42 enabled
    When  the user runs `givn skills sync`
    Then  the report names the domain-modeling and givn-challenge skills
    And  the report does not name the dev-principles skill
    And  the report names no generated commands
    And  no separate grill-me or grill-with-docs guidance is generated

  @enable-optional-addons
  Scenario: givn skills sync excludes addon skills and commands when disabled
    Given  a project with domain_modeling disabled
    When  the user runs `givn skills sync`
    Then  no generated domain-modeling skill remains
    And  no addon command is generated or reported as synchronized

  Scenario: givn addons enable errors when givn/ is not initialised
    Given a project root without a givn/ directory
    When the user runs `givn addons enable domain_modeling`
    Then the command exits non-zero
    And stderr contains "givn/config.yaml not found"

  Scenario: givn addons disable errors when givn/ is not initialised
    Given a project root without a givn/ directory
    When the user runs `givn addons disable domain_modeling`
    Then the command exits non-zero
    And stderr contains "givn/config.yaml not found"

  Scenario: addon skills are written to the default agent target after sync
    Given a project root with givn/ initialised
    And givn addon "domain_modeling" is "true"
    When the user runs `givn skills sync`
    Then the command exits 0
    And the file ".opencode/skills/givn-domain-modeling/SKILL.md" exists
    And the directory ".agents/skills/givn-domain-modeling" does not exist
    And the directory ".claude/skills/givn-domain-modeling" does not exist

  Scenario: addon skills are written to every configured agent target after sync
    Given a project root with givn/ initialised
    And givn skills targets in givn/config.yaml equal "opencode, agents, claude"
    And givn addon "domain_modeling" is "true"
    When the user runs `givn skills sync`
    Then the command exits 0
    And the file ".agents/skills/givn-domain-modeling/SKILL.md" exists
    And the file ".claude/skills/givn-domain-modeling/SKILL.md" exists
    And the file ".opencode/skills/givn-domain-modeling/SKILL.md" exists

  @e2e @enable-optional-addons
  Scenario: Consumer enables the outline addon and it is listed as enabled
    Given  an initialized addon-free project with outline disabled
    When  the consumer runs `givn addons enable outline`
    Then  the command exits 0 and reports that outline is enabled
    And  `givn addons list` reports the effective outline state as enabled
    And  unrelated addon opt-outs remain unchanged
    And  the terminal transcript is captured for this scenario

  @enable-optional-addons
  Scenario: givn init --no-addons writes an explicit opt-out for every addon
    Given  a project root without a givn/ directory
    When  the user runs `givn init --no-addons --agents opencode`
    Then  every current addon has an explicit false setting
    And  `givn addons list` reports every addon disabled

  @enable-optional-addons
  Scenario: Communication policy replaces absolute mode without a compatibility alias
    Given  an initialized addon-free project
    When  the user runs `givn addons enable communication_policy`
    Then  the managed communication block contains concrete presentation rules without cognitive-rebuilding rhetoric
    And  the mandatory dialog policy remains independent of the communication addon
    And  `givn addons enable absolute_mode` is refused as an unknown addon with manual rename guidance

  @enable-optional-addons
  Scenario Outline: Retired grill settings require manual transition
    Given  an initialized project without legacy addon settings
    When  the user runs `givn addons enable <retired>`
    Then  the command refuses the unknown addon before writing
    And  the diagnostic names challenge as the built-in replacement without enabling it automatically
    Examples:
      | retired |
      | grill_me |
      | grill_with_docs |

  @enable-optional-addons
  Scenario: Challenge is built-in core and introduces no lifecycle gate
    Given  an initialized project
    When  the user requests the next lifecycle instruction and synchronizes skills
    Then  the normal workflow remains available without a challenge verdict
    And  the givn-challenge skill is installed

  @enable-optional-addons
  Scenario Outline: Challenge guidance researches the subject before asking unresolved decisions
    Given  a project with challenge guidance available
    When  the author requests challenge guidance for "<subject>"
    Then  givn-challenge directs the author to the canonical challenge instruction
    And  that instruction requires research and evidence before questions
    And  discoverable defects are reported as bounded actionable findings and hypotheses are labeled
    And  questions are reserved for unresolved human decisions
    And  evidence includes counterexamples, discriminating assertions, root causes, compatibility and failure recovery where relevant
    And  performance claims require measurements
    And  the challenge instruction checks for effort shortcuts
    And  the challenge instruction checks for code or documentation that can be removed
    And  the challenge instruction does not direct the author to `givn instructions dev-principles`
    And  the challenge instruction carries no separate engineering-principles list
    And  the challenge instruction requires the quality lenses
    And  accepted modularity and fix-forward choices are not overridden by blanket compatibility or rollback rules
    Examples:
      | subject |
      | proposal |
      | tests |
      | specs |
      | design |
      | code |
      | whole change |

  @enable-optional-addons
  Scenario Outline: Addon edits preserve unrelated configuration or refuse unsupported YAML
    Given  a project using "<presentation>" YAML with unrelated custom settings
    When  the user runs `givn addons disable outline`
    Then  only outline is disabled or unsupported YAML is refused before any write
    And  no duplicate addons section or unrelated edit occurs
    And  on refusal all configuration and generated files remain unchanged
    Examples:
      | presentation |
      | block mapping with comments |
      | flow mapping |
      | anchors and aliases |

  @enable-optional-addons
  Scenario Outline: Configuration fields are enforced in their owning file
    Given  an initialized project with "<field>" misplaced in "<file>"
    When  the user requests effective addon state or executes the configured workflow
    Then  the request fails clearly naming the field and its owning file "<owner>"
    And  the misplaced setting is not silently ignored or applied
    Examples:
      | field | file | owner |
      | addons | givn/commands.yaml | givn/config.yaml |
      | workflow | givn/commands.yaml | givn/config.yaml |
      | verify.command | givn/config.yaml | givn/commands.yaml |
      | run.command | givn/config.yaml | givn/commands.yaml |

  @enable-optional-addons
  Scenario: The scaffolded glossary is the standalone vocabulary authority
    Given  a project root without a givn/ directory
    When  the user runs `givn init --agents opencode`
    Then  the file "docs/glossary.md" contains "| Term | Definition |"
    And  the file "docs/glossary.md" contains "sole vocabulary authority"

  @enable-optional-addons
  Scenario: The scaffolded domain model carries the notation legend
    Given  a project root without a givn/ directory
    When  the user runs `givn init --agents opencode`
    Then  the file "docs/domain-model.md" contains "Collapsed consistency boundary"
    And  the file "docs/domain-model.md" contains "External system"
    And  the file "docs/domain-model.md" contains "layout: elk"
    And  the file "docs/domain-model.md" contains "This is notation only, not part of the domain model"

  @enable-optional-addons
  Scenario: Existing domain documents survive initialization
    Given  a project root with givn/ initialised
    And  a project file "docs/glossary.md" with content "# Project glossary"
    And  a project file "docs/domain-model.md" with content "# Project model"
    When  the user runs `givn init --agents opencode`
    Then  the file "docs/glossary.md" contains "# Project glossary"
    And  the file "docs/domain-model.md" contains "# Project model"

  @enable-optional-addons
  Scenario: Enabling arc42 scaffolds only the standalone glossary
    Given  an initialized addon-free project selecting opencode
    When  the user runs `givn addons enable arc42`
    Then  the file "docs/glossary.md" exists
    And  the file "docs/domain-model.md" does not exist
    And  the file "docs/arc42/12-glossary.md" contains "../glossary.md"
    And  the file "docs/arc42/12-glossary.md" does not contain "| Term | Definition |"

  @enable-optional-addons
  Scenario: Enabling domain modeling scaffolds both durable documents
    Given  an initialized addon-free project selecting opencode
    When  the user runs `givn addons enable domain_modeling`
    Then  the file "docs/glossary.md" exists
    And  the file "docs/domain-model.md" exists

  @enable-optional-addons
  Scenario: Enabling an addon preserves an existing glossary
    Given  an initialized addon-free project selecting opencode
    And  a project file "docs/glossary.md" with content "# Project glossary"
    When  the user runs `givn addons enable domain_modeling`
    Then  the file "docs/glossary.md" contains "# Project glossary"

  @enable-optional-addons
  Scenario: Disabling domain modeling leaves the durable documents in place
    Given  an initialized addon-free project selecting opencode
    When  the user runs `givn addons enable domain_modeling`
    And  the user runs `givn addons disable domain_modeling`
    Then  the file "docs/glossary.md" exists
    And  the file "docs/domain-model.md" exists

  @enable-optional-addons
  Scenario: A new change records the operator add-on configuration
    Given  a project root with givn/ initialised
    When  the user runs `givn new addon-lock`
    Then  the file "givn/changes/addon-lock/config-lock.yaml" exists
    And  the file "givn/changes/addon-lock/config-lock.yaml" contains "coverage: true"

  @enable-optional-addons
  Scenario: An active change refuses add-on mutation
    Given  a project root with givn/ initialised
    When  the user runs `givn new addon-lock`
    And  the user runs `givn addons disable coverage`
    Then  the command exits non-zero
    And  stderr contains "operator-owned"
    And  stderr contains "coverage"
    And  stderr contains "environment"
    And  the givn config keeps addon "coverage" enabled

  @enable-optional-addons
  Scenario: A non-interactive operator override is refused
    Given  a project root with givn/ initialised
    When  the user runs `givn new addon-lock`
    And  the user runs `givn addons disable coverage --operator --reason "missing dependency"`
    Then  the command exits non-zero
    And  stderr contains "interactive terminal"
    And  the givn config keeps addon "coverage" enabled

  @enable-optional-addons
  Scenario: A forced init cannot change add-ons during a locked change
    Given  a project root with givn/ initialised
    When  the user runs `givn new addon-lock`
    And  the user runs `givn init --force --no-addons --agents opencode`
    Then  the command exits non-zero
    And  stderr contains "add-on configuration is locked"
    And  stderr contains "coverage"
    And  the givn config keeps addon "coverage" enabled

  @enable-optional-addons
  Scenario: A forced init that preserves add-ons is allowed during a locked change
    Given  a project root with givn/ initialised
    When  the user runs `givn new addon-lock`
    And  the user runs `givn init --force --agents opencode`
    Then  the command exits 0
    And  the givn config keeps addon "coverage" enabled

  @enable-optional-addons
  Scenario: An operator override on a real terminal is recorded
    Given  a project root with givn/ initialised
    When  the user runs `givn new addon-lock`
    And  the operator disables coverage with an override in the real terminal
    Then  the command exits 0
    And  the givn config keeps addon "coverage" disabled
    And  the change lock records the operator override reason

  @enable-optional-addons
  Scenario: Add-ons remain changeable without an active change
    Given  a project root with givn/ initialised
    When  the user runs `givn addons disable coverage`
    Then  the command exits 0
    And  the givn config keeps addon "coverage" disabled

  @enable-optional-addons
  Scenario: The communication block binds documentation to named artifacts
    Given  an initialized addon-free project
    When  the user runs `givn addons enable communication_policy`
    Then  the managed communication block requires tables for command, flag, and key mappings
    And  the managed communication block sends fallback and error-string rules to specs and help
    And  the managed communication block keeps quick start free of validation rules and exit codes
    And  the managed communication block forbids creating documentation that can be omitted without losing needed information
    And  the managed communication block names no documentation file or README line budget
    And  the managed communication block is at most 300 words

  @enable-optional-addons
  Scenario: givn init --no-addons writes an explicit false for every addon including ise
    Given  a project root without a givn/ directory
    When  the user runs `givn init --no-addons --agents opencode`
    Then  the command exits 0
    And  the active addon settings disable exactly "arc42, communication_policy, readme, coverage, domain_modeling, outline, ise, kokomo, clean-trunk"
    And  the file "givn/ise.yaml" does not exist

  @e2e @enable-optional-addons
  Scenario: A consumer lists addons and each declared default is reported
    Given  a project root without a givn/ directory
    When  the consumer runs `givn init --agents opencode`
    And  the consumer runs `givn addons list`
    Then  the command exits 0
    And  stdout contains "[disabled]  ise"
    And  stdout contains "[enabled ]  outline"
    And  stdout contains "[enabled ]  clean-trunk"
    And  stdout contains "each omitted key resolves that addon's declared default"
    And  the terminal transcript is captured for this scenario

  @enable-optional-addons
  Scenario: a partial addons block resolves each omitted addon to its declared default
    Given  an initialized project whose only explicit addon setting disables outline
    When  the user synchronizes skills and lists addons
    Then  outline is disabled in listing, guidance, artifacts, and addon execution
    And  the listing reports ise as disabled
    And  omitted default-on addons including arc42, communication_policy, and clean-trunk use the same enabled defaults everywhere

  @enable-optional-addons
  Scenario: Enabling ise writes the setting and scaffolds the Ise configuration
    Given  an initialized project selecting opencode
    When  the user runs `givn addons enable ise`
    Then  the command exits 0
    And  stdout names "givn/ise.yaml"
    And  stdout contains "declare and maintain `source:`"
    And  stdout contains "not a per-change skip switch"
    And  the active addon settings keep "ise" enabled
    And  the file "givn/ise.yaml" exists
    And  the Ise configuration names keep, e2e, source, and default guidance
    And  the Ise configuration declares no e2e entry
    And  the Ise configuration declares no source entry
    And  the Ise configuration names the default rebuild setting with false
    And  the Ise configuration keeps exactly 6 paths
    And  the Ise configuration keeps "givn/commands.yaml"
    And  the Ise configuration keeps "givn/config.yaml"
    And  the Ise configuration keeps "docs/glossary.md"
    And  the Ise configuration keeps "docs/domain-model.md"
    And  the Ise configuration keeps "docs/arc42/02-architecture-constraints.md"
    And  the Ise configuration keeps "docs/arc42/03-context-and-scope.md"

  @enable-optional-addons
  Scenario: Enabling ise does not require another addon
    Given  an initialized project selecting opencode with outline disabled
    When  the user runs `givn addons enable ise`
    Then  the command exits 0
    And  the active addon settings keep "ise" enabled
    And  the active addon settings keep "outline" disabled
    And  the file "givn/ise.yaml" exists

  @e2e @enable-optional-addons
  Scenario: A consumer disables another addon while ise stays enabled
    Given  an ise-enabled project selecting opencode
    When  the consumer runs `givn addons disable outline`
    Then  the command exits 0
    And  the active addon settings keep "outline" disabled
    And  the active addon settings keep "ise" enabled
    And  the terminal transcript is captured for this scenario

  @enable-optional-addons
  Scenario: Enabling ise preserves an edited Ise configuration
    Given  an initialized project selecting opencode
    And  an Ise configuration at "givn/ise.yaml" whose bytes are recorded
    When  the user runs `givn addons enable ise`
    Then  the command exits 0
    And  stdout contains "content preserved"
    And  the Ise configuration bytes equal the recorded bytes

  @enable-optional-addons
  Scenario: Repeating the enable changes nothing
    Given  an ise-enabled project selecting opencode whose Ise configuration bytes are recorded
    When  the user runs `givn addons enable ise`
    Then  the command exits 0
    And  the Ise configuration bytes equal the recorded bytes

  @enable-optional-addons
  Scenario: A forced re-initialization preserves an effective ise and its Ise configuration
    Given  an ise-enabled project selecting opencode whose Ise configuration bytes are recorded
    When  the user runs `givn init --force --agents opencode`
    Then  the command exits 0
    And  the active addon settings keep "ise" enabled
    And  the Ise configuration bytes equal the recorded bytes

  @enable-optional-addons
  Scenario: Disabling ise preserves the Ise configuration and reports it project-owned
    Given  an ise-enabled project selecting opencode whose Ise configuration bytes are recorded
    When  the user runs `givn addons disable ise`
    Then  the command exits 0
    And  stdout contains "project-owned"
    And  the active addon settings keep "ise" disabled
    And  the Ise configuration bytes equal the recorded bytes

  @enable-optional-addons
  Scenario: A change locked before ise existed accepts the enabled addon
    Given  an ise-enabled project selecting opencode
    And  an active change whose addon lock lists the six default-on addons and omits "ise"
    When  the user runs `givn check review --change add-ise-config-check`
    Then  stderr does not contain "add-on configuration changed during change"

  @enable-optional-addons
  Scenario: An Ise configuration scaffold failure names the path and the applied setting
    Given  an initialized project selecting opencode
    And  the path "givn/ise.yaml" is a directory
    When  the user runs `givn addons enable ise`
    Then  the command exits non-zero
    And  stderr names "givn/ise.yaml"
    And  the active addon settings keep "ise" enabled

  @e2e @enable-optional-addons
  Scenario: Consumer lists addons and sees each addon's materialized files reported
    Given  an initialized project with scaffolding materialized
    When  the consumer lists the addons
    Then  the command exits 0
    And  the listing reports arc42 as enabled with artifacts present

  @enable-optional-addons
  Scenario: An enabled addon with missing files is reported and the exit status is non-zero
    Given  an initialized project with scaffolding materialized
    And  the directory "docs/arc42" no longer exists
    When  the user lists the addons
    Then  the command exits 1
    And  the listing reports arc42 as enabled with artifacts missing docs/arc42
    And  the listing suggests for arc42 `givn addons enable arc42`

  @enable-optional-addons
  Scenario: Files present for a disabled addon are reported without failing the command
    Given  an initialized project with scaffolding materialized
    And  the readme addon is disabled
    When  the user runs `givn addons list`
    Then  the command exits 0
    And  the listing reports readme as disabled with artifacts present
    And  the listing suggests `givn addons disable readme`

  @enable-optional-addons
  Scenario: An enabled skill addon missing its skill from a selected target is reported as partial
    Given  an initialized project with scaffolding materialized
    And  givn skills targets in givn/config.yaml equal "opencode, agents"
    And  the user runs skills sync
    And  the skill "givn-domain-modeling" is removed from the "agents" target only
    When  the user runs `givn addons list`
    Then  the command exits 1
    And  the listing reports domain_modeling as enabled with artifacts partial (.agents/skills/givn-domain-modeling missing)
    And  the listing suggests `givn skills sync`

  @enable-optional-addons
  Scenario: A retired addon key in the configuration is refused with its replacement
    Given  an initialized project with scaffolding materialized
    And  the givn config contains the retired key "grill_me"
    When  the user runs `givn addons list`
    Then  the command exits non-zero
    And  stderr names "grill_me" as retired
    And  stderr names "challenge" as the replacement

  @enable-optional-addons
  Scenario: An enabled addon whose effect is a managed block reports the block state
    Given  an initialized project with scaffolding materialized
    When  the user lists the addons
    Then  the command exits 0
    And  the listing reports communication_policy as enabled with artifacts present

  @enable-optional-addons
  Scenario: A damaged managed block for an enabled addon fails the command
    Given  an initialized project with scaffolding materialized
    And  the managed communication block in "AGENTS.md" is damaged
    When  the user lists the addons
    Then  the command exits 1
    And  the listing reports communication_policy as enabled with artifacts missing AGENTS.md
    And  the listing suggests for communication_policy `givn addons enable communication_policy`

  @enable-optional-addons
  Scenario: The listing writes nothing to the project
    Given  an initialized project with scaffolding materialized
    And  the directory "docs/arc42" no longer exists
    When  the user lists the addons
    Then  the project files are unchanged
    And  the givn config keeps addon "arc42" enabled

  @enable-optional-addons
  Scenario: Disabling domain_modeling keeps the shared glossary from a partial report
    Given  an initialized project with scaffolding materialized
    And  givn addon "domain_modeling" is "false"
    When  the user runs `givn addons list`
    Then  the command exits 0
    And  the listing reports domain_modeling as disabled with artifacts present
    And  the listing suggests for domain_modeling `givn addons disable domain_modeling`
    And  the listing reports arc42 as enabled with artifacts present

  @enable-optional-addons
  Scenario: A locked change adds the lock to each suggestion
    Given  an initialized project with scaffolding materialized
    And  the readme addon is disabled
    When  the user runs `givn new addon-lock`
    And  the user runs `givn addons list`
    Then  the command exits 0
    And  the listing suggests `givn addons disable readme`
    And  the suggestion names "addon-lock" as the change holding the add-on lock
    And  the givn config keeps addon "readme" disabled

  @enable-optional-addons
  Scenario: An addon-free project listing reports every addon explicitly disabled
    Given  a project root with givn/ initialised without addons
    When  the user runs `givn addons list`
    Then  the command exits 0
    And  `givn addons list` reports every addon disabled

  @enable-optional-addons
  Scenario: Enabling ise seeds the durable Specification paths that exist
    Given  an initialized project selecting opencode holding behavior specifications, personas, reference documentation, and a design system
    When  the user runs `givn addons enable ise`
    Then  the command exits 0
    And  the Ise configuration keeps exactly 10 paths
    And  the Ise configuration keeps "givn/specs/**"
    And  the Ise configuration keeps "givn/personas/**"
    And  the Ise configuration keeps "givn/commands.yaml"
    And  the Ise configuration keeps "givn/config.yaml"
    And  the Ise configuration keeps "docs/glossary.md"
    And  the Ise configuration keeps "docs/domain-model.md"
    And  the Ise configuration keeps "docs/reference.md"
    And  the Ise configuration keeps "docs/arc42/02-architecture-constraints.md"
    And  the Ise configuration keeps "docs/arc42/03-context-and-scope.md"
    And  the Ise configuration keeps "docs/design/**"
    And  the Ise configuration declares no e2e entry
    And  the Ise configuration declares no source entry

  @enable-optional-addons
  Scenario: Enabling ise seeds neither an absent path nor a generated or historical path
    Given  an initialized project selecting opencode holding generated integrations, change artifacts, archived changes, trials, ideation records, and documentation screenshots
    When  the user runs `givn addons enable ise`
    Then  the command exits 0
    And  the Ise configuration does not keep "givn/specs/**"
    And  the Ise configuration does not keep "givn/personas/**"
    And  the Ise configuration does not keep "docs/reference.md"
    And  the Ise configuration does not keep "docs/design/**"
    And  the Ise configuration does not keep ".claude/**"
    And  the Ise configuration does not keep "givn/changes/**"
    And  the Ise configuration does not keep "givn/archive/**"
    And  the Ise configuration does not keep "givn/trials/**"
    And  the Ise configuration does not keep "givn/ideation/**"
    And  the Ise configuration does not keep "docs/screenshots/**"
    And  the Ise configuration declares no e2e entry
    And  the Ise configuration declares no source entry

  @enable-optional-addons
  Scenario: givn init writes the seven default-on addons and omits ise
    Given  a project root without a givn/ directory
    When  the user runs `givn init --agents opencode`
    Then  the command exits 0
    And  givn/config.yaml contains the line "  arc42: true"
    And  givn/config.yaml contains the line "  outline: true"
    And  givn/config.yaml contains the line "  clean-trunk: true"
    And  givn/config.yaml does not contain the line "  ise:"
    And  the file "givn/ise.yaml" does not exist

  @enable-optional-addons
  Scenario: clean-trunk can be disabled without changing another addon
    Given  an initialized project
    When  the user runs `givn addons disable clean-trunk`
    Then  the command exits 0
    And  the active addon settings keep "clean-trunk" disabled
    And  the active addon settings keep "outline" enabled

  @enable-optional-addons
  Scenario: The retired knowledge addon key is refused with the kokomo replacement
    Given  an initialized project with scaffolding materialized
    And  the givn config contains the retired key "knowledge"
    When  the user runs `givn addons list`
    Then  the command exits non-zero
    And  stderr names "knowledge" as retired
    And  stderr names "kokomo" as the replacement

  @enable-optional-addons
  Scenario: Enabling the kokomo addon scaffolds the refined vault without a use-case index
    Given  a project root with givn/ initialised
    When  the user runs `givn addons enable kokomo`
    Then  the command exits 0
    And  the file "knowledge/CONVENTIONS.md" exists
    And  the file "knowledge/vaultdb-schema.yaml" exists
    And  the file "knowledge/.templates/PERSONA.md" exists
    And  the file "knowledge/.templates/USECASE.md" does not exist
    And  the directory "knowledge/usecases" does not exist
    And  the directory "knowledge/personas" exists
    And  the directory "knowledge/changes" exists
    And  the directory "knowledge/feedback" exists
