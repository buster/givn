@givn.delta @instruction-integrity
Feature: instruction-integrity

  @givn.added
  Scenario: Specs guidance keeps scenarios domain-level and reuses step phrases
    Given the shipped "specs" guidance is requested
    When a maintainer reads the test-suite guidance
    Then the specs guidance bans response-field paths and JSON schema leaks
    And the specs guidance bans raw CLI flags stdout mechanics and private helper names
    And the specs guidance requires reusing or parameterizing an existing step before adding a phrase
    And the specs guidance places data-only variants in one Scenario Outline with Examples

  @givn.added
  Scenario: Design guidance requires a capable runner and a minimal classic unit-test surface
    Given the shipped "design" guidance is requested
    When a maintainer reads the test-suite guidance
    Then the design guidance requires a runner supporting Scenario Outlines with Examples Background data tables and shared step definitions
    And the design guidance requires strict failure for undefined ambiguous or pending steps
    And the design guidance requires one shared step module reachable from every capability
    And the design guidance limits classic unit tests to production paths Cucumber cannot reasonably reach

  @givn.added
  Scenario: Design-review guidance rejects an under-capable test suite
    Given the shipped "design-review" guidance is requested
    When a maintainer reads the test-suite guidance
    Then the design-review guidance rejects a runner lacking Scenario Outlines with Examples Background data tables and shared step definitions
    And the design-review guidance rejects a runner without strict failure for undefined ambiguous or pending steps
    And the design-review guidance rejects classic unit tests that duplicate Cucumber-observable behavior or lack a named production path
    And the design-review guidance rejects copied common step bindings and scenario-per-data-variant plans

  @givn.added
  Scenario: Tasks and step guidance require shared literal bindings and outline data variants
    Given the shipped "tasks" guidance is requested
    And the shipped "steps" guidance is requested
    And the shipped "steps-python" guidance is requested
    When a maintainer reads the test-suite guidance
    Then the tasks guidance requires a shared step module loaded for every capability
    And the tasks guidance requires one literal binding per phrase and one Scenario Outline for data-only variants
    And the tasks guidance restricts classic unit tests to design-approved production paths Cucumber cannot reach
    And the steps guidance requires one literal binding per phrase and a shared step module reachable from every capability
    And the steps guidance keeps step bodies as thin shared glue
    And the steps-python guidance requires literal decorator phrases and the shared step module for every capability

  @givn.added
  Scenario: Review guidance requires proven runner capabilities and justified classic unit tests
    Given the shipped "review" guidance is requested
    When a maintainer reads the test-suite guidance
    Then the review guidance requires each remaining classic unit test to protect a distinct Cucumber-unreachable production path
    And the review guidance treats a duplicate scenario or test-infrastructure-only test as a finding
    And the review sign-off requires proven Scenario Outlines with Examples Background data tables shared step bindings and strict failure
    And the review sign-off rejects near-duplicate scenarios and duplicate or dead step bindings
