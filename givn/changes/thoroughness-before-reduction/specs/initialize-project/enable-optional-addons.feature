@givn.delta @enable-optional-addons
Feature: enable-optional-addons

  @givn.modified @wip
  Scenario: givn skills sync includes skill and command addons when enabled
    Given  a project with domain_modeling and arc42 enabled
    When  the user runs `givn skills sync`
    Then  the report names the domain-modeling and givn-challenge skills
    And  the report does not name the dev-principles skill
    And  the report names no generated commands
    And  no separate grill-me or grill-with-docs guidance is generated

  @givn.modified @wip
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

  @givn.modified @wip
  Scenario: The communication block binds documentation to named artifacts
    Given  an initialized addon-free project
    When  the user runs `givn addons enable communication_policy`
    Then  the managed communication block requires tables for command, flag, and key mappings
    And  the managed communication block sends fallback and error-string rules to specs and help
    And  the managed communication block keeps quick start free of validation rules and exit codes
    And  the managed communication block forbids creating documentation that can be omitted without losing needed information
    And  the managed communication block names no documentation file or README line budget
    And  the managed communication block is at most 300 words
