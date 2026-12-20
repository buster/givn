@givn.delta @initialize-a-project
Feature: initialize-a-project

  @givn.modified @initialize-a-project @e2e
  Scenario: Consumer selects agent targets during interactive init
    Given  a project root without a givn/ directory
    When   the consumer selects opencode and claude in the real terminal init prompt
    Then   the terminal displays a labeled agent-target selection and confirms the selected integrations
    And    the command exits 0
    And    givn skills targets in givn/config.yaml equal "opencode, claude"
    And    the file ".opencode/skills/givn-propose/SKILL.md" exists
    And    the file ".claude/skills/givn-propose/SKILL.md" exists
    And    the directory ".agents/skills/givn-propose" does not exist
    And    the active addon settings enable exactly "arc42, communication_policy, readme, coverage, domain_modeling, outline, clean-trunk"
    And    the active addon settings do not name "ise"
    And    the file "givn/ise.yaml" does not exist
    And    the terminal transcript is captured for this scenario

  @givn.modified @initialize-a-project
  Scenario: A default init reports the compact addon summary
    Given  a project root without a givn/ directory
    When   the user runs `givn init --agents opencode`
    Then   the command exits 0
    And    stdout contains "addons:  7 default enabled, 1 opt-in disabled (run 'givn addons list' for details)"
