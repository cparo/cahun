# Developer Tooling

## Repository tasks (xtask)

Repository maintenance tasks (documentation checks, ADR creation, the commit gate, hook
installation, onboarding, [pull request checks](#pull-request-checks), building a
[release](releases.md#release-artifacts) folder with `dist`, printing the workspace version with
`version`) live in `crates/xtask` and run as `cargo xtask <command>`.

`crates/xtask` must depend only on the standard library and `anyhow`
([ADR-0002](../adrs/0002-repository-tasks-are-built-in-house-on-std-and.md)).

Line budgets for each kind of document are set in `crates/xtask/src/budget.rs`.

`cargo xtask check` also enforces `docs/architecture/crates.md` "Dependency rules" on every
crate's direct dependencies, dev- and build-dependencies included. Each crate's kind is set in
`crates/xtask/src/project.rs`; a workspace crate missing from it fails the check. It also checks
where `unsafe` code may be, and that only one file of the binary crate names the platform crates.

`crates/xtask/src/project.rs` holds every project-specific fact the tasks need; the other files
of `crates/xtask` stay free of them.

## Onboarding markers

A placeholder that a project made from the template must fill in is marked
`<!-- onboarding:<slug> — what to write -->` in Markdown, and `TODO(onboarding:<slug>): …` in
code and configuration comments. `<slug>` is the file name, without `.md`, of the issue body in
`.github/onboarding/` that owns it.

- `cargo xtask onboarding-status [--issue <slug>]` lists the markers left, by issue.
- While `.github/onboarding/` holds issues, `cargo xtask check` accepts markers whose slug names
  one of them. Once it holds none, any marker fails the check.

## Onboarding issues

`cargo xtask onboard` files the issues in `.github/onboarding/` through the `gh` command:
`README.md` there becomes a tracking issue, and each `NN-slug.md`, in file order, one of its
sub-issues, blocked by the issues its front matter's `blocked_by` names. It first creates the
labels the issues carry, and skips an issue whose title already exists, so it may be run again.
`--dry-run` prints what it would file and calls nothing.

## Commit gate

Every commit must pass `cargo xtask precommit`, run by the git `pre-commit` hook that
`cargo xtask install-hooks` installs. A Claude Code hook in `.claude/hooks/` blocks agent commits
until the git hook is installed, and blocks attempts to bypass it.

The Claude Code hook is a Python 3 script using only the standard library. It inspects only the
commands a Bash call would run (quoted text and heredoc bodies are not commands), and its
`--self-test` cases run in CI ([ADR-0003](../adrs/0003-the-commit-guard-parses-shell-commands-with-python.md)).

## Continuous integration

CI runs the same gate and the tests, builds and tests on both the MSRV and the pinned toolchain,
on every system in its matrix, and runs `cargo deny check`.

`.gitattributes` checks text out with LF line endings on every system; a new kind of binary file
needs a line there.

Every action a workflow uses is pinned to a full commit SHA, with its release tag in a comment.
Dependabot proposes updates to those pins, and to nothing else
([ADR-0004](../adrs/0004-github-actions-are-pinned-to-commit-shas-and.md)).

## Repository settings

These are set on GitHub, not in files:

- The ruleset "Protect main" lets changes reach `main` only through a pull request whose CI jobs and
  description check all pass. It blocks force pushes and deletion, requires no approving review, and lets
  nobody bypass it.
- The ruleset names each required job. A change that adds, removes or renames one, raising the MSRV
  included, must change the ruleset with it, or pull requests wait for a job that never runs.
- Dependabot alerts and private vulnerability reporting are on. Dependabot security updates are off.
- A branch is deleted when its pull request is merged.

([ADR-0029](../adrs/0029-the-main-branch-accepts-only-pull-requests-that.md))

## Target platforms and Rust versions

- The code must build and pass its tests on every system in CI's matrix: macOS on Apple silicon, Linux
  on x86-64 and Windows on x86-64. The first release ships for macOS on Apple silicon only.
- `cargo deny` audits the dependencies of exactly those three targets, listed in `deny.toml`.
- The MSRV is `rust-version` in the root `Cargo.toml`. It may be raised only when a dependency or
  feature the project wants needs it, with an ADR recording why.
- The development toolchain is pinned to an exact stable release in `rust-toolchain.toml`, and may
  be raised without raising the MSRV.

([ADR-0014](../adrs/0014-cahun-targets-macos-on-apple-silicon-first-and.md))

## Pull request checks

A pull request's description must name, under a `## xtask changes` heading, every file under
`crates/xtask/` that it adds, modifies, deletes or renames (old and new paths). Under a
`## Test changes` heading it must name every existing test file it changes:

- a file in a `tests/` directory that it modifies, deletes or renames (by its old path);
- a `.rs` file where it deletes or changes a line at or below the first line starting
  `#[cfg(test)]` in the base version, or deletes the whole file. Inserted lines do not count.

A section is needed only when it has something to name. HTML comments in the description count
for nothing. `cargo xtask pr-check` applies the rule: `--event <file>` in CI, or
`--base <rev> --body-file <file>` locally, against `HEAD`'s commits. The
`.github/workflows/pr-description.yml` job runs it on every pull request event, including edits
to the description; it reads the description only from the event file, never through a workflow
expression, and runs on `pull_request` with a read-only token
([ADR-0008](../adrs/0008-pull-request-descriptions-must-name-xtask-and.md)).

## Agent approval gates

A coding agent must have a person's approval before an action listed in CLAUDE.md "When to Stop and
Ask a Human". A developer's request or approved plan that names the specific action is that
approval, and covers nothing it does not name
([ADR-0013](../adrs/0013-a-request-that-names-a-gated-action-is-its.md)).

The list includes changing how a released version renders an edit, relaxing a
[domain constraint](constraints.md#rules-every-change-must-respect) and adding a real photo to the
repository ([ADR-0020](../adrs/0020-agents-also-ask-before-changing-rendered-output.md)).

## Agent pull requests

A coding agent that finishes a plan or prompt changing the repository commits the change to a branch
and opens a pull request, unless told otherwise. It does not merge, approve or enable auto-merge, and
does not follow the pull request's CI results or merge state unless asked. A person reviews and
merges every pull request
([ADR-0012](../adrs/0012-coding-agents-open-a-pull-request-when-done-and-a.md)).
