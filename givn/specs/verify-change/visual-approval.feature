@visual-approval
Feature: Visual approval

  @e2e @visual-approval
  Scenario: Consumer requests visual approval and receives a pending request
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    When  the user runs `givn visual request --change visual-change`
    Then  the command exits 0
    And  the visual approval request records a digest and a request id
    And  the visual approval request records status "pending"
    And  the generated `visual-diff.md` embeds the before and after screenshots

  @e2e @visual-approval
  Scenario: Consumer approves a pending visual approval and receives a receipt
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change has a pending visual approval request
    When  the user runs `givn visual approve --change visual-change`
    Then  the command exits 0
    And  the visual approval receipt records decision "approved" and approval channel "agent-mediated"
    And  the visual approval receipt records the request id and digest of the pending request
    And  the visual approval receipt records a timestamp

  @e2e @visual-approval
  Scenario: Consumer rejects a pending visual approval and receives a rejection receipt
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change has a pending visual approval request
    When  the user runs `givn visual reject --change visual-change --note "layout regressed"`
    Then  the command exits 0
    And  the visual approval receipt records decision "rejected" and approval channel "agent-mediated"
    And  the visual approval receipt records decision "rejected" and the note "layout regressed"

  @visual-approval
  Scenario Outline: An invalid visual approval policy is refused without rewriting configuration
    Given  a givn project whose `givn/config.yaml` declaration is "<declaration>" and whose bytes are recorded
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr names "visual-approval"
    And  the `givn/config.yaml` bytes equal the recorded bytes
    Examples:
      | declaration |
      | visual-approval: always |
      | visual-approval: |
      | visual-approval: [required] |
      | visual-approval: {required: true} |
      | visual-approval: true |
      | visual-approval: 7 |
      | visual-approval: !custom required |

  @visual-approval
  Scenario: A project without a configuration file freezes the optional policy
    Given  a givn project with a givn directory but no configuration file
    When  the user starts a change "bare-change"
    Then  the change lock for "bare-change" records `visual-approval: optional`

  @visual-approval
  Scenario: A refused visual approval policy leaves no change directory
    Given  a givn project whose `givn/config.yaml` declaration is "visual-approval: always" and whose bytes are recorded
    When  the user runs `givn new refused-change`
    Then  the command exits non-zero
    And  stderr names "visual-approval"
    And  the `givn/config.yaml` bytes equal the recorded bytes
    And  the directory "givn/changes/refused-change" does not exist

  @visual-approval
  Scenario: The change lock records the visual approval policy from change start
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    When  the user starts a change "locked-change"
    Then  the change lock for "locked-change" records `visual-approval: required`

  @visual-approval
  Scenario: A mid-change edit cannot disable a required approval policy
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "locked-change" started from that declaration
    And  the change "locked-change" declares a complete visual change with passing review
    When  the user changes the visual approval policy to `optional`
    And  the user runs `givn check review --change locked-change`
    Then  the command exits non-zero
    And  stderr contains "Visual approval receipt"

  @visual-approval
  Scenario: A mid-change edit cannot enable a required policy for an existing change
    Given  a declared web project with a complete valid visual contract
    And  a change "locked-change" started from that declaration
    And  the change "locked-change" declares a complete visual change with passing review
    When  the user changes the visual approval policy to `required`
    And  the user runs `givn check review --change locked-change`
    Then  the command exits 0

  @visual-approval
  Scenario: The approval policy is core configuration and works without the ISE addon
    Given  a declared web project with a complete valid visual contract
    And  the project disables the `ise` addon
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

  @visual-approval
  Scenario: The visual approval policy is refused in givn/ise.yaml
    Given  a declared web project with a complete valid visual contract and `ise` effective
    And  the project adds `visual-approval: required` to `givn/ise.yaml`
    When  the user runs `givn lint`
    Then  the command exits non-zero
    And  stderr contains "visual-approval"

  @visual-approval
  Scenario: An approval without a pending request is refused
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    When  the user runs `givn visual approve --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "Visual approval request"
    And  no visual approval receipt exists

  @visual-approval
  Scenario: A stale visual approval request refuses a decision after the visual diff report changes
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change has a pending visual approval request
    And  the visual diff report changes after the approval request
    When  the user runs `givn visual approve --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "stale"
    And  no visual approval receipt exists

  @visual-approval
  Scenario: An unsupported approval channel is refused
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change has a pending visual approval request
    When  the user runs `givn visual approve --change visual-change --channel homing-pigeon`
    Then  the command exits non-zero
    And  stderr contains "homing-pigeon"
    And  no visual approval receipt exists

  @visual-approval
  Scenario: A tty approval channel requires an interactive terminal
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change has a pending visual approval request
    When  the user runs `givn visual approve --change visual-change --channel tty`
    Then  the command exits non-zero
    And  stderr contains "interactive terminal"
    And  no visual approval receipt exists

  @visual-approval
  Scenario: A human running the approve command in a terminal records a tty receipt
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change has a pending visual approval request
    When  the developer runs the visual approval command for "visual-change" in a terminal
    Then  the command exits 0
    And  the visual approval receipt records decision "approved" and approval channel "tty"

  @visual-approval
  Scenario: A backend-only declared change cannot request visual approval
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "backend-change" whose design records `Visual change: none` with reason "no rendered screen changes"
    When  the user runs `givn visual request --change backend-change`
    Then  the command exits non-zero
    And  stderr contains "visual diff"

  @visual-approval
  Scenario: A legacy project cannot request visual approval
    Given  a givn project without a `user-interfaces` key
    And  the user starts a change "legacy-change"
    When  the user runs `givn visual request --change legacy-change`
    Then  the command exits non-zero
    And  stderr contains "declared"

  @visual-approval
  Scenario Outline: A declared non-visual project cannot request visual approval
    Given  a givn project declaring `<declaration>` in `givn/config.yaml`
    And  the user starts a change "non-visual-change"
    When  the user runs `givn visual request --change non-visual-change`
    Then  the command exits non-zero
    And  stderr contains "declared"
    Examples:
      | declaration |
      | user-interfaces: [none] |
      | user-interfaces: [cli] |

  @visual-approval
  Scenario: A declared visual change without a visual diff cannot request visual approval
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "no-diff-change" whose design declares `Interface: web` and `Screens: reader (default)`
    When  the user runs `givn visual request --change no-diff-change`
    Then  the command exits non-zero
    And  stderr contains "visual diff"
    And  the file "givn/changes/no-diff-change/verification/visual-approval-request.json" does not exist

  @visual-approval
  Scenario Outline: A malformed or mismatched visual approval request refuses a decision
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change has a pending visual approval request
    And  the visual approval request field "<field>" is <value>
    When  the user runs `givn visual approve --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "<error>"
    And  no visual approval receipt exists
    Examples:
      | field | value | error |
      | schema | 2 | schema |
      | change | "other-change" | belongs to change |
      | status | "approved" | not pending |
      | digest_version | 2 | digest version |
      | digest_algorithm | "md5" | digest algorithm |
      | request_id | "" | missing request id |
      | digest | "" | missing digest |

  @visual-approval
  Scenario: A malformed visual approval request refuses a decision
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change has a pending visual approval request
    And  the visual approval request is malformed
    When  the user runs `givn visual approve --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "Visual approval request"
    And  no visual approval receipt exists

  @visual-approval
  Scenario: An unreadable visual approval request refuses a decision
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change has a pending visual approval request
    And  the visual approval request is not readable
    When  the user runs `givn visual approve --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "Visual approval request"
    And  no visual approval receipt exists

  @visual-approval
  Scenario Outline: A decision with a missing visual approval digest input is refused
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change has a pending visual approval request
    And  the visual approval digest input "<path>" is removed
    When  the user runs `givn visual approve --change visual-change`
    Then  the command exits non-zero
    And  stderr contains "<path>"
    And  no visual approval receipt exists
    Examples:
      | path |
      | visual-diff.md |
      | docs/design/design-system.md |

  @visual-approval
  Scenario: Rerunning a change with the same screenshot paths keeps the approval receipt valid
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has an approved visual approval receipt
    And  the project declares a complete run declaration
    And  the visual evidence images are rewritten in place
    When  the user runs `givn check review --change visual-change`
    Then  the command exits 0

  @visual-approval
  Scenario Outline: Non-approved inputs do not invalidate the approval receipt
    Given  a declared web project with a complete valid visual contract
    And  the project sets `visual-approval: required` in `givn/config.yaml`
    And  a change "visual-change" whose design declares `Interface: web` and `Screens: reader (default)`
    And  the change's delta spec contains an @e2e scenario with visual reference steps for `reader` state `default` at both default web sizes
    And  the change has valid screen reference evidence for `reader` state `default` at both default web sizes
    And  the change's review.md contains "VISUAL-REVIEW: PASS"
    And  the change's review.md contains "PERSONAS: fixture-persona"
    And  the change has an approved visual approval receipt
    And  the project declares a complete run declaration
    And  the approval-excluded file "<path>" changes after approval
    When  the user runs `givn check review --change visual-change`
    Then  the command exits 0
    Examples:
      | path |
      | docs/design/tokens.json |
      | review.md |
      | design.md |

  @visual-approval
  Scenario: Review guidance serves the agent-mediated visual approval flow
    Given  a declared web project with a complete valid visual contract
    When  the user runs `givn instructions review --change visual-ui-review`
    Then  stdout contains "givn visual request --change"
    And  stdout contains "givn visual approve --change"
    And  stdout contains "givn visual reject --change"
    And  stdout contains "agent-mediated"
    And  stdout contains "approval_channel"
    And  stdout contains "no Visual approval receipt"

  @visual-approval
  Scenario: Review guidance omits ISE rebuild approval rules while ISE is ineffective
    Given  a declared web project with a complete valid visual contract
    And  the project disables the `ise` addon
    When  the user runs `givn instructions review --change visual-ui-review`
    Then  stdout contains "givn visual request --change"
    And  stdout does not contain "adopted rebuild"
    And  stdout does not contain "discarded rebuild"

  @visual-approval
  Scenario: Review guidance serves ISE rebuild approval rules while ISE is effective
    Given  a declared web project with a complete valid visual contract and `ise` effective
    When  the user runs `givn instructions review --change visual-ui-review`
    Then  stdout contains "adopted rebuild"
    And  stdout contains "discarded rebuild"

  @visual-approval
  Scenario Outline: A legacy project cannot record a visual approval decision
    Given  a givn project without a `user-interfaces` key
    And  the user starts a change "legacy-change"
    When  the user runs `givn visual <decision> --change legacy-change`
    Then  the command exits non-zero
    And  stderr contains "legacy visual path is rejected in Givn 1.1.0"
    And  stderr contains "user-interfaces"
    Examples:
      | decision |
      | approve |
      | reject |
