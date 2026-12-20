@givn.delta @archive-proof
Feature: Archive Proof

  @givn.added
  Scenario Outline: Archive with clean-trunk refuses to run on the default branch
    Given  a committed <backend> project with clean-trunk enabled on the default branch
    And    a completed clean-trunk change "proof-demo" ready to archive on branch "givn/proof-demo"
    When   the user runs `givn archive --change proof-demo`
    Then   the command exits non-zero
    And    stderr names the clean-trunk addon
    And    stderr names the change branch "givn/proof-demo"
    And    stderr guides the user to fast-forward merge the change branch into the default branch after archiving
    And    the change directory remains under givn/changes/
    And    no archive candidate exists for "proof-demo"
    Examples:
      | backend |
      | Git     |
      | Fossil  |

  @givn.added
  Scenario: Archive with clean-trunk refuses on a detached HEAD
    Given  a committed Git project with clean-trunk enabled on a detached HEAD
    And    a completed clean-trunk change "proof-demo" ready to archive on branch "givn/proof-demo"
    When   the user runs `givn archive --change proof-demo`
    Then   the command exits non-zero
    And    stderr names the clean-trunk addon
    And    stderr names the change branch "givn/proof-demo"
    And    the change directory remains under givn/changes/

  @givn.added
  Scenario: Archive with clean-trunk refuses to run on another branch
    Given  a committed Git project with clean-trunk enabled on branch "other-work"
    And    a completed clean-trunk change "proof-demo" ready to archive on branch "givn/proof-demo"
    When   the user runs `givn archive --change proof-demo`
    Then   the command exits non-zero
    And    stderr names the clean-trunk addon
    And    stderr names the current branch "other-work"
    And    stderr names the change branch "givn/proof-demo"
    And    the change directory remains under givn/changes/

  @givn.added
  Scenario Outline: Archive with clean-trunk accepts the change branch
    Given  a committed <backend> project with clean-trunk enabled on branch "givn/proof-demo"
    And    a completed clean-trunk change "proof-demo" ready to archive
    And    the full suite passes against the merged permanent specs
    When   the user runs `givn archive --change proof-demo`
    Then   the command exits 0
    And    the archive at givn/archive/proof-demo/ carries a proven verification receipt
    Examples:
      | backend |
      | Git     |
      | Fossil  |

  @givn.added
  Scenario Outline: Disabled clean-trunk leaves archive behavior unchanged
    Given  a committed <backend> project with clean-trunk disabled on the default branch
    And    a completed clean-trunk change "proof-demo" ready to archive
    And    the full suite passes against the merged permanent specs
    When   the user runs `givn archive --change proof-demo`
    Then   the command exits 0
    And    the archive at givn/archive/proof-demo/ carries a proven verification receipt
    Examples:
      | backend |
      | Git     |
      | Fossil  |
