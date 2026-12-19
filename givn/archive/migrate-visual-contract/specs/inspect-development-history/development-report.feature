@givn.delta @development-report
Feature: Development report

  @givn.modified @e2e
  Scenario: Consumer generates the development report for a change
    Given  a project root with givn/ initialised
    And  a change "demo" with a recorded history whose last recorded artifact transition is "tasks.md"
    When  the user runs `givn timeline --change demo --out report.html`
    Then  the command exits 0
    And  the command prints the path of the written report
    And  the report file exists and names the workflow phases
    And  the report file places the step recorded after that transition in the "implement" phase
    And  record visual reference "docs/design/screens/development-report/360x780--generated.png"
    And  record visual reference "docs/design/screens/development-report/1920x1080--generated.png"

  @givn.modified @e2e
  Scenario Outline: Consumer opens the generated development report in a browser
    Given  a <scope> "demo" with a recorded history
    And  the development report for "demo" has been generated
    When  the consumer opens the development report in a browser
    Then  the browser shows the report heading and the current workflow state
    And  the browser shows the workflow phases top to bottom
    And  the browser shows the longest recorded step with its duration
    And  the browser lays the page out in one column without page-level horizontal scrolling at the mobile viewport
    And  record visual reference "docs/design/screens/development-report/360x780--opened.png"
    And  record visual reference "docs/design/screens/development-report/1920x1080--opened.png"
    Examples:
      | scope |
      | change |
      | topic |

  @givn.modified @e2e
  Scenario: Consumer expands a workflow phase and sees its lanes
    Given  an open development report with a recorded history holding parallel sessions
    When  the consumer expands the "implement" phase
    Then  the browser shows that phase's vertical timeline with time flowing down
    And  the browser shows one lane per session beside each other
    And  the browser shows the Fit, 1 h, and 15 m zoom controls
    And  the visible interactive controls follow the keyboard focus order with a visible focus ring
    And  the phase expander toggles from the keyboard and Escape collapses the expanded phase
    And  record visual reference "docs/design/screens/development-report/360x780--expanded.png"
    And  record visual reference "docs/design/screens/development-report/1920x1080--expanded.png"

  @givn.modified @e2e
  Scenario: Consumer reads a change's linked ideation group
    Given  a change "demo" whose proposal links the ideation topic "ideas"
    And  the topic's record holds the markers for personas and event storming
    And  the development report for "demo" has been generated
    When  the consumer opens the development report in a browser
    Then  the browser shows the linked ideation group before the change workflow
    And  the group names the ideation phases
    And  the consumer expands the group's personas phase
    Then  the browser shows that phase's vertical lanes
    And  record visual reference "docs/design/screens/development-report/360x780--linked-group.png"
    And  record visual reference "docs/design/screens/development-report/1920x1080--linked-group.png"

  @givn.modified @e2e
  Scenario: Consumer selects a timeline element and reads its details
    Given  an open development report with a recorded history holding parallel sessions
    When  the consumer selects the "Architect.Scout" lane
    Then  the browser shows that lane's log
    And  the log names the lane's start, its duration, and its outcome
    And  the log names the entry's tool call id
    And  the log renders the entry's content in its bounded content region
    And  the lane selects from the keyboard
    And  record visual reference "docs/design/screens/development-report/360x780--selected.png"
    And  record visual reference "docs/design/screens/development-report/1920x1080--selected.png"

  @givn.modified @e2e
  Scenario: Consumer zooms the timeline to a shorter time range
    Given  an open development report with a recorded history
    When  the consumer zooms the expanded phase's timeline in
    Then  the browser shows a narrower time range than before
    And  record visual reference "docs/design/screens/development-report/360x780--zoomed.png"
    And  record visual reference "docs/design/screens/development-report/1920x1080--zoomed.png"

  @givn.modified @e2e
  Scenario: Consumer opens the report of a scope with no recorded activity
    Given  a change "demo" with no recorded activity
    And  the development report for "demo" has been generated
    When  the consumer opens the development report in a browser
    Then  the browser shows the empty state for "demo"
    And  the browser draws no workflow phase for it
    And  the visible interactive controls follow the keyboard focus order with a visible focus ring
    And  record visual reference "docs/design/screens/development-report/360x780--empty.png"
    And  record visual reference "docs/design/screens/development-report/1920x1080--empty.png"
