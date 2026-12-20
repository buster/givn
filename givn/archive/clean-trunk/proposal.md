# Proposal: clean-trunk

## Release note

Add the default-enabled `clean-trunk` addon so new changes start on a `givn/<slug>` branch from a clean default branch and refused new or archive operations explain how to finish unarchived changes and merge back to the default branch.

## Use-Case Context

- Use-case ID: create-change, archive-change, initialize-project
- Ideation topic: none
- Seed path: none
- Confirmed Personas: developer--primary-user, agent--technical-role, givn-maintainer--owner — the change alters the developer and agent workflow and the project-facing addon configuration.

## Review Context

- Review kind: self-review
- Reason: the change is bounded to branch and addon enforcement with explicit operator decisions already given.

## Problem / Opportunity

A project can forget to archive a change and leave its active change directory on the default branch. Later changes then start beside the stale change, the default branch accumulates unarchived changes, and the history stops showing which change each revision belongs to. Nothing in Givn currently checks that a new change starts from the default branch or that the default branch carries no unarchived change.

## Proposed Solution

Introduce an addon named `clean-trunk` that keeps unarchived changes off the default branch. In Givn 1.2.0 the addon is enabled by default; an explicit `false` disables it, and when disabled every existing new-change and archive behavior stays unchanged.

When `clean-trunk` is enabled:

- A new change starts only from the default branch. The developer or agent runs `givn new <slug>` on the default branch with a clean checkout; Givn creates the branch `givn/<slug>` from the default branch, switches to it, and writes the change scaffold there.
- A new change is refused when the current branch is not the default branch, when the checkout has uncommitted changes, when a branch named `givn/<slug>` already exists, or when the default branch contains an unarchived change. An active change under `givn/changes/` and an archive candidate under `givn/archive/` without a proven archive both count as unarchived.
- Every refusal exits non-zero before creating a branch or change directory. Its message names the blocking condition, the offending change identities or branch names, and the concrete next action for a human or agent, such as switching to the default branch, finishing the archive, or merging the change into the default branch.
- Archiving runs on the change's own branch. `givn archive --change <slug>` refuses before mutation when the current branch is not `givn/<slug>`, and its guidance names the archive step and the final fast-forward merge into the default branch.
- The default branch is resolved for the active version-control system: Git resolves the repository default branch (`main` or `master` when no remote default is recorded), and Fossil uses `trunk`.
- The work sequence is: start on the default branch, create the change on `givn/<slug>`, develop on that branch, rebase the branch on the default branch, archive on the branch, then fast-forward merge `givn/<slug>` into the default branch. Givn does not perform the rebase or the merge; the agent or developer does.
- The addon is listed and configured like every other addon, appears as default enabled in initialization output and configuration documentation, and is disabled by `givn init --no-addons` or `givn addons disable clean-trunk`.

The Givn package version becomes 1.2.0.

## Capability Routing

`givn spec route --change clean-trunk` reported no signal; the decisions and rationale are recorded directly.

| Proposed capability | Decision | Rationale (if you deviated from route) |
|---|---|---|
| create-a-change | `EXTEND create-a-change` | `create-a-change` owns the new-change precondition and scaffold creation, where the default-branch check and branch creation belong. |
| archive-proof | `EXTEND archive-proof` | `archive-proof` owns archive gates and refusals before mutation, where the change-branch requirement belongs. |
| enable-optional-addons | `EXTEND enable-optional-addons` | The capability owns addon registry, default posture, configuration toggles, and list reporting for the new addon. |
| initialize-a-project | `EXTEND initialize-a-project` | The existing interactive-init scenario asserts the exact default-enabled addon set, which now includes `clean-trunk`. |

## Out of Scope

- Running `git rebase`, `fossil update`, `git merge --ff-only`, or any other rebase or merge command on behalf of the developer or agent.
- Changing how archive publishes candidate or finalization revisions.
- Guarding `givn commit` against committing change files while on the default branch.
- Automatically moving pre-existing unarchived changes onto `givn/<slug>` branches.
- Converting existing projects from earlier versions beyond the ordinary addon default resolution.
- Supporting version-control systems other than Git and Fossil.

## Open Questions

### D1 — SCM support

