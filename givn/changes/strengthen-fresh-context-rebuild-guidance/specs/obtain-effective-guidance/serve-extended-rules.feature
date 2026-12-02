@givn.delta @serve-extended-rules

Feature: The served instruction carries the built-in guidance and the project's extension

  @givn.added
  Scenario: The configured guidance names the fresh-context handover and the same-context fallback
    Given  an ise-enabled project whose Ise configuration sets guidance fresh_subagent true
    When  the user requests the `ise` instruction
    Then  the command exits 0
    And  the served instruction states that the fresh context receives the change id, the Specification paths, the test commands, and the instruction reference
    And  the served instruction states that the fresh context receives neither the deleted code, design notes about the previous implementation, nor the producing conversation
    And  the served instruction names `same context` with a reason when the harness cannot start a fresh context
