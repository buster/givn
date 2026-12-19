@givn.delta @apply-a-managed-upgrade
Feature: Managed upgrade and visual contract migration

  @givn.modified @e2e @apply-a-managed-upgrade
  Scenario: A clean project without migration requirements receives one managed upgrade commit
    Given  a clean Git project with stale generated integration and a committed checkpoint
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  the project config identifies the current Givn version
    And  exactly one allowlist-only managed revision exists and no migration change is created
    And  no automatic configuration migration or embedded 0.x migration route is applied
    And  project specifications, extensions, and custom replacements are unchanged
    And  the terminal transcript is captured for this scenario

  @givn.modified @apply-a-managed-upgrade
  Scenario: A clean Fossil project receives the same managed upgrade revision shape
    Given  a clean Fossil project with stale generated integration and a committed checkpoint
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports one allowlist-only managed check-in
    And  no migration change is created
    And  project specifications, extensions, and custom replacements are unchanged

  @givn.modified @apply-a-managed-upgrade
  Scenario: A local-only upgrade publishes rule removals without AGENTS.md
    Given  a clean checkpointed project using local-only rules and a current-version configuration
    And  a tracked generated skill and a committed human-authored AGENTS.md
    When  the consumer runs `givn upgrade`
    Then  the command exits 0
    And  the managed revision removes the generated skill from tracking while leaving its refreshed skill on disk
    And  the revision does not modify AGENTS.md or human-authored instructions

  @givn.added @apply-a-managed-upgrade
  Scenario: A project below 1.1.0 receives a managed upgrade and a prepared visual migration change
    Given  a clean checkpointed legacy project with configuration version "1.0.0"
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  the project config identifies Givn version "1.1.0"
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

  @givn.added @apply-a-managed-upgrade
  Scenario: Repeating the upgrade does not duplicate the prepared visual migration change
    Given  a clean checkpointed legacy project already prepared with visual migration change "migrate-visual-contract-1-1-0"
    When  the consumer runs `givn upgrade` again
    Then  the command does not overwrite the visual migration change or its metadata
    And  no second migration commit is created
    And  the command reports that the project is already prepared for migration
    And  stdout names "migrate-visual-contract-1-1-0"

  @givn.added @apply-a-managed-upgrade
  Scenario: An existing visual migration change is never overwritten
    Given  a clean checkpointed legacy project with an existing visual migration change "migrate-visual-contract-1-1-0"
    And  its proposal and metadata files are recorded
    When  the consumer runs `givn upgrade`
    Then  the existing proposal and metadata remain byte-for-byte unchanged
    And  the report identifies the existing visual migration change
    And  no new visual migration commit is created

  @givn.added @apply-a-managed-upgrade
  Scenario: The prepared visual migration change remains honest until the project review passes
    Given  a clean checkpointed legacy project with an automatically prepared visual migration change
    When  an LLM opens the visual migration change
    Then  the change asks for project-specific task derivation
    And  it does not contain a fabricated design-review pass
    And  it does not contain a fabricated implementation commit
    And  it creates no tokens, screen descriptions, canonical references, or visual reference steps
    And  the normal Givn review and archive gates remain required

  @givn.added @apply-a-managed-upgrade
  Scenario: A pending release migration is preserved instead of preparing a visual migration change
    Given  a clean checkpointed project with a synthetic release migration route to the simulated target 1.1
    And  an existing or pending release migration plan owns the upgrade
    When  the consumer requests the managed upgrade to the simulated target
    Then  the release migration route and plan remain authoritative
    And  no visual migration metadata file is created
    And  no visual migration change is prepared

  @givn.added @apply-a-managed-upgrade
  Scenario: An upgrade preserves project-authored visual contract files byte-for-byte for a declared web project
    Given  a clean checkpointed declared web project with project-authored visual contract files
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  every project-authored token, design-system, screen-description, and canonical-reference file is byte-for-byte unchanged
    And  the upgrade revision carries no diff for any file under "docs/design"

  @givn.added @apply-a-managed-upgrade
  Scenario: An upgrade reports an unretained docs/design contract without rewriting the Ise configuration
    Given  a clean checkpointed declared web project with ise effective and a project-edited Ise configuration lacking "docs/design/**" in keep
    And  the Ise configuration bytes are recorded
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  stdout contains "docs/design/**"
    And  stdout contains "keep"
    And  the Ise configuration bytes equal the recorded bytes
    And  the upgrade revision carries no diff for the path "givn/ise.yaml"

  @givn.added @apply-a-managed-upgrade
  Scenario: An upgrade does not invent missing visual contract artifacts for a declared project
    Given  a clean checkpointed declared web project without "docs/design/tokens.json"
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  stdout names "docs/design/tokens.json"
    And  no file "docs/design/tokens.json" exists
    And  no screen description is created

  @givn.added @apply-a-managed-upgrade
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

  @givn.added @apply-a-managed-upgrade
  Scenario: Malformed visual migration metadata is refused without overwriting it
    Given  a clean checkpointed legacy project with malformed visual migration metadata
    And  the malformed metadata bytes are recorded
    When  the consumer runs `givn upgrade`
    Then  the command exits non-zero naming the malformed visual migration metadata
    And  the malformed metadata bytes equal the recorded bytes
    And  no new visual migration change is prepared

  @givn.added @apply-a-managed-upgrade
  Scenario: A visual migration preparation failure reports the published managed revision and partial state
    Given  a clean checkpointed legacy project with configuration version "1.0.0"
    And  preparing the visual migration change will fail while publishing the prepared change
    When  the consumer runs `givn upgrade`
    Then  the command exits nonzero and names the failed visual migration preparation operation
    And  the report identifies the managed upgrade revision already published
    And  the report identifies any partial change files and pending work
    And  recovery offers operator restoration or fix-forward from the checkpoint
    And  no automatic reset, clean, or complete rollback is performed

  @givn.added @apply-a-managed-upgrade
  Scenario Outline: Malformed visual migration metadata variants are refused without overwriting them
    Given  a clean checkpointed legacy project with malformed visual migration metadata "<variant>"
    And  the malformed metadata bytes are recorded
    When  the consumer runs `givn upgrade`
    Then  the command exits non-zero naming the malformed visual migration metadata
    And  the malformed metadata bytes equal the recorded bytes
    And  no new visual migration change is prepared
    Examples:
      | variant                    |
      | unsupported schema_version |
      | wrong kind                 |
      | empty source_version       |

  @givn.added @apply-a-managed-upgrade
  Scenario Outline: A project with a missing or unparseable configuration version receives the prepared visual migration change
    Given  a clean checkpointed legacy project with configuration version marker "<marker>"
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  the project config identifies Givn version "1.1.0"
    And  a separate prepared visual migration commit exists after the managed upgrade revision
    And  the visual migration change "migrate-visual-contract-1-1-0" exists
    And  the visual migration metadata records source version "<source>", target version "1.1.0", tool version "1.1.0", and the managed upgrade revision
    Examples:
      | marker       | source       |
      | (absent)     | unknown      |
      | incompatible | incompatible |
      | 1.2.3.4      | 1.2.3.4      |

  @givn.added @apply-a-managed-upgrade
  Scenario: A visual migration metadata file in another active change prevents a second prepared change
    Given  a clean checkpointed legacy project with visual migration metadata in another active change "other-migration"
    And  its proposal and metadata files are recorded
    When  the consumer runs `givn upgrade`
    Then  the existing proposal and metadata remain byte-for-byte unchanged
    And  the report identifies the existing visual migration change
    And  no new visual migration commit is created
    And  no new visual migration change is prepared

  @givn.added @apply-a-managed-upgrade
  Scenario: An upgrade accepts a retained docs/design contract without a retention advisory
    Given  a clean checkpointed declared web project with ise effective and a project-edited Ise configuration retaining "docs/design/**"
    And  the Ise configuration bytes are recorded
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  stdout does not contain "advisory: the durable visual contract under docs/design/** is not retained"
    And  the Ise configuration bytes equal the recorded bytes
    And  the upgrade revision carries no diff for the path "givn/ise.yaml"

  @givn.added @apply-a-managed-upgrade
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

  @givn.added @apply-a-managed-upgrade
  Scenario: An upgrade reports an unreadable Ise configuration advisory without rewriting it
    Given  a clean checkpointed declared web project with ise effective and an unreadable Ise configuration
    And  the Ise configuration bytes are recorded
    When  the consumer runs `givn upgrade`
    Then  the command exits successfully and reports the managed upgrade revision
    And  stdout contains "could not be read to check docs/design/** retention"
    And  the Ise configuration bytes equal the recorded bytes
    And  the upgrade revision carries no diff for the path "givn/ise.yaml"