- Question: Which version-control systems must `clean-trunk` support?
- Options:
  1. **Git and Fossil** — both supported backends enforce the default branch, change branch, and branch creation; gain: the addon works wherever Givn's archive works; cost: default-branch resolution and branch commands differ per backend; in practice: Git uses `main`/`master` and Fossil uses `trunk`.
  2. **Git only** — Fossil projects ignore the addon; gain: one implementation; cost: Fossil projects keep accumulating unarchived changes; in practice: a Fossil checkout on `trunk` can still accumulate `givn/changes/`.
- Question status: answered — user direction: support Fossil as well as Git.

### D2 — Branch name

- Question: What branch name does a new change use?
- Options:
  1. **`givn/<slug>`** — the change identifier after a `givn/` prefix; gain: change branches are recognizable and cannot collide with the default branch; cost: branch names include a prefix; in practice: `givn new add-user-auth` creates `givn/add-user-auth`.
  2. **`<slug>` alone** — the bare change identifier; gain: shorter names; cost: collides with ordinary branches and cannot be recognized as Givn-owned; in practice: a user branch named `add-user-auth` blocks the change.
- Question status: answered — user direction: branch creation can be `givn/<slug>`.

### D3 — New-change refusal and guidance

- Question: What happens when a new change cannot start cleanly?
- Options:
  1. **Refuse with guidance** — `givn new` exits non-zero, creates no branch or change directory, and names the blocking condition and next action for humans and agents; gain: accidental accumulation stops immediately; cost: the caller must resolve the blocking condition first; in practice: a stale active change produces a refusal naming its id and the archive command.
  2. **Warn and continue** — `givn new` creates the change anyway; gain: no interruption; cost: the default branch still accumulates unarchived changes; in practice: the problem the addon exists to prevent remains.
- Question status: answered — user direction: `givn new` shall error and provide guidance to humans and the agent why a new change is blocked.

### D4 — Merge ownership

- Question: Who rebases and merges the change branch into the default branch?
- Options:
  1. **The developer or agent** — they rebase `givn/<slug>` on the default branch, run `givn archive` on the branch, and fast-forward merge into the default branch; gain: Givn keeps no rebase or merge policy and archive stays a branch-local operation; cost: the caller runs the VCS commands; in practice: `givn archive --change add-user-auth` runs on `givn/add-user-auth`, then the agent fast-forwards `main`.
  2. **Givn archive performs the merge** — archive updates the default branch itself; gain: one command completes the whole flow; cost: archive must resolve rebase conflicts and choose a merge policy; in practice: a conflicting default branch leaves archive half-complete.
- Question status: answered — user direction: merging is done by the agent: rebase on main, archive the change, merge with fast-forward into main.

### D5 — Adding a check to archive

- Question: Must `givn archive` also refuse to run outside the change branch?
- Options:
  1. **Refuse outside `givn/<slug>`** — archive checks the current branch before any mutation; gain: the default branch never carries an unarchived change through the archive step; cost: a pre-existing change on the default branch needs a branch before archiving; in practice: archiving on `main` names `givn/<slug>` and the fast-forward merge step.
  2. **No archive branch check** — archive stays unchanged; gain: no new refusal; cost: an agent that merges early can archive an unarchived change while on the default branch; in practice: `main` contains `givn/changes/<id>/` until archive completes.
- Question status: answered — implied by the user's stated sequence (rebase on main, archive change, merge with fast-forward into main) and the addon's invariant that a change in development sits on a branch.

### D6 — Addon default and disabled behavior

- Question: What is the addon's default and what happens when it is disabled?
- Options:
  1. **Default enabled; disabled changes nothing** — a fresh 1.2.0 project has `clean-trunk` on, an explicit `false` restores the pre-addon behavior exactly; gain: new projects get the invariant without setup; cost: older projects see the addon become effective by default resolution; in practice: `givn addons disable clean-trunk` makes `givn new` work as before.
  2. **Opt-in** — projects enable it explicitly; gain: no behavior change for existing projects; cost: accidental accumulation continues by default; in practice: a project that never enables it keeps accumulating changes.
- Question status: answered — user direction: addon behavior as is, disabled shows no change, enabled by default for 1.2.0.
