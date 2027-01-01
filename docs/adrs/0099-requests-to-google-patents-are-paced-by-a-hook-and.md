# ADR-0099 — Requests to Google Patents are paced by a hook and stop when it refuses

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** —
- **Architecture:** [Google Patents requests](../architecture/patents.md#google-patents-requests)

## Context

Between 2026-12-28 and 2026-12-31, agents made 1,231 WebFetch calls to Google Patents, often in parallel
with less than a second between them, and 299 were refused. The refusals were HTTP 503 or a redirect to
Google's robot check, never HTTP 429. Nothing told agents to slow down or stop: one made 89 more calls after
its first refusal, and agents started during a block spent their whole run on refused calls. Two research
issues (#78, #83) stalled because statuses could not be read. Two agents that were told of an earlier block averaged
4.4 fetches a minute and made 260 without a refusal.

Agents also called the site's search address, which its `robots.txt` disallows. The file allows patent pages
and names no delay.

[ADR-0010](0010-the-agent-reads-patent-status-from-google-patents.md) stands, except that it sent every
failed lookup to a human, refused ones included.

## Decision

A Claude Code hook on WebFetch spaces requests to Google Patents 15 seconds apart across all agents and
worktrees of a clone. The first refusal stops them all, for as long as `Retry-After` says or, without that
header, for 15 minutes, doubled after each refused trial up to 24 hours. A single trial fetch ends the stop.
Addresses that `robots.txt` disallows are blocked. Refused lookups are deferred and tried again later, and
agents read a patent's status, dates and independent claims in one fetch.

## Alternatives considered

- **Instructions in the skill and agents only**: agents running at once cannot see each other's requests,
  and an agent told to fetch one page at a time still sent two together.
- **A first wait of 2 hours**: closer to the one block whose length is known, between 1 and 5 hours, but it
  wastes time when a block is short. Doubling from 15 minutes costs a few refused trials instead.
- **Google's public patent data on BigQuery**: made for bulk use, and free within limits, but it needs a
  Google Cloud project, and we found no legal status in its free tables, which is what the research lacks.
- **A licensed patent API**: rejected in ADR-0010, for reasons that still hold.

## Consequences

- Reading 90 patents takes at least 23 minutes, however many agents share the work.
- 15 seconds is a guess from two agents' runs. Google does not publish its limit.
- The hook sees only WebFetch. The skill forbids other routes, but nothing blocks them.
- Each clone keeps its own state, and the hook reads how WebFetch words a redirect and a `Retry-After` line,
  which a Claude Code update could change. HTTP 429 and 503 are read from a status code.
- The hook needs a macOS or Linux system, for its file lock.
- Other sites that refuse requests, such as Crossref, are not paced.
