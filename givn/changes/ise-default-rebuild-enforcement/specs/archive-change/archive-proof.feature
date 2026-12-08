@givn.delta @archive-proof
Feature: Archive proof

  @givn.added @wip
  Scenario: Archive refuses an enforced change without the enforced rebuild decision before moving
    Given  a completed change with ise effective and default_rebuild true whose design has no enforced Rebuild decision
    And    the change otherwise passes the archive preflight
    And    the project declares a complete run declaration
    When   the user runs `givn archive --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "Rebuild decision"
    And    the change directory is still under givn/changes/
    And    no archive candidate is published

  @givn.added @wip
  Scenario: Archive refuses an enforced rebuild without clean evidence before moving
    Given  a completed change with ise effective and default_rebuild true whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context`
    And    the change otherwise passes the archive preflight
    And    the change event log records no Givn-source successful `ise clean` evidence for the declared targets
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn archive --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "ise clean"
    And    the change directory is still under givn/changes/

  @givn.added @wip
  Scenario: Archive refuses an enforced rebuild without check evidence before moving
    Given  a completed change with ise effective and default_rebuild true whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context`
    And    the change otherwise passes the archive preflight
    And    the change event log records Givn-source successful `ise clean` evidence for the declared targets
    And    the change event log records no Givn-source successful `ise check --since` evidence after the clean
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn archive --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "ise check --since"
    And    the change directory is still under givn/changes/

  @givn.added @wip
  Scenario: Archive refuses an enforced skip without the reviewed confirmation
    Given  a completed change with ise effective and default_rebuild true whose design records `Rebuild decision: skip` and `Rebuild skip reason: isolated fixture project`
    And    the change otherwise passes the archive preflight
    And    the review records no `Rebuild skip confirmed` line
    When   the user runs `givn archive --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "Rebuild skip confirmed"
    And    the change directory is still under givn/changes/

  @givn.added @wip
  Scenario: Archive refuses a skip confirmed only in review
    Given  a completed change with ise effective and default_rebuild true whose design records `Rebuild decision: skip` and `Rebuild skip reason: isolated fixture project`
    And    the change otherwise passes the archive preflight
    And    the design-review records no `Rebuild skip confirmed` line
    And    the review records `Rebuild skip confirmed: isolated fixture project`
    When   the user runs `givn archive --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "Rebuild skip confirmed"
    And    the change directory is still under givn/changes/

  @givn.added @wip
  Scenario: Archive accepts a reviewed skip before moving
    Given  a completed change with ise effective and default_rebuild true whose design records `Rebuild decision: skip` and `Rebuild skip reason: isolated fixture project`
    And    the design-review records `Rebuild skip confirmed: isolated fixture project`
    And    the review records `Rebuild skip confirmed: isolated fixture project`
    And    the change otherwise passes the archive preflight
    When   the user runs `givn archive --change enforced-change`
    Then   the command exits 0
    And    the change directory has been moved to givn/archive/

  @givn.added @wip
  Scenario: Archive preserves the instance token for an enforced rebuild
    Given  a completed change with ise effective and default_rebuild true whose design records `Rebuild decision: rebuild` with `Rebuild targets: src/parser` and `Rebuild execution: same context`
    And    the change has Givn-source clean and check evidence and a committed `.ise-rebuild-instance` token
    And    the change otherwise passes the archive preflight
    And    the review records `Rebuild execution: same context`
    When   the user runs `givn archive --change enforced-change`
    Then   the command exits 0
    And    `givn/archive/enforced-change/.ise-rebuild-instance` exists with the same token
