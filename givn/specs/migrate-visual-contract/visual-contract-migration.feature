@visual-contract-migration
Feature: Visual contract migration

  @e2e @visual-contract-migration
  Scenario: Consumer completes a prepared visual migration change and canonical references are promoted
    Given  a legacy web project below Givn 1.1.0 with a prepared visual migration change
    And  the project's existing @e2e scenario records screen `reader` state `default` with visual reference steps at both default web sizes
    And  the migration change declares `user-interfaces: [web]`
    And  the migration change adds `docs/design/tokens.json`, `docs/design/design-system.md`, and `docs/design/screens/reader.md`
    And  the migration change's design names screen `reader` state `default`
    And  the migration change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the migration change's review and archive gates pass
    When  the consumer archives the prepared migration change
    Then  the command exits 0
    And  the project declares `user-interfaces: [web]`
    And  the canonical file "docs/design/screens/reader/360x780--default.png" equals the migration evidence
    And  the canonical file "docs/design/screens/reader/1920x1080--default.png" equals the migration evidence
    And  the migration evidence stays in the archive

  @visual-contract-migration
  Scenario: An unfinished migration change leaves the legacy visual path refused
    Given  a legacy web project below Givn 1.1.0 with a prepared visual migration change
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"
    And  the project's old legacy evidence files remain byte-for-byte unchanged

  @visual-contract-migration
  Scenario: A migration change cannot use legacy screenshots as visual evidence
    Given  a declared web migration project with a legacy screenshot under `evidence/visual/reader-default/`
    And  a migration change "migration-change" whose design names screen `reader` state `default`
    And  the migration change has no visual reference step and no screen reference evidence
    And  the migration change's review.md contains "VISUAL-REVIEW: PASS"
    And  the migration change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change migration-change`
    Then  the command exits non-zero
    And  stderr contains "reader"
    And  stderr contains "visual reference step"
    And  the directory "docs/design/screens" contains no promoted file

  @visual-contract-migration
  Scenario: A migration change never imports legacy screenshots into canonical references
    Given  a legacy web project below Givn 1.1.0 with a legacy screenshot under `evidence/visual/reader-default/`
    And  a prepared visual migration change
    When  the consumer completes the migration change with fresh visual reference evidence for screen `reader` state `default`
    Then  the canonical file "docs/design/screens/reader/360x780--default.png" equals the fresh evidence
    And  the directory "docs/design/screens" contains no file copied from the legacy screenshot
    And  the legacy screenshot remains under the archived change's legacy evidence directory

  @visual-contract-migration
  Scenario: A none migration declares none without screen references
    Given  a legacy library project below Givn 1.1.0 with a prepared visual migration change
    And  a migration change "none-migration" whose design records `Visual change: none` with reason "no rendered screen changes"
    When  the project declares `user-interfaces: [none]`
    And  the user runs `givn check design --change none-migration`
    Then  the command exits 0
    And  no file "docs/design/tokens.json" exists
    And  no directory "docs/design/screens" exists

  @visual-contract-migration
  Scenario: A cli migration declares cli and keeps the transcript contract
    Given  a legacy CLI project below Givn 1.1.0 with a prepared visual migration change
    And  a migration change "cli-migration" whose design declares `Interface: cli`
    And  the change's delta spec contains an @e2e scenario "Consumer runs the export command"
    And  the change has a captured transcript for "Consumer runs the export command"
    And  the migration change's review.md contains "VISUAL-REVIEW: PASS"
    And  the migration change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the project declares `user-interfaces: [cli]`
    And  the user runs `givn check review --change cli-migration`
    Then  the command exits 0
    And  no file "docs/design/tokens.json" exists
    And  no directory "docs/design/screens" exists
