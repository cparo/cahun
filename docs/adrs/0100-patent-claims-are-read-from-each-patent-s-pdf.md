# ADR-0100 — Patent claims are read from each patent's PDF

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** —
- **Architecture:** [Patent claims](../architecture/patents.md#patent-claims)

## Context

[ADR-0099](0099-requests-to-google-patents-are-paced-by-a-hook-and.md) had agents read a patent's status, dates and
independent claims in one fetch of its Google Patents page. The first research done that way, for #83 and #78, got the statuses
but not the claims: WebFetch hands a long page to a small model that summarizes it, and would not quote more than a
sentence. A paraphrase can drop the one limitation that decides a verdict. In #83, 24 of 55 "Does not read" verdicts ended up
resting on paraphrases.

Patent PDFs hold the exact text, but as scanned pages. The USPTO also ends every download after about 60 seconds, which cuts
off the largest files. Google Patents links to a complete copy of each.

## Decision

Agents read a US patent's independent claims from its PDF, not from a fetched page. A script in the `patent-research` skill
downloads the PDFs one at a time and recognizes the text with the macOS Vision framework. The page fetch still gives status,
dates and a paraphrase, which is used only to sort candidates. This replaces the part of ADR-0099 on reading the claims in
one fetch. The rest of it stands.

## Alternatives considered

- **Asking WebFetch again for exact words**: tried repeatedly. It paraphrased again, and each try costs a paced request.
- **Agents opening every PDF themselves**: works for a few, but page images use far more of an agent's context than text, and
  WebFetch takes no file over 10 MB.
- **A text recognition program such as Tesseract**: works on other systems too, but is one more thing to install. The
  framework comes with macOS, which the developer uses.

## Consequences

- Reading claims takes one more step, of roughly 20 to 30 seconds for each patent.
- On other systems the script does not run, and the agent opens the PDFs itself.
- Recognized text has small errors, so a deciding passage that looks wrong must be checked against the page.
- The script opens downloaded PDFs with the system's own PDF reader. It accepts only the two patent sites.
- Patents in other languages still rest on paraphrases or machine translation, and their verdicts say so.
