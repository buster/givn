Feature: Visual Review Gate

  @e2e
  Scenario: Review guidance requires the visual verdict and persona lenses
    Given  a givn project
    When  the user runs `givn instructions review --change visual-ui-review`
    Then  stdout contains "VISUAL-REVIEW: PASS"
    And  stdout contains "confirmed Persona"
    And  stdout contains "vision"
    And  stdout contains "transcript"

  Scenario: Review guidance treats style improvements as contract updates
    Given  a givn project
    When  the user runs `givn instructions review --change visual-ui-review`
    Then  stdout contains "pixel-level"
    And  stdout contains "improvement"
    And  stdout contains "updates the contract"

  Scenario: Review guidance records an unverified verdict without vision
    Given  a givn project
    When  the user runs `givn instructions review --change visual-ui-review`
    Then  stdout contains "VISUAL-REVIEW: UNVERIFIED"
    And  stdout contains "human sign-off"

  Scenario: The review template carries the visual review section
    Given  a project root with givn/ initialised
    When  the user runs `givn eject review:template`
    Then  the command succeeds
    And  the ejected review template contains "VISUAL-REVIEW: PASS"
    And  the ejected review template contains "persona"

  Scenario: Synchronized review guidance carries the visual block
    Given  a givn project with all agent skill targets enabled
    When  the user runs `givn skills sync`
    Then  the generated givn-review guidance directs the reviewer to the review instruction
    And  the served review instruction contains "VISUAL-REVIEW: PASS"
    And  the served review instruction contains "confirmed Persona"
    And  the served review instruction contains "no pixel-level"

  Scenario: Review guidance tests the opposite interface classification
    Given  a givn project
    When  the user runs `givn instructions review --change visual-review-gate`
    Then  stdout contains "opposite classification"
    And  stdout contains "rendered page is a Web UI"
    And  stdout contains "restates"

  Scenario: Review guidance fails a deferral without an operator decision
    Given  a givn project
    When  the user runs `givn instructions review --change visual-review-gate`
    Then  stdout contains "deferral"
    And  stdout contains "operator decision"
    And  stdout contains "fails the review"

  Scenario: Review guidance records the persona review
    Given  a givn project
    When  the user runs `givn instructions review --change visual-review-gate`
    Then  stdout contains "Persona review for every confirmed Persona"
    And  stdout contains "at least one confirmed Persona"
    And  stdout contains "record the reason"

  Scenario: Review guidance names the state screenshots the vision review saw
    Given  a givn project
    When  the user runs `givn instructions review --change visual-review-gate`
    Then  stdout contains "state screenshots the review saw"
    And  stdout contains "each declared UI state"

  Scenario: Review guidance exempts Interface none from the persona gate
    Given  a givn project
    When  the user runs `givn instructions review --change visual-review-gate`
    Then  stdout contains "Interface: none"
    And  stdout contains "exempt"

  @e2e @visual-review-gate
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

  @visual-review-gate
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

  @visual-review-gate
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

  @visual-review-gate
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

  @visual-review-gate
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

  @visual-review-gate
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

  @visual-review-gate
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

  @visual-review-gate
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

  @visual-review-gate
  Scenario: A backend-only declared change passes review without visual evidence
    Given  a declared web project with a complete valid visual contract
    And  a change "backend-change" whose design records `Visual change: none` with reason "no rendered screen changes"
    And  the change's review.md contains "REVIEW: PASS"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change backend-change`
    Then  the command exits 0

  @visual-review-gate
  Scenario: Review guidance names the declared evidence layout and verdict
    Given  a givn project declaring `user-interfaces: [web]` in `givn/config.yaml`
    When  the user runs `givn instructions review --change visual-ui-review`
    Then  stdout contains "evidence/visual/screens/"
    And  stdout contains "VISUAL-REVIEW: PASS"
    And  stdout contains "visual-diff.md"
    And  stdout contains "no Visual approval receipt"

  @visual-review-gate
  Scenario: A declared visual change omitting the Visual Design Contract fails review
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design omits the Visual Design Contract
    And  the change's delta spec contains an @e2e scenario "Consumer runs the export command"
    And  the change's review.md contains "REVIEW: PASS"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "Visual Design Contract"

  @visual-review-gate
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

  @visual-review-gate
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

  @visual-review-gate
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

  @visual-review-gate
  Scenario: A web reference using the SVG extension is refused
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with SVG visual reference steps for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "does not match"
    And  stderr contains "<screen-capture-size>--<state>.png"

  @visual-review-gate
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

  @visual-review-gate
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

  @visual-review-gate
  Scenario: A declared visual change without an Interface line fails review
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares a Visual Design Contract without an Interface line
    And  the change's delta spec contains an @e2e scenario "Consumer opens the dashboard"
    And  the change's review.md contains "REVIEW: PASS"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "Interface"

  @visual-review-gate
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

  @visual-review-gate
  Scenario: A required approval policy refuses review with only an agent PASS
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "Visual approval receipt"
    And  stderr contains "missing"

  @visual-review-gate
  Scenario: A declared visual change with an approved receipt passes review when required
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has an approved visual approval receipt
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits 0

  @visual-review-gate
  Scenario: A rejected approval receipt refuses review
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has a rejected visual approval receipt
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "rejected"

  @visual-review-gate
  Scenario Outline: A stale approval receipt refuses review after a visual contract Markdown file changes
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has an approved visual approval receipt
    And  the project declares a complete run declaration
    And  the visual approval digest input "<path>" changes after approval
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "stale"
    Examples:
      | path |
      | docs/design/design-system.md |
      | docs/design/screens/reader.md |

  @visual-review-gate
  Scenario: An approval receipt with an unsupported digest version is refused
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has an approved visual approval receipt
    And  the project declares a complete run declaration
    And  the visual approval receipt digest version is changed to 2
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "digest version"

  @visual-review-gate
  Scenario: A malformed approval receipt refuses review
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has an approved visual approval receipt
    And  the project declares a complete run declaration
    And  the visual approval receipt is malformed
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "Visual approval receipt"

  @visual-review-gate
  Scenario Outline: An approval receipt with an unsupported or mismatched field is refused
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    And  the change has an approved visual approval receipt
    And  the visual approval receipt field "<field>" is <value>
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "<error>"
    Examples:
      | field | value | error |
      | schema | 2 | schema |
      | change | "other-change" | belongs to change |
      | digest_algorithm | "md5" | digest algorithm |
      | request_id | "" | missing request id |
      | timestamp | null | Visual approval receipt |

  @visual-review-gate
  Scenario: An unreadable approval receipt refuses review
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    And  the change has an approved visual approval receipt
    And  the visual approval receipt is not readable
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "Visual approval receipt"

  @visual-review-gate
  Scenario: A declared web change with a non-visual contract interface is refused without an approval finding
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: none` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "Interface"
    And  stderr does not contain "Visual approval receipt"

  @visual-review-gate
  Scenario: A project without the visual approval policy key requires no approval receipt
    Given  a declared web project with a complete valid visual contract
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits 0

  @visual-review-gate
  Scenario: An explicit optional approval policy requires no approval receipt
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: optional` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits 0

  @visual-review-gate
  Scenario: A backend-only declared change requires no approval receipt under a required policy
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "backend-change" whose design records `Visual change: none` with reason "no rendered screen changes"
    And  the change's review.md contains "REVIEW: PASS"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change backend-change`
    Then  the command exits 0

  @visual-review-gate
  Scenario: A declared none project passes review under a required approval policy
    Given  a givn project declaring `user-interfaces: [none]` in `givn/config.yaml`
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "none-change" whose design omits the Visual Design Contract
    And  the change's review.md contains "REVIEW: PASS"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change none-change`
    Then  the command exits 0

  @visual-review-gate
  Scenario: A declared cli change passes review under a required approval policy
    Given  a givn project declaring `user-interfaces: [cli]` in `givn/config.yaml`
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "cli-change" whose design declares `Interface: cli`
    And  the change's delta spec contains an @e2e scenario "Consumer runs the export command"
    And  the change has a captured transcript for "Consumer runs the export command"
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change cli-change`
    Then  the command exits 0

  @visual-review-gate
  Scenario: An undeclared project is refused by the review gate
    Given  a givn project without a `user-interfaces` key
    And  a change that has passed design-review
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change test-change`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"

  @visual-review-gate
  Scenario: A legacy project is refused by review under a required approval policy
    Given  a legacy project with a required approval policy and a visual change
    When  the user runs `givn check review --change test-change`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"

  @visual-review-gate
  Scenario: A terminal screen reference PNG must match the terminal size
    Given  a declared tui project with a complete valid visual contract
    And  a change "tui-change" whose design declares `Interface: tui` and `Screens: vault (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `vault` state `default` at both default terminal sizes
    And  the change has a terminal screen reference PNG for `vault` state `default` at the "80x24" size with dimensions 80x24
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change tui-change`
    Then  the command exits non-zero
    And  stderr contains "expected 800x480 px for cells 80x24"
    And  stderr contains "got 80x24 px"

  @visual-review-gate
  Scenario: A terminal screenshot with the declared pixel size passes review
    Given  a declared tui project with a complete valid visual contract
    And  a change "tui-change" whose design declares `Interface: tui` and `Screens: vault (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `vault` state `default` at both default terminal sizes
    And  the change has valid terminal screen reference evidence for `vault` state `default` at both default terminal sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change tui-change`
    Then  the command exits 0

  @visual-review-gate
  Scenario: A knowledge-mode visual review resolves a shared persona disposition
    Given  a declared web project with a complete valid visual contract
    And  the project has a valid knowledge vault with the knowledge addon enabled
    And  a shared knowledge persona record "PER-001" exists
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (toc-open)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `toc-open` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `toc-open` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: PER-001"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits 0

  @visual-review-gate
  Scenario: A knowledge-mode visual review rejects a persona missing from the knowledge vault
    Given  a declared web project with a complete valid visual contract
    And  the project has a valid knowledge vault with the knowledge addon enabled
    And  a project persona file "PER-999" exists
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (toc-open)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `toc-open` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `toc-open` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: PER-999"
    And  the project declares a complete run declaration
    When  the user runs `givn check review --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "knowledge/personas"
    And  stderr contains "PER-999"
