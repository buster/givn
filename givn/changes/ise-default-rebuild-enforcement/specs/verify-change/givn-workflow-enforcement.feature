@givn.delta @givn-workflow-enforcement
Feature: givn Workflow Enforcement

  @givn.added
  Scenario: Check design refuses an enforced change without a rebuild decision
    Given  an ise-enabled change whose design has no Ise rebuild decision and whose Ise configuration sets default_rebuild true
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "Rebuild decision"
    And    stderr contains "missing"

  @givn.added
  Scenario: Check design refuses a rebuild target outside source
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/tui` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the design records `Rebuild execution: same context`
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits non-zero
    And    stderr names "src/tui" and "source:"

  @givn.added
  Scenario: Check design refuses a rebuild target that is part of the Specification
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: docs/glossary.md` and whose Ise configuration sets default_rebuild true and source "docs/**"
    And    the design records `Rebuild execution: same context`
    And    the Ise configuration retains "docs/glossary.md" under `keep:`
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits non-zero
    And    stderr names "docs/glossary.md" and "keep:"

  @givn.added
  Scenario: Check design refuses a rebuild without a rebuild execution value
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and whose Ise configuration sets default_rebuild true and source "src/parser"
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "Rebuild execution"

  @givn.added
  Scenario: Check design accepts a rebuild with valid targets and execution
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the design records `Rebuild execution: same context`
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits 0
    And    stdout contains no "Rebuild decision" finding

  @givn.added
  Scenario: Check design accepts a skip with a non-empty reason
    Given  an ise-enabled change whose design records `Rebuild decision: skip` and `Rebuild skip reason: isolated fixture project` and whose Ise configuration sets default_rebuild true
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits 0
    And    stdout contains no "Rebuild skip reason" finding

  @givn.added
  Scenario: Check design refuses a skip with an empty reason
    Given  an ise-enabled change whose design records `Rebuild decision: skip` and an empty `Rebuild skip reason` and whose Ise configuration sets default_rebuild true
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "Rebuild skip reason"

  @givn.added
  Scenario: Check tasks applies the rebuild decision preflight before verification
    Given  an ise-enabled change whose design has no Ise rebuild decision and whose Ise configuration sets default_rebuild true
    And    the project records every verification command invocation
    When   the user runs `givn check tasks --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "Rebuild decision"
    And    no verification suite executes

  @givn.added
  Scenario: Check review refuses targeted evidence without a matching command
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the change otherwise passes the review preflight
    And    the change event log records a successful `ise clean` and check evidence without matching command entries
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "command"

  @givn.added
  Scenario: Check review refuses a session record from another change
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: fresh context` and whose Ise configuration sets default_rebuild true, fresh_subagent true, and source "src/parser"
    And    the review records `Rebuild execution: fresh context` and `Rebuild session: session-1`
    And    the change event log records the session "session-1" under another change
    And    the change otherwise passes the review preflight
    And    the change event log records Givn-source successful `ise clean` evidence for the declared targets with a removed path matching each target
    And    the change event log records Givn-source successful `ise check --since` evidence after the latest clean
    And    the change-instance token matches both step entries
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "session"

  @givn.added
  Scenario: Check review refuses a subagent record from another change
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: fresh context` and whose Ise configuration sets default_rebuild true, fresh_subagent true, and source "src/parser"
    And    the review records `Rebuild execution: fresh context` and `Rebuild subagent: rebuild-parser`
    And    the change event log records the subagent `rebuild-parser` under another change
    And    the change otherwise passes the review preflight
    And    the change event log records Givn-source successful `ise clean` evidence for the declared targets with a removed path matching each target
    And    the change event log records Givn-source successful `ise check --since` evidence after the latest clean
    And    the change-instance token matches both step entries
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "subagent"

  @givn.added
  Scenario: Check review refuses a name-only session record
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: fresh context` and whose Ise configuration sets default_rebuild true, fresh_subagent true, and source "src/parser"
    And    the review records `Rebuild execution: fresh context` and `Rebuild session: session-1`
    And    the change event log records a name-only session `session-1`
    And    the change otherwise passes the review preflight
    And    the change event log records Givn-source successful `ise clean` evidence for the declared targets with a removed path matching each target
    And    the change event log records Givn-source successful `ise check --since` evidence after the latest clean
    And    the change-instance token matches both step entries
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "session"

  @givn.added
  Scenario: Check review refuses check evidence with different declared targets
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the change otherwise passes the review preflight
    And    the change event log records a successful `ise clean` and a check with different declared targets
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "targets"

  @givn.added
  Scenario: Check review refuses check evidence with empty declared targets against a non-empty clean
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the change otherwise passes the review preflight
    And    the change event log records a successful `ise clean` and a check with empty declared targets
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "targets"

  @givn.added
  Scenario: Check review refuses a rebuild without clean evidence
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the design records `Rebuild execution: same context`
    And    the change otherwise passes the review preflight
    And    the change event log records no successful `ise clean` for the declared targets
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "ise clean"

  @givn.added
  Scenario: Check review refuses a rebuild without check evidence
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the design records `Rebuild execution: same context`
    And    the change otherwise passes the review preflight
    And    the change event log records a successful `ise clean` for the declared targets
    And    the change event log records no successful `ise check --since` after the clean
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "ise check --since"

  @givn.added
  Scenario: Check review refuses a skip without the reviewed confirmation
    Given  an ise-enabled change whose design records `Rebuild decision: skip` and `Rebuild skip reason: isolated fixture project` and whose Ise configuration sets default_rebuild true
    And    the change otherwise passes the review preflight
    And    the review records no `Rebuild skip confirmed` line
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "Rebuild skip confirmed"

  @givn.added
  Scenario: Check review accepts a rebuild with clean and check evidence
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the design records `Rebuild execution: same context`
    And    the review records `Rebuild execution: same context`
    And    the change otherwise passes the review preflight
    And    the change event log records Givn-source successful `ise clean` evidence for the declared targets with a removed path matching each target
    And    the change event log records Givn-source successful `ise check --since` evidence after the latest clean
    And    the change-instance token matches both step entries
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits 0
    And    stdout contains no "ise rebuild evidence" finding

  @givn.added
  Scenario: Check review requires fresh-context proof when fresh_subagent is true
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: fresh context` and whose Ise configuration sets default_rebuild true, fresh_subagent true, and source "src/parser"
    And    the change otherwise passes the review preflight
    And    the review records `Rebuild execution: fresh context` without a session or subagent reference
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "session"

  @givn.added
  Scenario: Check review accepts a fresh-context rebuild with a matching subagent record
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: fresh context` and whose Ise configuration sets default_rebuild true, fresh_subagent true, and source "src/parser"
    And    the review records `Rebuild execution: fresh context` and `Rebuild subagent: rebuild-parser`
    And    the change otherwise passes the review preflight
    And    the change event log records Givn-source successful `ise clean` evidence for the declared targets with a removed path matching each target
    And    the change event log records Givn-source successful `ise check --since` evidence after the latest clean
    And    the change-instance token matches both step entries
    When   the agent reports a subagent named "rebuild-parser"
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits 0

  @givn.added @e2e
  Scenario: Consumer runs check design on an enforced change and is blocked without a decision
    Given  an ise-enabled project with an active change whose design has no Ise rebuild decision and whose Ise configuration sets default_rebuild true
    When   the user invokes `givn check design --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "Rebuild decision"
    And    the terminal transcript is captured for this scenario

  @givn.added @e2e
  Scenario: Consumer runs check review on an enforced rebuild and receives the evidence failure
    Given  an ise-enabled project with a change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the design records `Rebuild execution: same context`
    And    the change otherwise passes the review preflight
    And    the review records `Rebuild execution: same context`
    When   the user invokes `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "ise clean"
    And    the terminal transcript is captured for this scenario

  @givn.added
  Scenario: Check design accepts an exact-line enforced record
    Given  an ise-enabled change whose design records the exact lines `Rebuild decision: skip` and `Rebuild skip reason: isolated fixture project` and whose Ise configuration sets default_rebuild true
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits 0
    And    stdout contains no "Rebuild decision" finding

  @givn.added
  Scenario: Check design ignores fenced and commented decision examples
    Given  an ise-enabled change whose design contains only a fenced `Rebuild decision: skip` example and an HTML comment with `Rebuild decision: rebuild` and whose Ise configuration sets default_rebuild true
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits non-zero
    And    stderr names "Rebuild decision" and "missing"

  @givn.added
  Scenario: Check design refuses a repeated decision line
    Given  an ise-enabled change whose design records two `Rebuild decision:` lines and whose Ise configuration sets default_rebuild true
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "repeated"

  @givn.added
  Scenario: Check design refuses an unknown decision value
    Given  an ise-enabled change whose design records `Rebuild decision: maybe` and whose Ise configuration sets default_rebuild true
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "maybe"
    And    stderr contains "rebuild"
    And    stderr contains "skip"

  @givn.added
  Scenario: Check design refuses a target outside the project
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: ../src/parser` and whose Ise configuration sets default_rebuild true and source "src/**"
    And    the design records `Rebuild execution: same context`
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "../src/parser"
    And    stderr contains "project"

  @givn.added
  Scenario: Check design leaves an absent target to the evidence phase
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/missing` and whose Ise configuration sets default_rebuild true and source "src/**"
    And    the design records `Rebuild execution: same context`
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits 0
    And    stdout contains no "Rebuild targets" finding

  @givn.added
  Scenario: Check review refuses a change without the enforced decision
    Given  an ise-enabled change whose design has no Ise rebuild decision and whose Ise configuration sets default_rebuild true
    And    the change otherwise passes the review preflight
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "Rebuild decision"

  @givn.added
  Scenario: Check review refuses a skip confirmed only in review
    Given  an ise-enabled change whose design records `Rebuild decision: skip` and `Rebuild skip reason: isolated fixture project` and whose Ise configuration sets default_rebuild true
    And    the change otherwise passes the review preflight
    And    the review records `Rebuild skip confirmed: isolated fixture project`
    And    the design-review records no `Rebuild skip confirmed` line
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "Rebuild skip confirmed"

  @givn.added
  Scenario: Check review refuses a skip confirmed only in design-review
    Given  an ise-enabled change whose design records `Rebuild decision: skip` and `Rebuild skip reason: isolated fixture project` and whose Ise configuration sets default_rebuild true
    And    the change otherwise passes the review preflight
    And    the design-review records `Rebuild skip confirmed: isolated fixture project`
    And    the review records no `Rebuild skip confirmed` line
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "Rebuild skip confirmed"

  @givn.added
  Scenario: Check review refuses a mismatched skip reason
    Given  an ise-enabled change whose design records `Rebuild decision: skip` and `Rebuild skip reason: isolated fixture project` and whose Ise configuration sets default_rebuild true
    And    the change otherwise passes the review preflight
    And    the design-review and review record `Rebuild skip confirmed: a different reason`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "mismatch"

  @givn.added
  Scenario: Check review accepts a reviewed skip
    Given  an ise-enabled change whose design records `Rebuild decision: skip` and `Rebuild skip reason: isolated fixture project` and whose Ise configuration sets default_rebuild true
    And    the change otherwise passes the review preflight
    And    the design-review records `Rebuild skip confirmed: isolated fixture project`
    And    the review records `Rebuild skip confirmed: isolated fixture project`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits 0
    And    stdout contains no "Rebuild skip confirmed" finding

  @givn.added
  Scenario: Check review requires the same execution value in design and review
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: fresh context` and whose Ise configuration sets default_rebuild true, fresh_subagent true, and source "src/parser"
    And    the change otherwise passes the review preflight
    And    the review records `Rebuild execution: same context` and `Rebuild session: session-1`
    And    the change event log records the session "session-1"
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "mismatch"
    And    stderr contains "fresh context"
    And    stderr contains "same context"

  @givn.added
  Scenario: Check review accepts a fresh-context rebuild with a matching session record
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: fresh context` and whose Ise configuration sets default_rebuild true, fresh_subagent true, and source "src/parser"
    And    the change otherwise passes the review preflight
    And    the review records `Rebuild execution: fresh context` and `Rebuild session: session-1`
    And    the change event log records Givn-source successful `ise clean` evidence for the declared targets with a removed path matching each target
    And    the change event log records Givn-source successful `ise check --since` evidence after the latest clean
    And    the change-instance token matches both step entries
    When   the agent reports a session named "session-1"
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits 0

  @givn.added
  Scenario: Check review refuses an agent-reported evidence entry
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the change otherwise passes the review preflight
    And    the change event log records an agent-reported `ise clean` entry for the declared targets
    And    the change event log records a successful `ise check --since` after the clean
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr names "Givn" and "evidence"

  @givn.added
  Scenario: Check review refuses a dry-run clean
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the change otherwise passes the review preflight
    And    the change event log records only a dry-run `ise clean` entry for the declared targets
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "ise clean"

  @givn.added
  Scenario: Check review accepts a whole-system clean for a component rebuild
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the change otherwise passes the review preflight
    And    the change event log records a whole-system `ise clean` with a positive removal count
    And    the change event log records a successful `ise check --since` after the clean
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits 0

  @givn.added
  Scenario: Check review refuses a check before the clean
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the change otherwise passes the review preflight
    And    the change event log records a successful `ise check --since` before the clean
    And    the change event log records a successful `ise clean` after the check
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "latest clean"

  @givn.added
  Scenario: Check review refuses a check with a different revision
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the change otherwise passes the review preflight
    And    the change event log records a successful `ise clean` for the declared targets at revision "base-1"
    And    the change event log records a successful `ise check --since base-2` after the clean
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr names "base-2" and "base-1"

  @givn.added
  Scenario: Check review refuses a clean that did not remove the declared target
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/missing` and `Rebuild execution: same context` and whose Ise configuration sets default_rebuild true and source "src/**"
    And    the change otherwise passes the review preflight
    And    the change event log records a successful `ise clean` for the declared targets with no removed path matching "src/missing"
    And    the change event log records a successful `ise check --since` after the latest clean
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr names "src/missing" and "not removed"

  @givn.added
  Scenario: Check design refuses a rebuild without targets
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` and `Rebuild execution: same context` and whose Ise configuration sets default_rebuild true and source "src/parser"
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "Rebuild targets"

  @givn.added
  Scenario: Check design refuses repeated target and execution lines
    Given  an ise-enabled change whose design records two `Rebuild targets:` lines and two `Rebuild execution:` lines and whose Ise configuration sets default_rebuild true and source "src/parser"
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "repeated"

  @givn.added
  Scenario: Check design refuses an unknown execution value
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: isolated` and whose Ise configuration sets default_rebuild true and source "src/parser"
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "isolated"
    And    stderr contains "fresh context"
    And    stderr contains "same context"

  @givn.added
  Scenario: Check review accepts a truncated command label with structured evidence
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the change otherwise passes the review preflight
    And    the change event log records a truncated command label with the structured clean and check evidence for the declared targets
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits 0

  @givn.added
  Scenario: Check review refuses a clean with no removed files
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the change otherwise passes the review preflight
    And    the change event log records a successful `ise clean` for the declared targets with removed 0
    And    the change event log records a successful `ise check --since` after the clean
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "insufficient"

  @givn.added
  Scenario: Check design refuses repeated skip reason lines
    Given  an ise-enabled change whose design records `Rebuild decision: skip` and two `Rebuild skip reason:` lines and whose Ise configuration sets default_rebuild true
    When   the user runs `givn check design --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "repeated"

  @givn.added
  Scenario: Check review refuses a failed check command
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the change otherwise passes the review preflight
    And    the change event log records a successful `ise clean` for the declared targets
    And    the change event log records only a failed `ise check --since` after the clean
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "ise check --since"

  @givn.added
  Scenario: Check tasks keeps the existing missing configuration error
    Given  an ise-enabled change with no Ise configuration
    When   the user runs `givn check tasks --change enforced-change`
    Then   the command exits non-zero
    And    stderr names the Ise configuration as missing
    And    stderr contains no "Rebuild decision"

  @givn.added
  Scenario: Check review keeps the existing invalid configuration error
    Given  an ise-enabled change with an invalid Ise configuration
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr names the Ise configuration and the offending key
    And    stderr contains no "Rebuild decision"

  @givn.added
  Scenario: Old evidence for the same change id after archive does not count
    Given  an archived change "enforced-change" carrying old clean and check evidence with instance token "old"
    And    a new active change "enforced-change" with the same design record and instance token "new"
    And    the new change otherwise passes the review preflight
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr names "instance" and "different change instance"

  @givn.added
  Scenario Outline: The new gate follows the additional opt-in while old locked functions keep their baseline
    Given  a project with <project>, a change lock that records <lock>, an active change, and an Ise configuration whose e2e path overlaps its source
    When   the user runs `givn check design` and `givn check tasks`
    Then   `givn check design` exits 0
    And    `givn check tasks` <old_boundary>
    And    `givn instructions implement` <implement_result>

    Examples:
      | project | lock | old_boundary | implement_result |
      | ise disabled | ise true | still refuses the existing ISE boundary | remains unknown |
      | ise enabled | ise false | does not refuse the existing ISE boundary | remains unknown |

  @givn.added
  Scenario: Check review refuses a two-target rebuild where only one target was removed
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser, src/tui` and `Rebuild execution: same context` and whose Ise configuration sets default_rebuild true and source "src/**"
    And    the change otherwise passes the review preflight
    And    the change event log records a successful `ise clean` with a removed path matching "src/parser" and no removed path matching "src/tui"
    And    the change event log records a successful `ise check --since` after the latest clean
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr names "src/tui" and "not removed"

  @givn.added
  Scenario: Check review refuses a later clean without its check
    Given  an ise-enabled change whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context` and whose Ise configuration sets default_rebuild true and source "src/parser"
    And    the change otherwise passes the review preflight
    And    the change event log records clean A with a removed path matching "src/parser" and check A after it
    And    the change event log records a later clean B with a removed path matching "src/parser" and no check after B
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr names "latest clean" and "ise check --since"

  @givn.added
  Scenario: Check review refuses missing evidence when recording is off
    Given  an ise-enabled change with an active opt-in whose development record mode is off and whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context`
    And    the change otherwise passes the review preflight
    And    the review records `Rebuild execution: same context`
    And    the change event log contains no evidence entries
    When   the user runs `givn check review --change enforced-change`
    Then   the command exits non-zero
    And    stderr names "recording" and "evidence"
