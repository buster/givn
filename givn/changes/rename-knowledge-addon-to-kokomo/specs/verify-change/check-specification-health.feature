@givn.delta @check-specification-health
Feature: check-specification-health

  @givn.modified @check-specification-health @wip
  Scenario: A knowledge-mode persona reference resolves a shared persona record
    Given  a project root with givn/ initialised
    And  givn addon "kokomo" is "true"
    And  a change use-case document at "givn/changes/persona-change/specs/persona-change/usecase.md" records the persona "PER-001"
    And  a shared knowledge persona record "PER-001" exists
    When  the user runs `givn lint --change persona-change`
    Then  the command exits 0
    And  stderr does not contain "PER-001"

  @givn.modified @check-specification-health @wip
  Scenario: A knowledge-mode persona reference ignores an ideation persona file
    Given  a project root with givn/ initialised
    And  givn addon "kokomo" is "true"
    And  a change use-case document at "givn/changes/persona-change/specs/persona-change/usecase.md" records the persona "missing-persona"
    And  a project persona file "missing-persona" exists
    When  the user runs `givn lint --change persona-change`
    Then  the command exits 0
    And  stderr contains "[PERS ]"
    And  stderr contains "missing-persona"
