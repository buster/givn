Feature: Development Report

  Scenario: The report ranks the longest single step first
    Given  a change "demo" whose record holds steps of different durations
    When  the developer generates the development report for "demo"
    Then  the report ranks the longest step first

  Scenario: The report totals the time spent waiting for questions
    Given  a change "demo" whose record holds two question waits
    When  the developer generates the development report for "demo"
    Then  the report names the total wait duration and the number of waits

  Scenario: The report totals token usage per turn and per subagent
    Given  a change "demo" whose record holds reported token usage
    When  the developer generates the development report for "demo"
    Then  the report names the total tokens for the change
    And  the report names the tokens of every subagent
    And  the report names the token total for every model that produced the usage

  Scenario: The report of an ideation topic names the work done before the change exists
    Given  an ideation topic "timeline-ideas" whose record holds the topic's own steps
    When  the developer generates the development report for the topic "timeline-ideas"
    Then  the report names the topic's steps under the topic scope
    And  the report names no change that does not exist yet

  Scenario: The report orders the timeline by recorded time, not by store position
    Given  a change "demo" whose record holds an entry appended after an entry with a later end time
    When  the developer generates the development report for "demo"
    Then  the report orders the entries by their recorded end time

  Scenario: The report names the agent's fan-out into small subagents
    Given  a change "demo" whose record holds many short subagents
    When  the developer generates the development report for "demo"
    Then  the report names the number of subagents and their combined duration

  Scenario: The report needs no network access to render
    Given  a change "demo" with a recorded history
    When  the developer generates the development report for "demo"
    Then  the report references no remote resource

  Scenario: The report shows the empty state for a scope with no recorded activity
    Given  a change "demo" with no recorded activity
    When  the developer generates the development report for "demo"
    Then  the report shows the empty state for "demo"
    And  the report draws no workflow phase for it

  Scenario: The report derives the current workflow state
    Given  a change "demo" whose record holds the workflow phases up to "tasks"
    And  the change's artifacts make its derived state "tasks-done" with the next required artifact "review"
    When  the developer generates the development report for "demo"
    Then  the report names the current stage "tasks-done"
    And  the report marks the phases before "review" done
    And  the report marks "review" active
    And  the report marks "archive" queued
    And  the report names no phase the workflow does not have

  Scenario: The report lays parallel sessions side by side
    Given  a change "demo" whose record holds one phase with two sessions
    And  one session is a subagent's own recorded session named "Architect.Scout"
    And  one session holds a subagent span the record places in the spawning session
    When  the developer generates the development report for "demo"
    Then  the report draws one lane per session beside each other in that phase
    And  the lane named "Architect.Scout" carries that subagent's own entries
    And  the spawning session's lane keeps its own name and carries the subagent span
    And  an entry whose session the record does not name stays in the unattributed lane
    And  the report never assigns an entry to a subagent the record does not name
    And  the report states when no tool call was attributable to a subagent span

  Scenario: The report marks a skipped workflow phase
    Given  a change "demo" whose record holds the workflow phases up to "tasks"
    And  the change's artifacts make its derived state "tasks-done" with the next required artifact "review"
    And  the change skips the "arc42-docs" artifact
    When  the developer generates the development report for "demo"
    Then  the report marks "arc42" skipped
    And  the report does not mark "arc42" done

  Scenario: The report of an archived change marks every phase done
    Given  an archived change "demo" whose record holds the workflow phases up to "review"
    When  the developer generates the development report for "demo"
    Then  the report names no live change state
    And  the report marks every workflow phase done
    And  the report names no next required artifact

  Scenario: The report states a record with no stage transition
    Given  a change "demo" whose record holds no artifact transition
    When  the developer generates the development report for "demo"
    Then  the report groups the recorded work under no workflow phase
    And  the report states that the record carries no stage transition
    And  the report names no phase for that recorded work

  Scenario: The report groups repeated steps
    Given  a change "demo" whose record holds the same command six times in one phase
    When  the developer generates the development report for "demo"
    Then  the report names one repeated-step group with its count and combined duration
    And  the report still ranks every measured entry

  Scenario: A dense record is reported as aggregates instead of raw ticks
    Given  a change "demo" whose record holds hundreds of short agent activities
    When  the developer generates the development report for "demo"
    Then  the report collapses the short agent activities into aggregate ticks on the phase lane
    And  each aggregate tick names how many entries it covers and their total duration
    And  the report summary still counts every recorded entry

  Scenario: Measured agent activity is ranked alongside Givn's own steps
    Given  a change "demo" whose record holds an agent tool call longer than any step
    When  the developer generates the development report for "demo"
    Then  the report ranks the agent tool call first
    And  the ranking names the kind of every entry it lists

  Scenario: The lane log carries the captured metadata and content
    Given  a change "demo" whose record holds captured metadata and full-mode content
    When  the developer generates the development report for "demo"
    Then  the report model names the session, its title, the status, the stop reason, the cost, the context size and window, the tool call id, the output size, the error, the parent, the retry, and the permission mode
    And  the report embeds the content within the 8 MiB documented budget
    And  the report notes "content omitted; see the record" beyond the budget
    And  the development record still holds every content byte

  Scenario: The written report's text view presents the workflow
    Given  a change "demo" whose record holds the workflow phases up to "tasks"
    And  the change's artifacts make its derived state "tasks-done" with the next required artifact "review"
    When  the developer generates the development report for "demo"
    Then  the written report names the current state and every workflow phase
    And  the written report draws no band timeline

  Scenario: The report omits the recorder's own command entries
    Given  a change "demo" whose record holds one tool call, one other command, and the recorder's own command entries, flagged and unflagged
    When  the developer generates the development report for "demo"
    Then  the report names the tool call and counts it
    And  the report names the other command
    And  the report names no recorder command entry
    And  the report's entry total excludes the recorder command entries
    And  the record still holds the recorder command entries
    And  `givn history` still lists the recorder command entries

  Scenario: An ideation topic report uses the ideation workflow
    Given  an ideation topic "ideas" whose record holds the markers for personas and event storming
    When  the developer generates the development report for the topic "ideas"
    Then  the report names the ideation phases frame through handoff
    And  the report marks persona work done and event storming active
    And  the report names no change phase and no next required artifact

  Scenario: A change report shows its linked ideation group
    Given  a change "demo" whose proposal links the ideation topic "ideas"
    And  the topic's record holds the marker for personas
    When  the developer generates the development report for "demo"
    Then  the report names the linked ideation group "ideas" before the change workflow
    And  the group names the ideation phases and the group's own duration
    And  the change workflow still names its own phases

  Scenario: A linked ideation with no recorded activity is stated
    Given  a change "demo" whose proposal links the ideation topic "ideas"
    And  the topic has no recorded activity
    When  the developer generates the development report for "demo"
    Then  the report names the linked topic "ideas" and that no activity is recorded
    And  the report invents no ideation phase duration

  Scenario: A change whose proposal names no ideation topic shows no linked group
    Given  a change "solo" whose proposal records "Ideation topic: none"
    When  the developer generates the development report for "solo"
    Then  the report names no linked ideation group
    And  the report names the change workflow phases

  Scenario: An archived change resolves its linked ideation from the archive
    Given  an archived change "demo" whose archived proposal links the ideation topic "ideas"
    And  the topic's record holds the marker for personas
    When  the developer generates the development report for the archived change "demo"
    Then  the report names the linked ideation group "ideas" before the change workflow
    And  the change workflow marks every change phase done

  @e2e @development-report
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

  @e2e @development-report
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

  @e2e @development-report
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

  @e2e @development-report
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

  @e2e @development-report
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

  @e2e @development-report
  Scenario: Consumer zooms the timeline to a shorter time range
    Given  an open development report with a recorded history
    When  the consumer zooms the expanded phase's timeline in
    Then  the browser shows a narrower time range than before
    And  record visual reference "docs/design/screens/development-report/360x780--zoomed.png"
    And  record visual reference "docs/design/screens/development-report/1920x1080--zoomed.png"

  @e2e @development-report
  Scenario: Consumer opens the report of a scope with no recorded activity
    Given  a change "demo" with no recorded activity
    And  the development report for "demo" has been generated
    When  the consumer opens the development report in a browser
    Then  the browser shows the empty state for "demo"
    And  the browser draws no workflow phase for it
    And  the visible interactive controls follow the keyboard focus order with a visible focus ring
    And  record visual reference "docs/design/screens/development-report/360x780--empty.png"
    And  record visual reference "docs/design/screens/development-report/1920x1080--empty.png"
