---
name: patent-research
description: Gather and record patent evidence for an algorithm before implementing it in-house, as docs/architecture/patents.md "Patent policy" requires. Use when planning in-house demosaicing, noise reduction, advanced sharpening, compressed raw decoding, highlight recovery, film grain, automatic retouching, anything using AI models, or any other technique that docs/architecture/patents.md "Areas that need research" does not exempt.
---

# Patent research

> **Demonstration only.** This skill shows how an agent can gather patent evidence. It is not
> legal advice and does not replace the judgment of legal counsel. It reads legal status from
> Google Patents, which is Google's own estimate and not a legal conclusion. A production project
> would benefit from a licensed patent-search or legal-status API in its place.

Evidence comes in two stages: candidates are cheap to list and most turn out lapsed, so claims are
read only for patents still in force. The agent reads each candidate's status from Google Patents;
a human checks only those it could not. The implementation waits until step 5 is done.

1. **Describe the design.** Write the planned technique element by element: each step,
   constant and option, as it will be built. Pick the note path
   `docs/research/<topic>-patents.md`.
2. **List candidates and read their status.** Dispatch the `patent-candidates` agent with the
   design, the note path, and the statuses earlier notes already hold:
   `rg '^\|.*patents\.google\.com.*\*\*(In force|Lapsed|Expired|Abandoned|Invalidated)' docs/research`.
   Done when the note's **Candidates** table is complete, and each row has a **Status** or, in
   **Checked**, "deferred" or the reason the lookup failed.
   - **Deferred rows** are ones Google Patents refused. Dispatch the agent again for only those rows
     once the time the hook gave has passed. If you cannot wait, report the time and leave the
     research unfinished; give the rows to a human only if they ask for them.
3. **Human fallback.** Only if some **Status** is blank and not deferred: show those candidates
   (number, assignee, element it touches, link, why the lookup failed) and ask the human to check each one's status
   in Google Patents or USPTO Patent Center. Record the answers in **Status**, with who checked and
   the date in **Checked**. Done when every row has a status. With none blank, skip this step.
4. **Read claims.** If any candidate is **In force**, dispatch the `patent-claims` agent with the
   note path. Done when each in-force candidate has a verdict. With none in force, skip to step 5.
5. **Decide and record.**
   - Every in-force candidate **Does not read**, or none is in force: record the evidence with
     `new-adr`, stating who settled each status (the agent from Google Patents, or the human who
     checked), and list the algorithm in `docs/architecture/patents.md` "Patent policy".
   - Any **Reads** or **Unclear**: raise it with `flag-risk` (tag `patent`). Options include
     designing around the claim, waiting for expiry, a platform SDK, or accepting a prior-art
     position. Then record the answer with `new-adr`.

A hook paces every WebFetch to Google Patents and stops them all after a refusal
(`docs/architecture/patents.md` "Google Patents requests"). Never fetch the site another way, such as
`curl` or a browser.
