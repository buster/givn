@givn.delta @visual-review-gate
Feature: Visual Review Gate

  @givn.added
  Scenario: A declared visual change with complete screen references passes review
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (toc-open)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `toc-open` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `toc-open` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits 0

  @givn.added
  Scenario: A declared visual change with missing screen reference evidence is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (toc-open)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `toc-open` at both default web sizes
    And  the change has screen reference evidence for `reader` state `toc-open` at only the mobile size
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "reader"
    And  stderr contains "1920x1080"

  @givn.added
  Scenario: An empty screen reference evidence file is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (toc-open)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `toc-open` at both default web sizes
    And  the change has an empty screen reference evidence file for `reader` state `toc-open` at the desktop size
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "1920x1080"

  @givn.added
  Scenario: Screen reference evidence with an invalid image header is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (toc-open)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `toc-open` at both default web sizes
    And  the change has an invalid image file for `reader` state `toc-open` at the desktop size
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "reader/1920x1080--toc-open.png"

  @givn.added
  Scenario: Screen reference evidence with mismatched dimensions is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (toc-open)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `toc-open` at both default web sizes
    And  the change has a screen reference image for `reader` state `toc-open` at the desktop size with dimensions 100x100
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "1920x1080"

  @givn.added
  Scenario: A terminal screen reference SVG must match the terminal size
    Given  a declared tui project with a complete valid visual contract
    And  a change "tui-change" whose design declares `Interface: tui` and `Screens: vault (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `vault` state `default` at both default terminal sizes
    And  the change has a terminal screen reference SVG for `vault` state `default` at the "120x40" size with dimensions 80x24
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change tui-change`
    Then  the command exits non-zero
    And  stderr contains "120x40"

  @givn.added
  Scenario: A declared project change still requires the visual verdict
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains no visual verdict
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "VISUAL-REVIEW"

  @givn.added
  Scenario: An unverified visual verdict cannot pass a declared visual change
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: UNVERIFIED"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "human sign-off"

  @givn.added
  Scenario: A declared visual change requires a confirmed Persona
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: none"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "confirmed Persona"

  @givn.added
  Scenario: A backend-only declared change passes review without visual evidence
    Given  a declared web project with a complete valid visual contract
    And  a change "backend-change" whose design records `Visual change: none` with reason "no rendered screen changes"
    And  the change's review.md contains "REVIEW: PASS"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change backend-change`
    Then  the command exits 0

  @givn.added
  Scenario: Review guidance names the declared evidence layout and verdict
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions review --change visual-ui-review`
    Then  stdout contains "evidence/visual/screens/"
    And  stdout contains "VISUAL-REVIEW: PASS"
    And  stdout contains "visual-diff.md"
    And  stdout contains "no Visual approval receipt"

  @givn.added
  Scenario: A declared visual change omitting the Visual Design Contract fails review
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design omits the Visual Design Contract
    And  the change's delta spec contains an @e2e scenario "Consumer runs the export command"
    And  the change's review.md contains "REVIEW: PASS"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "Visual Design Contract"

  @givn.added
  Scenario: A declared visual change without a design document fails review
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change has no design.md
    And  the change's delta spec contains an @e2e scenario "Consumer opens the dashboard"
    And  the change's review.md contains "REVIEW: PASS"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "Visual Design Contract"

  @givn.added
  Scenario: A review carrying both visual verdicts is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md also contains "VISUAL-REVIEW: UNVERIFIED"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "exactly one"

  @givn.added
  Scenario: An unknown persona disposition is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md declares the persona disposition "ghost-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "matches no file"

  @givn.added
  Scenario: A web reference using the SVG extension is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with SVG visual reference steps for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "wrong image extension"

  @givn.added
  Scenario: A removed reference that is still embedded is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's design lists removed reference "docs/design/screens/reader/1920x1080--default.png"
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "still embedded"

  @givn.added
  Scenario Outline: A screen reference image with invalid PNG content is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's desktop screen reference evidence for `reader` state `default` contains the image defect "<defect>"
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "not a valid PNG image"

    Examples:
      | defect |
      | truncated header |
      | missing IHDR |
      | zero dimensions |

  @givn.added
  Scenario Outline: A terminal screen reference image with invalid SVG content is refused
    Given  a declared tui project with a complete valid visual contract
    And  a change "tui-change" whose design declares `Interface: tui` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default terminal sizes
    And  the change has valid terminal screen reference evidence for `reader` state `default` at both default terminal sizes
    And  the change's terminal screen reference evidence for `reader` state `default` contains the SVG defect "<defect>"
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change tui-change`
    Then  the command exits non-zero
    And  stderr contains "not a valid SVG image"

    Examples:
      | defect |
      | root is not svg |
      | no root element |
      | malformed XML |
      | no dimensions |
      | invalid viewBox |
      | zero viewBox dimension |
      | non-integer dimension |

  @givn.added
  Scenario: A declared visual change without an Interface line fails review
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares a Visual Design Contract without an Interface line
    And  the change's delta spec contains an @e2e scenario "Consumer opens the dashboard"
    And  the change's review.md contains "REVIEW: PASS"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "Interface"

  @givn.added
  Scenario: A duplicate reference step is refused at review
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose two @e2e scenarios record `docs/design/screens/reader/1920x1080--default.png`
    And  the change's design declares `Interface: web` and `Screens: reader (default)`
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "duplicate visual reference step"

