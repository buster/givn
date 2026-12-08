@givn.delta @serve-extended-rules
Feature: The served instruction carries the built-in guidance and the project's extension

  @givn.modified @wip
  Scenario: The ise instruction reflects configured rebuild guidance and fresh subagent setting
    Given  an ise-enabled project with the skills synchronized and the Ise configuration setting guidance scope "system", access "working-tree", outcome "adopt", fresh_subagent true, and default_rebuild true
    When  the user requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction states the configured rebuild guidance with scope "system", access "working-tree", and outcome "adopt"
    And  the served instruction states that the three rebuild axes are guidance and that default rebuild is enforced when true
    And  the served instruction includes fresh subagent rebuild guidance
    And  the served instruction states that fresh subagents are the default rebuild context
    And  the served text does not describe the enforced record as unenforced

  @givn.added @wip
  Scenario Outline: The enforced rebuild section is served for the design and downstream guidance
    Given  an ise-enabled project with an active change whose Ise configuration sets guidance default_rebuild true
    When  the author requests the "<instruction>" instructions through the Givn CLI
    Then  the command exits 0
    And  the served text names the effective scope, fresh_subagent, and default_rebuild values
    And  the served text names the `Rebuild decision` values
    And  the served text names `Rebuild targets`, `Rebuild execution`, and `Rebuild skip reason`
    And  the served text names "givn ise clean" and "givn ise check --since"
    And  the served text does not describe the enforced record as unenforced

    Examples:
      | instruction |
      | design |
      | design-review |
      | tasks |
      | implement |
      | review |

  @givn.added @wip
  Scenario: The active design guidance rewrites the execution placement claim
    Given  an ise-enabled project with the skills synchronized and the Ise configuration setting guidance default_rebuild true
    When   the consumer requests the design guidance for an active change
    Then   the command exits 0
    And    the served design text carries the active execution placement rule
    And    the served design text does not carry the baseline execution placement claim

  @givn.added @wip
  Scenario: The inactive design guidance keeps the advisory-only sentence
    Given  an ise-enabled project with the skills synchronized and the Ise configuration setting guidance default_rebuild false
    When   the consumer requests the design guidance for an active change
    Then   the command exits 0
    And    the served text states that check and archive do not enforce the configured guidance

  @givn.added @wip
  Scenario: The inactive ise guidance keeps the advisory-only sentence
    Given  an ise-enabled project with default_rebuild false
    When   the user requests the `ise` instruction
    Then   the command exits 0
    And    the served text states that check and archive do not enforce the configured guidance

  @givn.added @e2e @wip
  Scenario: The implement instruction is served as its own id
    Given  an ise-enabled project with an active change whose change lock records ise true and whose Ise configuration sets guidance default_rebuild true
    When  the agent requests `givn instructions implement --change enforced-change`
    Then  the command exits 0
    And  the served content carries the implementation-step rules
    And  the served content carries the enforced rebuild section
    And  the terminal transcript is captured for this scenario

  @givn.added @wip
  Scenario Outline: The enforced rebuild section is omitted for an inactive setting
    Given  an ise-enabled project with an active change whose Ise configuration <setting>
    When   the author requests the "<instruction>" instructions through the Givn CLI
    Then   the command exits 0
    And    the served text does not name `Rebuild decision: rebuild`
    And    the served text does not name `Rebuild skip confirmed`

    Examples:
      | setting | instruction |
      | sets guidance default_rebuild false | design |
      | sets guidance default_rebuild false | design-review |
      | sets guidance default_rebuild false | tasks |
      | sets guidance default_rebuild false | review |
      | sets guidance default_rebuild false | ise |
      | omits the default rebuild setting | design |
      | omits the default rebuild setting | design-review |
      | omits the default rebuild setting | tasks |
      | omits the default rebuild setting | review |
      | omits the default rebuild setting | ise |

  @givn.added @wip
  Scenario: The ise instruction documents the default-rebuild enforcement
    Given  an ise-enabled project whose Ise configuration sets guidance default_rebuild true
    When  the user requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction names `Rebuild decision`, `Rebuild targets`, `Rebuild execution`, and `Rebuild skip reason`
    And  the served instruction states that the enforced `Rebuild decision` is distinct from the three-axis `Ise rebuild decision`
    And  the served instruction names `Rebuild skip confirmed`
    And  the served instruction names `givn check design`, `givn check tasks`, `givn check review`, and `givn archive`
    And  the served instruction states that the enforcement applies only while `ise` is effective and `default_rebuild` is true

  @givn.added @wip
  Scenario Outline: The implement instruction is unavailable when opt-in is inactive
    Given  a project with <ise_state>, <config_state>, and an active change
    When   the agent requests `givn instructions implement --change enforced-change`
    Then   the command exits non-zero
    And    stderr contains "unknown artifact 'implement'"
    And    stderr does not list "implement" in the known ids

    Examples:
      | ise_state | config_state |
      | ise disabled | valid leftover with default_rebuild true |
      | ise disabled | invalid leftover |
      | ise enabled | default_rebuild false |
      | ise enabled | default_rebuild absent |
      | ise enabled | invalid configuration |
      | ise enabled | missing configuration |

  @givn.added @wip
  Scenario Outline: The implement id follows the additional lock-aware opt-in
    Given  a project with <project>, a change lock that records <lock>, and an active change whose Ise configuration sets default_rebuild true
    When   the agent requests `givn instructions implement --change enforced-change`
    Then   the command <result>
    And    the known ids <known>

    Examples:
      | project | lock | result | known |
      | ise disabled | ise true | exits non-zero | do not list implement |
      | ise disabled | ise false | exits non-zero | do not list implement |
      | ise enabled | ise false | exits non-zero | do not list implement |
      | ise enabled | ise true | exits 0 | list implement |
