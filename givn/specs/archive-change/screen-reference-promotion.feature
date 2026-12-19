@screen-reference-promotion
Feature: Screen reference promotion

  @e2e @screen-reference-promotion
  Scenario: Consumer archives a visual change and the approved references are promoted
    Given  a declared web project with a complete valid visual contract
    And  a completed change "visual-ready" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-ready`
    Then  the command exits 0
    And  the canonical file "docs/design/screens/reader/1920x1080--default.png" equals the change visual evidence
    And  the archived change keeps the visual evidence file

  @screen-reference-promotion
  Scenario: Archive promotes a new canonical screen reference
    Given  a declared web project with a complete valid visual contract
    And  a completed change "visual-new" whose design declares `Interface: web` and `Screens: reader (toc-open)`
    And  the change has valid screen reference evidence for `reader` state `toc-open` at both default web sizes
    And  the canonical file "docs/design/screens/reader/1920x1080--toc-open.png" does not exist
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-new`
    Then  the command exits 0
    And  the canonical file "docs/design/screens/reader/1920x1080--toc-open.png" exists

  @screen-reference-promotion
  Scenario: Archive replaces a changed canonical screen reference
    Given  a declared web project with a complete valid visual contract
    And  a completed change "visual-changed" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the canonical file "docs/design/screens/reader/1920x1080--default.png" holds previous bytes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-changed`
    Then  the command exits 0
    And  the canonical file "docs/design/screens/reader/1920x1080--default.png" equals the change visual evidence

  @screen-reference-promotion
  Scenario: Archive removes canonical references listed as removed
    Given  a declared web project with a complete valid visual contract
    And  a completed change "visual-removed" whose design declares `Interface: web` and lists removed reference "docs/design/screens/reader/1920x1080--toc-open.png"
    And  the canonical file "docs/design/screens/reader/1920x1080--toc-open.png" exists
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-removed`
    Then  the command exits 0
    And  the file "docs/design/screens/reader/1920x1080--toc-open.png" does not exist

  @screen-reference-promotion
  Scenario: A renamed screen reference is removed and its replacement promoted
    Given  a declared web project with a complete valid visual contract
    And  a completed change "visual-renamed" whose design declares `Interface: web`, `Screens: reader (toc-info)`, and lists removed reference "docs/design/screens/reader/1920x1080--toc-open.png"
    And  the canonical file "docs/design/screens/reader/1920x1080--toc-open.png" exists
    And  the change has valid screen reference evidence for `reader` state `toc-info` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-renamed`
    Then  the command exits 0
    And  the file "docs/design/screens/reader/1920x1080--toc-open.png" does not exist
    And  the canonical file "docs/design/screens/reader/1920x1080--toc-info.png" exists

  @screen-reference-promotion
  Scenario: Archive refuses an unembedded canonical reference left as an orphan
    Given  a declared web project with a complete valid visual contract
    And  a completed change "visual-orphan" whose screen description drops `reader/1920x1080--toc-open.png` without listing it as removed
    And  the canonical file "docs/design/screens/reader/1920x1080--toc-open.png" exists
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-orphan`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader/1920x1080--toc-open.png"
    And  the file "docs/design/screens/reader/1920x1080--toc-open.png" exists

  @screen-reference-promotion
  Scenario: Archive refuses a removed reference that is not a canonical path
    Given  a declared web project with a complete valid visual contract
    And  a completed change "visual-bad-remove" whose design lists removed reference "docs/design/reader.png"
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-bad-remove`
    Then  the command exits non-zero
    And  stderr contains "docs/design/reader.png"

  @screen-reference-promotion
  Scenario: Archive refuses a removed reference that does not exist
    Given  a declared web project with a complete valid visual contract
    And  a completed change "visual-missing-remove" whose design lists removed reference "docs/design/screens/reader/1920x1080--missing.png"
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-missing-remove`
    Then  the command exits non-zero
    And  stderr contains "docs/design/screens/reader/1920x1080--missing.png"

  @screen-reference-promotion
  Scenario: Archive promotes a TUI screen reference
    Given  a declared tui project with a complete valid visual contract
    And  a completed change "visual-tui" whose design declares `Interface: tui` and `Screens: reader (default)`
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-tui`
    Then  the command exits 0
    And  the canonical file "docs/design/screens/reader/120x40--default.png" exists

  @screen-reference-promotion
  Scenario: Archive accepts a backend-only declared change without promotion
    Given  a declared web project with a complete valid visual contract
    And  a completed change "backend-change" whose design records `Visual change: none` with reason "no rendered screen changes"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change backend-change`
    Then  the command exits 0

  @screen-reference-promotion
  Scenario: Archive refuses a promotion whose reference is not embedded
    Given  a declared web project with a complete valid visual contract
    And  a completed change "visual-missing-embed" whose screen description drops `reader/1920x1080--default.png` without listing it as removed
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-missing-embed`
    Then  the command exits non-zero
    And  stderr contains "is not embedded"

  @screen-reference-promotion
  Scenario: Archive refuses a promoted screen reference with missing evidence
    Given  a declared web project with a complete valid visual contract
    And  a completed change "visual-missing-evidence" whose design declares `Interface: web` and `Screens: reader (default, toc-open)`
    And  the change has no visual reference step or evidence for `reader` state `toc-open`
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-missing-evidence`
    Then  the command exits non-zero
    And  stderr contains "missing visual evidence"

  @screen-reference-promotion
  Scenario: A declared none project archives without visual promotion
    Given  a givn project declaring `user-interfaces: [none]` in `givn/config.yaml`
    And  a completed change "none-change"
    And  the change's review.md contains "REVIEW: PASS"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change none-change`
    Then  the command exits 0
    And  the directory "docs/design" does not exist

  @screen-reference-promotion
  Scenario: Archive promotes an adopted ISE rebuild's fresh references
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  a completed rebuild change "visual-rebuild" with canonical references and fresh differing rebuild evidence
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change's review.md contains "Rebuild finding: implementation bug"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-rebuild`
    Then  the command exits 0
    And  the canonical file "docs/design/screens/reader/1920x1080--default.png" equals the change visual evidence
    And  the archived change keeps the fresh rebuild evidence

  @screen-reference-promotion
  Scenario: Archive promotes an approved adopted ISE rebuild behind a required approval receipt
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a completed rebuild change "visual-rebuild-approved" with canonical references and fresh differing rebuild evidence
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change's review.md contains "Rebuild finding: implementation bug"
    And  the change has an approved visual approval receipt
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-rebuild-approved`
    Then  the command exits 0
    And  the canonical file "docs/design/screens/reader/1920x1080--default.png" equals the change visual evidence
    And  the archived change keeps the fresh rebuild evidence

  @screen-reference-promotion
  Scenario: Archive refuses an adopted ISE rebuild without the required approval receipt
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a completed rebuild change "visual-rebuild-unapproved" with canonical references and fresh differing rebuild evidence
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change's review.md contains "Rebuild finding: implementation bug"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-rebuild-unapproved`
    Then  the command exits non-zero
    And  stderr contains "Visual approval receipt"
    And  the change directory still exists under givn/changes/

  @screen-reference-promotion
  Scenario: Archive leaves canonical references unchanged for a discarded ISE rebuild
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a completed rebuild change "visual-rebuild-discard" with a discarded outcome and fresh differing rebuild evidence
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change's review.md contains "Rebuild finding: implementation bug"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change visual-rebuild-discard`
    Then  the command exits 0
    And  the canonical file "docs/design/screens/reader/1920x1080--default.png" is unchanged
    And  the archived change keeps the fresh rebuild evidence

  @screen-reference-promotion
  Scenario: A legacy project archive is refused before mutation
    Given  a givn project without a `user-interfaces` key
    And  a completed change "legacy-change" with legacy visual evidence
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn archive --change legacy-change`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"
    And  the change "legacy-change" remains active
    And  the directory "docs/design/screens" does not contain files from the legacy evidence

  @screen-reference-promotion
  Scenario: A historical legacy archive stays readable
    Given  a givn project without a `user-interfaces` key
    And  a proven legacy archive change "legacy-history" with legacy visual evidence
    And  the archived legacy evidence bytes are recorded
    When  the user runs `givn status --change legacy-history`
    Then  the command exits 0
    And  stdout contains "Change 'legacy-history': archived"
    And  stdout contains "Archive: proven archive"
    And  the archived legacy evidence bytes are equal to the recorded bytes

  @screen-reference-promotion
  Scenario: A legacy archive resume is refused before promotion
    Given  a givn project without a `user-interfaces` key
    And  an unproven archive candidate "legacy-change" with legacy visual evidence
    When  the user runs `givn archive --change legacy-change`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"
    And  the archive candidate "legacy-change" remains unproven
    And  the directory "docs/design/screens" does not contain files from the legacy evidence
