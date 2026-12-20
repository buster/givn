@givn.delta @create-a-change
Feature: create-a-change

  @givn.added @e2e
  Scenario Outline: Consumer starts a change on the default branch and Givn creates the change branch
    Given  a clean <backend> project with clean-trunk enabled on the default branch "<default>"
    When   the consumer runs `givn new branch-demo`
    Then   the command exits 0
    And    the checkout is on branch "givn/branch-demo"
    And    the directory givn/changes/branch-demo/ exists
    And    the file givn/changes/branch-demo/proposal.md exists
    And    stdout names the branch "givn/branch-demo"
    Examples:
      | backend | default |
      | Git     | main    |
      | Git     | master  |
      | Fossil  | trunk   |

  @givn.added
  Scenario Outline: A new change is refused outside the default branch
    Given  a clean <backend> project with clean-trunk enabled on branch "other-work"
    When   the user runs `givn new blocked-change`
    Then   the command exits non-zero
    And    stderr names the clean-trunk addon
    And    stderr names the current branch "other-work"
    And    stderr names the default branch
    And    stderr guides the user to switch to the default branch
    And    no branch "givn/blocked-change" exists
    And    the directory givn/changes/blocked-change/ does not exist
    Examples:
      | backend |
      | Git     |
      | Fossil  |

  @givn.added
  Scenario: A new change is refused when the default branch carries an active change
    Given  a clean Git project with clean-trunk enabled on the default branch and an unarchived change "stale-change"
    When   the user runs `givn new blocked-change`
    Then   the command exits non-zero
    And    stderr names the clean-trunk addon
    And    stderr names the unarchived change "stale-change"
    And    stderr guides the user to archive "stale-change" on its branch and merge it into the default branch
    And    no branch "givn/blocked-change" exists
    And    the directory givn/changes/blocked-change/ does not exist

  @givn.added
  Scenario: A new change is refused when the default branch carries an unproven archive candidate
    Given  a clean Git project with clean-trunk enabled on the default branch and an unproven archive candidate "pending-change"
    When   the user runs `givn new blocked-change`
    Then   the command exits non-zero
    And    stderr names the clean-trunk addon
    And    stderr names the unarchived change "pending-change"
    And    stderr guides the user to resume `givn archive --change pending-change`
    And    no branch "givn/blocked-change" exists
    And    the directory givn/changes/blocked-change/ does not exist

  @givn.added
  Scenario: A new change is refused when the checkout has uncommitted changes
    Given  a clean Git project with clean-trunk enabled on the default branch
    And    the project has an uncommitted change to "notes.txt"
    When   the user runs `givn new blocked-change`
    Then   the command exits non-zero
    And    stderr names the clean-trunk addon
    And    stderr names "notes.txt"
    And    stderr guides the user to commit or stash the changes
    And    no branch "givn/blocked-change" exists
    And    the directory givn/changes/blocked-change/ does not exist

  @givn.added
  Scenario Outline: A new change is refused when its branch already exists
    Given  a clean <backend> project with clean-trunk enabled on the default branch
    And    a branch named "givn/taken-change" exists
    When   the user runs `givn new taken-change`
    Then   the command exits non-zero
    And    stderr names the clean-trunk addon
    And    stderr names the branch "givn/taken-change"
    And    the directory givn/changes/taken-change/ does not exist
    Examples:
      | backend |
      | Git     |
      | Fossil  |

  @givn.added
  Scenario: A new change is refused on a detached HEAD
    Given  a clean Git project with clean-trunk enabled on a detached HEAD
    When   the user runs `givn new blocked-change`
    Then   the command exits non-zero
    And    stderr names the clean-trunk addon
    And    stderr names the default branch
    And    stderr guides the user to switch to the default branch
    And    no branch "givn/blocked-change" exists
    And    the directory givn/changes/blocked-change/ does not exist

  @givn.added
  Scenario: A new change is refused without version control when clean-trunk is enabled
    Given  an initialized project without version control and with clean-trunk enabled
    When   the user runs `givn new blocked-change`
    Then   the command exits non-zero
    And    stderr names the clean-trunk addon
    And    stderr names Git and Fossil
    And    the directory givn/changes/blocked-change/ does not exist

  @givn.added
  Scenario: Archived changes on the default branch do not block a new change
    Given  a clean Git project with clean-trunk enabled on the default branch and a proven archive "done-change"
    When   the user runs `givn new next-change`
    Then   the command exits 0
    And    the checkout is on branch "givn/next-change"
    And    the directory givn/changes/next-change/ exists

  @givn.added
  Scenario Outline: Disabled clean-trunk leaves new-change behavior unchanged
    Given  a clean <backend> project with clean-trunk disabled on the default branch and an unarchived change "stale-change"
    When   the user runs `givn new allowed-change`
    Then   the command exits 0
    And    the directory givn/changes/allowed-change/ exists
    And    the checkout remains on the default branch
    And    no branch "givn/allowed-change" exists
    Examples:
      | backend |
      | Git     |
      | Fossil  |
