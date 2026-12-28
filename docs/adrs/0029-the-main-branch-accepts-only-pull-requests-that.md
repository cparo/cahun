# ADR-0029 — The main branch accepts only pull requests that pass every check

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** —
- **Architecture:** [Repository settings](../architecture/tooling.md#repository-settings)

## Context

Nothing on GitHub stopped a direct push to `main` or a merge with failing checks. Agents work through the
developer's own account, so GitHub cannot tell them apart.

## Decision

- A ruleset on `main` requires a pull request and every CI job and description check to pass. It requires
  no approving review, and nobody can bypass it.
- Dependabot alerts are on, and its security updates are off.
- Private vulnerability reporting is on.
- Branches are deleted once merged.

## Alternatives considered

- **Requiring an approving review** — GitHub does not let an author approve their own pull request, and
  every pull request here comes from the one account.
- **Letting the administrator bypass the rule** — agents use that account, so they could bypass it too.
- **Dependabot security updates** — they open pull requests that change `Cargo.lock`, and each such
  change is a decision for a person ([ADR-0004](0004-github-actions-are-pinned-to-commit-shas-and.md)).

## Consequences

- In an emergency, the developer has to switch the ruleset off.
- Only the project's instructions keep an agent from merging. The ruleset cannot.
- Requiring a review is worth reconsidering if a second person joins.
