# Patent status of the project-file compressors (Deflate, Zstandard, ZIP entry)

Research note, 2026-12-31. This is not legal advice and does not replace the judgment of legal counsel. It
was made by a demonstration workflow and records what public sources show, so a reviewer can check it.
Legal statuses come from Google Patents, whose status is Google's own estimate and not a legal conclusion.

Stages 1 and 2 (GitHub issue #45). In-force candidates have been compared with the design. The candidate
search is still **unfinished**: see "Open uncertainties".

## Planned design

A desktop program saves one photo's raw sensor values (about 24 million 14-bit integers held as 16-bit, one
color per pixel) losslessly into a project file, a ZIP archive, and reads it back. It runs on a
general-purpose processor and uses C1 or C2, each through an existing crate. C1 and C2 are alternatives, so
evidence and verdicts stay separate. Byte splitting and prediction are covered in another note.

- **C1.** Deflate (RFC 1951) through `flate2`, backend `miniz_oxide` or `zlib-rs`, level about 6.
  - C1a. LZ77 matches in a 32 KB window, found with a hash table and chains of earlier positions, with lazy
    matching.
  - C1b. Dynamic (per block) canonical Huffman codes for literal/length and distance. The code lengths are
    themselves run-length and Huffman coded. Stored and fixed blocks.
  - C1c. Speedups in those crates: table-driven Huffman decoding, SIMD match comparison and copying, SIMD
    CRC-32 and Adler-32.
- **C2.** Zstandard (RFC 8878) through `zstd` (the C library) or `ruzstd`, level about 3 to 9, one thread, no
  dictionary, no long-distance matching.
  - C2a. LZ77 matches with a larger window; hash-table, chain or row-based match finders; "repeat offset"
    codes for the three most recent offsets.
  - C2b. Literals coded with canonical Huffman, optionally in 4 independent streams with a jump table so
    they decode in parallel.
  - C2c. Literal lengths, match lengths and offsets coded as separate symbol sequences with Finite State
    Entropy (table ANS): normalized counts, symbols spread over a state table, three interleaved states in
    one bitstream written forwards and read backwards.
  - C2d. Speedups: branchless or SIMD decoding, interleaved bitstreams, optional xxHash64 checksum.
- **C3.** The result is one entry in an ordinary ZIP archive (no encryption, no split archives), either a
  ZIP-compressed entry or stored bytes that Cahun compressed itself. Entry size and CRC-32 are checked on
  reading.

Not in the design: rANS or arithmetic coding, adaptive (per symbol) models, hardware encoders, network
transfer, encryption, dictionaries, databases, video or image transform codecs.

## Summary

| Technique | Verdict | Confidence |
|---|---|---|
| C1 Deflate | **Reads** on in-force claims: 55 and 25 in general; 48 with `miniz_oxide`; 50 with `zlib-rs` at levels 3 to 6 | Medium |
| C2 Zstandard | **Reads** on in-force claims: 11 with the `zstd` crate; 25 with `ruzstd`; 61 at levels 3 and 4 | Medium |
| C3 ZIP entry | **Reads** on 69 only, through one CRC-32 speedup on x86-64; the ZIP format itself met no claim read | Medium |

Numbers are rows of the Candidates table. A verdict compares words only. It does not say that a patent is valid
or infringed. For every "Reads" row this note names an older source for the same step (for row 69, an older patent
whose text was not compared). What that means is for a person to decide.

- **Not avoidable by choice of crate or level.** C1: rows 55 and 25. C2: row 11 with `zstd`, row 25 with `ruzstd`.
- **Avoidable.** Row 61: zstd levels 5 to 9 (or 1 and 2). Row 50: `miniz_oxide`, or zlib-rs at another level.
  Row 48: not `miniz_oxide`. Row 69: a CRC-32 without folding.
- **Unclear for C1:** 23, 36, 47, 63; 48 with `zlib-rs`; 71 and 72 only if the zlib wrapper is used.
- **Unclear for C2:** 10, 20, 23, 24, 28, 36, 47, 48, 50, 55, 63; 11 with `ruzstd`; 25 with `zstd`.
- **Unclear because the granted claims were not read:** 8, 21, 22.
- Every other in-force candidate does not read. The policy in `docs/architecture/patents.md` therefore needs a
  person's approval before C1, C2 or C3 is used.

## Prior art

These are the earliest public descriptions **found**, not proven to be the earliest.

- C1a, C2a, LZ77 window matching: Ziv and Lempel, "A universal algorithm for sequential data compression",
  IEEE Trans. Information Theory 23(3), 1977, [doi](https://doi.org/10.1109/TIT.1977.1055714) (not read).
- C1a, hash chains and lazy matching: [RFC 1951](https://www.rfc-editor.org/rfc/rfc1951.txt) section 4,
  Deutsch, May 1996. Also in zlib's [algorithm.txt](https://raw.githubusercontent.com/madler/zlib/master/doc/algorithm.txt)
  by Gailly and Adler (no date shown).
- C1a, hash table of offsets: Stac, [US 5,016,009](https://patents.google.com/patent/US5016009A/en), filed
  1989-01-13 per the [compression FAQ](http://www.faqs.org/faqs/compression-faq/part1/section-7.html).
- C1b, C2b, Huffman codes: Huffman, "A method for the construction of minimum redundancy codes", Proc. IRE
  40, 1952, [doi](https://doi.org/10.1109/JRPROC.1952.273898) (not read; DOI seen in a secondary list).
- C1b, C2b, canonical codes: Schwartz and Kallick, "Generating a canonical prefix encoding", CACM 7(3), 1964,
  [doi](https://doi.org/10.1145/363958.363991) (not read).
- C1b, coded code lengths, stored, fixed and dynamic blocks: RFC 1951, May 1996. PKWARE's Deflate is older;
  its first description was not read.
- C1c, table-driven decoding: Moffat and Turpin, "On the implementation of minimum redundancy prefix codes",
  IEEE Trans. Communications 45(10), 1997 ([author's abstract](https://people.eng.unimelb.edu.au/ammoffat/abstracts/mt97ieeecomm.html),
  search result only). zlib's two-level tables are in algorithm.txt (no date).
- C1c, SIMD CRC: Gopal et al., "Fast CRC computation for generic polynomials using PCLMULQDQ", Intel,
  December 2009 ([copy](https://kib.kiev.ua/x86docs/Intel/WhitePapers/323102-XXX.pdf), search result only).
- C1c, SIMD Adler-32: the earliest description found is a patent filed 2008-03-25,
  [US 8,112,691](https://patents.google.com/patent/US8112691B1/en) (candidate below).
- C1c, SIMD match comparison and copying: **none found**. See Open uncertainties.
- C2a, three recent offsets: LZX by Forbes and Poutanen, released 1995
  ([Wikipedia](https://en.wikipedia.org/wiki/LZX), which does not mention the offsets). The R0, R1, R2 queue is
  specified in Microsoft's [MS-PATCH](https://officeprotocoldoc.z19.web.core.windows.net/files/MS-PATCH/%5BMS-PATCH%5D-101103.pdf),
  2010 version (search result only). No dated source from 1995 was read.
- C2a, row-based match finder: [zstd v1.5.0 release notes](https://github.com/facebook/zstd/releases/tag/v1.5.0)
  (published 14 May; the page text read shows no year).
- C2b, interleaved Huffman streams: Xerox, [US 5,686,915](https://patents.google.com/patent/US5686915A/en),
  two streams, filed 1995 per a search result (page refused).
- C2b, 4 streams with a jump table: Collet, ["Huffman revisited part 2"](http://fastcompression.blogspot.com/2015/07/huffman-revisited-part-2-decoder.html),
  2015-07-29.
- C2c, ANS: Duda, [arXiv 0902.0271](https://arxiv.org/abs/0902.0271), February 2009.
- C2c, table ANS and symbol spread: Duda, [arXiv 1311.2540](https://arxiv.org/abs/1311.2540), v1 2013-11-11.
- C2c, FSE: Collet, [blog post](http://fastcompression.blogspot.com/2013/12/finite-state-entropy-new-breed-of.html)
  with [source code](https://github.com/Cyan4973/FiniteStateEntropy), 2013-12-16.
- C2c, C2d, several ANS states in one bitstream: Giesen, "Interleaved entropy coders",
  [arXiv 1402.3392](https://arxiv.org/abs/1402.3392), 2014-02-14.
- C2 as a whole: Collet and Turner, [Meta engineering post](https://engineering.fb.com/2016/08/31/core-infra/smaller-and-faster-data-compression-with-zstandard/),
  2016-08-31 (repcodes, parallel streams, FSE, branchless decoding);
  [RFC 8878](https://www.rfc-editor.org/rfc/rfc8878.txt), February 2021.
- C2d, xxHash 64-bit: Collet, [blog post](https://fastcompression.blogspot.com/2014/07/xxhash-wider-64-bits.html),
  2014-07-19 (search result only).
- C3, ZIP with CRC-32 per entry: PKWARE APPNOTE. The [Library of Congress](https://www.loc.gov/preservation/digital/formats/fdd/fdd000354.shtml)
  gives version 1.0 as 1990-03-15, and also quotes APPNOTE as saying 1989.

## Statements by format owners (not patent searches)

- [RFC 1951](https://www.rfc-editor.org/rfc/rfc1951.txt): "can be implemented readily in a manner not covered
  by patents". Section 4 says many LZ77 variations are patented and recommends the general algorithm it gives,
  "which is known not to be patented per se". [RFC 1950](https://www.rfc-editor.org/rfc/rfc1950.txt) (zlib,
  Adler-32) has the same first statement.
- [PKWARE APPNOTE 6.3.10](https://pkwaredownloads.blob.core.windows.net/pkware-general/Documentation/APPNOTE-6.3.10.TXT):
  sections 1.4.3, 4.5 and 7.0.1 claim patents for strong encryption and patching, which need a license.
  The design uses neither.
- RFC 8878: the fetch tool reported no patent statement in the text.
- IETF IPR disclosures for RFC 8878, 8478 and 1951: **not seen**. The datatracker refused every fetch (403).
- zstd: version 1.3.0 had a [PATENTS file](https://raw.githubusercontent.com/facebook/zstd/v1.3.0/PATENTS), a
  royalty-free grant of Facebook's necessary claims that ended if the licensee asserted patents in listed
  cases. [PR 801](https://github.com/facebook/zstd/pull/801), merged 2017-08-19, "removed PATENTS clause"
  for 1.3.1. The [1.3.1 BSD license](https://github.com/facebook/zstd/blob/v1.3.1/LICENSE) does not mention
  patents. No current grant or royalty-free declaration was found.

## Candidates

Patents that might touch an element and might still be in force, screened from titles, abstracts and search
excerpts. Hardware patents are listed where their claims might be broad enough to reach software. All links are
Google Patents. "-" means the value was not read in any source.

| # | Patent | Assignee | Priority / filing | Est. term end | Element | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| 1 | US 11,234,023 (rANS; claims 1, 19, 20 are a two-phase decoder) | Microsoft | 2019-06-28 | 2039-06-28 | C2c | [GP](https://patents.google.com/patent/US11234023B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 2 | US 2022/0109891 (continuation of 1, app 17/552,295) | Microsoft | 2019-06-28 / 2021-12-15 | - | C2c | [GP](https://patents.google.com/patent/US20220109891A1/en) | | page says Pending (appeal), 2026-12-31 |
| 3 | EP 3 991 303 B1 (family of 1) | Microsoft | 2019-06-28 / 2020-05-11 | - | C2c | [GP](https://patents.google.com/patent/EP3991303B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 4 | EP 4 607 803 (family of 1) | Microsoft | 2019-06-28 / 2020-05-11 | - | C2c | [GP](https://patents.google.com/patent/EP4607803A3/en) | | page says Pending, 2026-12-31 |
| 5 | CN 114073009 B (family of 1) | Microsoft | 2019-06-28 / 2020-05-11 | 2040-05-11 | C2c | [GP](https://patents.google.com/patent/CN114073009B/en) | In force | agent (Google Patents), 2026-12-31 |
| 6 | KR 102922298 B1 (family of 1) | Microsoft | 2019-06-28 / 2020-05-11 | 2040-05-11 | C2c | [GP](https://patents.google.com/patent/KR102922298B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 7 | US 9,847,791 (rANS tables; also published as US 2016/0248440) | Petagene | 2015-02-11 / 2016-02-11 | 2036-02-11 | C2c | [GP](https://patents.google.com/patent/US9847791B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 8 | GB 2538218 B (family of 7) | Individual (Greenfield, Rrustemi) | 2015-02-11 | 2035-02-11 | C2c | [GP](https://patents.google.com/patent/GB2538218B/en) | In force | agent (Google Patents), 2026-12-31 |
| 9 | US 12,355,470 (packet encoding, tANS in description) | Samsung Display | 2022-01-23 / 2022-04-04 | 2044-04-06 | C2c | [GP](https://patents.google.com/patent/US12355470/en) | In force | agent (Google Patents), 2026-12-31 |
| 10 | US 12,113,554 (parallel Huffman and ANS-style coder) | Samsung | 2022-07-12 / 2022-09-07 | 2043-04-06 | C2b, C2c | [GP](https://patents.google.com/patent/US12113554B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 11 | US 12,119,847 (noniterative entropy coding) | Synaptics | 2022-10-21 | 2043-03-06 | C2c, C2d | [GP](https://patents.google.com/patent/US12119847B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 12 | US 12,726,640 (cites 1) | Nokia | 2022-09-29 / 2023-09-05 | 2043-09-05 | C2c | [GP](https://patents.google.com/patent/US12726640B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 13 | JP 2023-184342 (family cites 1; US app 18/178,437) | Kioxia | 2022-06-17 | - | C2c | [GP](https://patents.google.com/patent/JP2023184342A/en) | | page says Pending, 2026-12-31 |
| 14 | CN 117155405 B (building tANS tables) | Haifei Technology | 2023-08-09 | 2043-08-09 | C2c | [GP](https://patents.google.com/patent/CN117155405B/en) | In force | agent (Google Patents), 2026-12-31 |
| 15 | CN 110602498 A/B (adaptive finite state entropy) | Tang Chipeng | 2019-09-20 | 2039-09-20 | C2c | [GP](https://patents.google.com/patent/CN110602498A/en) | In force | agent (Google Patents), 2026-12-31 |
| 16 | CN 116248130 B (ANS coding) | Inspur | 2023-03-08 | 2043-03-08 | C2c | [GP](https://patents.google.com/patent/CN116248130B/en) | In force | agent (Google Patents), 2026-12-31 |
| 17 | CN 116366071 A (ANS packing) | Shandong Yunhai | 2023-03-08 | - | C2c | [GP](https://patents.google.com/patent/CN116366071A/en) | | page says Pending, 2026-12-31 |
| 18 | CN 116961675 B (medical care data) | Changchun Medical College | 2023-09-20 | 2043-09-20 | C2c | [GP](https://patents.google.com/patent/CN116961675B/en) | In force | agent (Google Patents), 2026-12-31 |
| 19 | CN 114301468 B (FSE encoding) | Shandong Yunhai | 2021-12-23 | 2041-12-23 | C2c | [GP](https://patents.google.com/patent/CN114301468B/en) | In force | agent (Google Patents), 2026-12-31 |
| 20 | US 11,973,519 (FSE tables; published as US 2020/0326910) | Intel | 2020-06-23 | 2042-08-31 | C2c | [GP](https://patents.google.com/patent/US11973519B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 21 | US 12,299,940 (interleaved variable-rate streams; prior pub. US 2023/0057492; EP 4138394) | Intel | 2021-08-19 / 2022-06-30 | 2042-06-30 | C2c, C2d | [GP](https://patents.google.com/patent/US12299940B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 22 | US 8,907,823 (interleaved entropy coders) | Fraunhofer | 2010-04-13 / 2012-10-09 | 2031-12-25 | C2b, C2d | [GP](https://patents.google.com/patent/US8907823B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 23 | US 12,021,550 (several compression schemes; published as US 2021/0135685) | Intel | 2020-12-11 | 2042-07-27 | C1a, C2a | [GP](https://patents.google.com/patent/US12021550B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 24 | US 12,511,044 (also US 2025/0085852; decompression in several streams by symbol type) | Rivos, now Meta | 2023-09-10 / 2024-09-10 | 2044-09-10 | C1c, C2d | [GP](https://patents.google.com/patent/US12511044B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 25 | US 9,787,323 (Huffman decode table rebuild) | Microsoft | 2016-12-11 / 2017-03-30 | 2037-03-30 | C1c, C2b | [GP](https://patents.google.com/patent/US9787323B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 26 | US 9,252,805 (parallel Huffman decoder) | IBM | 2015-03-28 | 2035-03-28 | C1c | [GP](https://patents.google.com/patent/US9252805B1/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 27 | US 9,697,899 (parallel Deflate decoding with CAM) | Intel | 2015-12-21 | 2035-12-21 | C1c | [GP](https://patents.google.com/patent/US9697899B1/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 28 | US 9,882,583 (two Huffman stages; published as US 2016/0233881) | Tidal Systems | 2014-06-09 / 2016-04-15 | 2034-06-09 | C1b, C2b | [GP](https://patents.google.com/patent/US9882583B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 29 | US 8,125,357 (Deflate decompressor) | Sandia | 2010-03-23 | 2030-04-18 | C1c | [GP](https://patents.google.com/patent/US8125357B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 30 | US 9,094,039 (efficient Deflate decompression) | AMD | 2013-10-18 | 2033-10-18 | C1c | [GP](https://patents.google.com/patent/US9094039B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 31 | US 8,933,824 (Deflate hardware decompression) | IBM | 2013-08-28 | 2033-08-28 | C1c | [GP](https://patents.google.com/patent/US8933824B1/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 32 | US 9,374,106 (Deflate decompression context save) | IBM | 2013-08-28 | 2034-12-02 | C1c | [GP](https://patents.google.com/patent/US9374106B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 33 | US 11,663,119 (decompression headers and symbol starts) | IBM | 2020-05-29 | 2040-11-29 | C1c | [GP](https://patents.google.com/patent/US11663119B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 34 | US 11,500,638 (hardware compression engine) | Apple | 2016-06-24 / 2020-01-10 | 2037-05-31 | C1, C2 | [GP](https://patents.google.com/patent/US11500638B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 35 | US 10,169,073 (stateful compression accelerators) | Intel | 2015-12-20 | 2036-01-19 | C1, C2 | [GP](https://patents.google.com/patent/US10169073B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 36 | US 10,812,630 (merging in a compression accelerator) | Fungible, now Microsoft | 2018-11-19 | 2039-01-19 | C1a, C2a | [GP](https://patents.google.com/patent/US10812630B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 37 | US 7,538,695 (Deflate in a compression engine) | RMI, now Avago | 2007-06-29 | 2027-06-29 | C1a, C1b | [GP](https://patents.google.com/patent/US7538695B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 38 | US 7,538,696 (Huffman decoding in a compression engine) | RMI, now Avago | 2007-08-31 | 2027-08-31 | C1c | [GP](https://patents.google.com/patent/US7538696B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 39 | US 7,307,552 (hardware Deflate) | Cisco | 2005-11-16 | 2025-11-20 | C1 | [GP](https://patents.google.com/patent/US7307552B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 40 | US 10,630,312 (compress/decompress instruction) | IBM | 2019-01-31 | 2039-01-31 | C1 | [GP](https://patents.google.com/patent/US10630312B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 41 | US 10,831,497 (instruction with history buffer) | IBM | 2019-01-31 | 2039-02-09 | C1 | [GP](https://patents.google.com/patent/US10831497B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 42 | US 11,226,839 (same feature set, compatibility) | IBM | 2019-02-27 | 2040-05-10 | C1 | [GP](https://patents.google.com/patent/US11226839B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 43 | US 8,806,292 (hybrid accelerator and software) | IBM | 2011-12-15 | 2032-06-11 | C1b | [GP](https://patents.google.com/patent/US8806292B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 44 | US 9,171,007 (accelerator protocol) | IBM | 2013-03-15 | 2033-10-25 | C1 | [GP](https://patents.google.com/patent/US9171007B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 45 | US 10,944,423 (verifying a Deflate accelerator) | IBM | 2019-03-14 | 2039-03-14 | C1 | [GP](https://patents.google.com/patent/US10944423B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 46 | US 10,135,461 (decompression with hardware and software) | Intel | 2015-09-25 | 2035-09-25 | C1c | [GP](https://patents.google.com/patent/US10135461B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 47 | US 9,577,665 (Deflate match selection) | Tidal Systems | 2014-05-09 / 2016-02-12 | 2034-05-09 | C1a | [GP](https://patents.google.com/patent/US9577665B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 48 | US 9,264,068 (parent of 47) | Micron, Tidal Systems | 2014-05-09 | 2034-05-09 | C1a | [GP](https://patents.google.com/patent/US9264068B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 49 | US 9,590,655 (parallel hashing, lazy selection, Huffman) | Microsoft | 2015-03-27 / 2015-06-12 | 2035-06-16 | C1a | [GP](https://patents.google.com/patent/US9590655B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 50 | US 10,224,957 (hash matching with backward matching) | Intel | 2017-11-27 | 2037-11-27 | C1a, C2a | [GP](https://patents.google.com/patent/US10224957B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 51 | US 10,097,201 (hash chains on data runs) | Intel | 2017-11-30 | 2037-11-30 | C1a, C2a | [GP](https://patents.google.com/patent/US10097201B1/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 52 | US 9,768,802 (look-ahead hash chain) | Intel | 2015-09-24 / 2017-01-13 | 2035-09-24 | C1a, C2a | [GP](https://patents.google.com/patent/US9768802B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 53 | US 9,065,469 (trie match enumeration) | Microsoft | 2011-06-03 / 2013-07-19 | 2031-06-03 | C1a, C2a | [GP](https://patents.google.com/patent/US9065469B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 54 | US 8,493,249 (parent of 53) | Microsoft | 2011-06-03 | 2031-09-05 | C1a, C2a | [GP](https://patents.google.com/patent/US8493249B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 55 | US 8,090,027 (variable-length offsets; dependent claim 6 reuses an earlier offset) | Red Hat | 2007-08-29 | 2030-11-02 | C2a | [GP](https://patents.google.com/patent/US8090027B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 56 | US 8,704,686 (parallel match selection) | IBM | 2013-01-03 | 2033-01-03 | C1a | [GP](https://patents.google.com/patent/US8704686B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 57 | US 9,509,335 (Huffman tables from part of a block) | VIA Alliance, now Zhaoxin | 2015-05-11 / 2015-10-14 | 2035-10-14 | C1b | [GP](https://patents.google.com/patent/US9509335B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 58 | US 9,515,678 (encode LZ77 tokens directly; app pub. US 2016/0336960) | VIA Alliance, now Zhaoxin | 2015-05-11 / 2015-10-14 | 2035-10-14 | C1b | [GP](https://patents.google.com/patent/US9515678B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 59 | US 8,766,827 (parallel LZ77 and Huffman) | Intel | 2013-03-15 / 2013-03-29 | 2033-03-29 | C1a | [GP](https://patents.google.com/patent/US8766827B1/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 60 | US 9,813,079 (LZ77 match extension) | IBM | 2016-02-29 | 2036-04-29 | C1a | [GP](https://patents.google.com/patent/US9813079B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 61 | US 10,116,327 (several hash tables) | Intel | 2016-07-22 / 2017-06-30 | 2037-06-30 | C1a, C2a | [GP](https://patents.google.com/patent/US10116327B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 62 | US 2018/0026652 (application published for 61) | Intel | 2016-07-22 / 2017-06-30 | - | C1a, C2a | [GP](https://patents.google.com/patent/US20180026652A1/en) | | not fetched; see 61 |
| 63 | US 8,868,584 (compression pattern matching) | IBM | 2012-01-13 | 2032-12-30 | C1a, C2a | [GP](https://patents.google.com/patent/US8868584B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 64 | JP 2019-522940 (SIMD hash search; granted as JP 6921936) | Huawei | 2016-07-14 | 2036-07-14 | C1a, C2a | [GP](https://patents.google.com/patent/JP2019522940A/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 65 | DE 11 2017 003708 T5 (parallel LZ77 matching) | Intel | 2016-07-22 / 2017-06-20 | - | C1a, C2a | [GP](https://patents.google.com/patent/DE112017003708T5/en) | | page says Withdrawn, 2026-12-31 |
| 66 | US 9,489,199 (vector compare for LZ77 matching) | Intel | 2012-12-28 | 2034-11-20 | C1c | [GP](https://patents.google.com/patent/US9489199B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 67 | US 10,379,853 (later member of 66) | Intel | 2012-12-28 / 2016-11-08 | 2033-03-18 | C1c | [GP](https://patents.google.com/patent/US10379853B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 68 | US 8,689,078 (CRC by segments) | Intel | 2007-07-13 | 2029-09-03 | C1c, C3 | [GP](https://patents.google.com/patent/US8689078B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 69 | US 7,886,214 (CRC by repeated transforms) | Intel | 2007-12-18 | 2029-05-16 | C1c, C3 | [GP](https://patents.google.com/patent/US7886214B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 70 | US 8,229,109 (modular reduction by folding) | Intel | 2006-06-27 | - | C1c | [GP](https://patents.google.com/patent/US8229109B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 71 | US 8,112,691 (SIMD Fletcher/Adler) | Oracle (Sun) | 2008-03-25 | 2030-12-08 | C1c | [GP](https://patents.google.com/patent/US8112691B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 72 | US 8,453,035 (continuation of 71) | Oracle | 2008-03-25 / 2012-01-05 | 2028-03-25 | C1c | [GP](https://patents.google.com/patent/US8453035B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 73 | US 11,748,098 (Adler instructions; also US 2022/0357947) | Apple | 2021-05-05 | 2041-05-05 | C1c | [GP](https://patents.google.com/patent/US11748098B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 74 | US 8,610,605 (integers in blocks of several sizes) | SAP | 2011-06-17 / 2012-03-29 | 2032-03-29 | C1b | [GP](https://patents.google.com/patent/US8610605B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 75 | US 10,798,420 (lossless coding of single-channel images) | Apple | 2017-02-28 / 2017-08-22 | 2037-08-22 | C1, C2 | [GP](https://patents.google.com/patent/US10798420B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 76 | US 10,652,583 (image assets using LZFSE) | Apple | 2016-08-19 | 2036-08-19 | C2c | [GP](https://patents.google.com/patent/US10652583B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 77 | US app 15/083,296 "Improved compression system" (LZFSE; outcome unknown) | Apple | 2016-03-29 | - | C2a, C2c | [mention](https://patents.google.com/patent/US20180054630A1/en) | | no publication number found |
| 78 | US 7,844,579 (archive file management) | PKWARE | 2000-03-09 / 2006-02-21 | 2022-02-21 | C3 | [GP](https://patents.google.com/patent/US7844579B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 79 | US 8,230,482 (archive file management) | PKWARE | 2000-03-09 / 2006-02-21 | 2023-05-06 | C3 | [GP](https://patents.google.com/patent/US8230482B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 80 | US 8,959,582 (archive file management) | PKWARE | 2000-03-09 / 2012-07-02 | 2021-03-09 | C3 | [GP](https://patents.google.com/patent/US8959582B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 81 | US 9,420,070 (streaming ZIP) | Apple | 2013-01-17 | 2035-02-22 | C3 | [GP](https://patents.google.com/patent/US9420070B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 82 | US 10,250,670 (streaming ZIP) | Apple | 2013-01-17 / 2016-08-12 | 2033-07-18 | C3 | [GP](https://patents.google.com/patent/US10250670B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 83 | US 10,965,732 (streaming ZIP) | Apple | 2013-01-17 / 2019-02-27 | 2033-01-17 | C3 | [GP](https://patents.google.com/patent/US10965732B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 84 | US 2013/0346379 (streaming ZIP, app 13/531,105) | Individual (Loe, Moran, Mount) | 2012-06-22 | - | C3 | [GP](https://patents.google.com/patent/US20130346379A1/en) | Abandoned | agent (Google Patents), 2026-12-31 |
| 85 | US 8,909,813 (processing compressed traffic) | Ramot, IDC Herzliya | 2011-03-22 / 2012-03-20 | 2033-01-19 | C1c | [GP](https://patents.google.com/patent/US8909813B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 86 | US 9,628,111 (several match-search hash tables) | VIA Alliance, now Zhaoxin | 2015-05-11 / 2015-10-14 | 2035-10-14 | C1a | [GP](https://patents.google.com/patent/US9628111B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 87 | US 9,983,851 (checksum circuit) | Amazon | 2016-09-23 | 2036-12-17 | C1c | [GP](https://patents.google.com/patent/US9983851B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 88 | CN 106788447 B (LZ77 match length output) | Suzhou Metabrain | 2016-11-29 | 2036-11-29 | C1a, C1c | [GP](https://patents.google.com/patent/CN106788447B/en) | In force | agent (Google Patents), 2026-12-31 |
| 89 | CN 105978573 B (family of 57) | VIA Alliance, now Zhaoxin | 2015-05-11 / 2016-05-10 | 2036-05-10 | C1b | [GP](https://patents.google.com/patent/CN105978573B/en) | In force | agent (Google Patents), 2026-12-31 |

**Abandoned**: [US 2017/0164007](https://patents.google.com/patent/US20170164007A1/en) (Google, mixed Boolean and symbol ANS, priority
2015-12-07, C2c); agent (Google Patents), 2026-12-31.

Expired by term (filing date + 20 years is past; printed adjustments not checked), listed for completeness.
Data from the [compression FAQ](http://www.faqs.org/faqs/compression-faq/part1/section-7.html) unless linked:

- LZ77 search: US 4,701,745, Ferranti (later Stac), 1986-03-03; 4,906,991, Xerox, 1988-04-29; Stac 5,016,009,
  1989-01-13, 5,003,307, 1989-10-06, and 5,126,739, 1990-11-27; 5,049,881, Intersecting Concepts, 1990-06-18;
  5,051,745, Katz (PKWARE), 1990-08-21; 5,155,484, Salient Software, 1991-09-13; 5,455,577, Microsoft, 1993-03-12.
- Huffman: US 4,853,696, Univ. of Central Florida, 1987-04-13; 4,955,066, Microsoft, 1989-10-13.
- Pages not read, filing years from search results: [US 5,686,915](https://patents.google.com/patent/US5686915A/en), Xerox, 1995,
  interleaved Huffman; [US 5,970,177](https://patents.google.com/patent/US5970177), 1997, Deflate-style selective encoding.

## Claim analysis

Row numbers refer to the Candidates table. Quotes are claim text returned by the fetch tool from the Google
Patents page of the granted patent. The tool limits quote length, so long claims were read in pieces.

### Entropy coding (C2b, C2c, C2d)

- **1, 3, 5, 6 (Microsoft rANS): Do not read.** Every independent claim names a "range asymmetric number system
  ("RANS")" decoder with a "two-phase structure". US claims 1, 19 and 20 output only "if the state of the RANS
  decoder is greater than a threshold". An RFC 8878 (tANS/FSE) decoder looks each state up in a table and always
  gets a symbol. It has no RANS state, no two phases and no such test.
- **2 (pending):** claims 21, 30 and 40 each need a "RANS" coder and a header syntax element telling whether its
  state "is to be flushed/re-initialized". Not in the design as the claims now stand. They can still change.
- **8, GB 2538218: Unclear, granted claims not read.** Google Patents shows no claims for the B document. Claim 1
  of the published application (GB 2538218 A) is "A method for encoding a data stream using the rANS technique"
  with "a Markov model". The design has neither.
- **10, US 12,113,554: Unclear for C2b; does not read on C1 or C2c.** Decoding claims 7 and 19 need "a logarithm
  frequency table from the compressed bitstream", then a "cumulative frequency table [that] indicates a
  cumulative frequency count corresponding to each symbol", and decoding "based on the cumulative frequency
  table and the inverse symbol table". Zstandard's Huffman weights are such logarithms. Both crates keep only
  running start positions while building one lookup table, and decode from that table alone
  ([zstd](https://raw.githubusercontent.com/facebook/zstd/v1.5.7/lib/decompress/huf_decompress.c),
  [ruzstd](https://docs.rs/ruzstd/latest/src/ruzstd/huff0/huff0_decoder.rs.html)). Encoding claims 1 and 13 turn on the
  same table: whether canonical code values count as "a cumulative frequency table". The description means a
  separate table used with an ANS state, which points to "does not read". Deflate sends code lengths and has no
  logarithm table. Prior art: canonical codes (1964) and RFC 8878 (2021) predate the 2022-07-12 priority.
- **11, US 12,119,847: Reads on C2c, by claim 15.** Element by element, for the `zstd` crate:
  - "obtaining a fixed lower bound for states": the table size, 2^tableLog. "obtaining a current state": the FSE
    state. "receiving a bitstream from an encoder" with a state and "a series of bits removed": the FSE bitstream.
  - "decoding the state based on the current state to generate a new state and obtain a symbol": the table lookup.
  - "determining a total number of bits removed [...] based on the new state and the fixed lower bound":
    `tableLog - ZSTD_highbit32(nextState)` ([source](https://raw.githubusercontent.com/facebook/zstd/v1.5.7/lib/common/fse_decompress.c)).
  - "reading the total number of bits from the bitstream into the new state": `newState + lowBits`.
  - Limits: zstd computes the new state and the bit count once, while building the table. A reading that wants this
    for every decoded symbol would not be met. The description is about rANS, but claim 15 does not say so.
    [ruzstd 0.9.1](https://docs.rs/ruzstd/latest/src/ruzstd/fse/fse_decoder.rs.html) gets the same numbers from the symbol's count and
    the table size, so for it the claim is **Unclear** at "based on the new state".
  - Encoding claims 1 and 8 are **Unclear**: they need "a fixed state threshold" and "transmitting the bitstream
    to a decoder"; FSE uses a value per symbol, derived from the table size, and the design writes a file.
  - Prior art: [zstd 1.3.0](https://raw.githubusercontent.com/facebook/zstd/v1.3.0/lib/common/fse_decompress.c) (2017 or earlier) has the
    same two lines. It, FSE (2013), Duda (2013) and RFC 8878 (2021) predate the 2022-10-21 priority.
- **20, US 11,973,519: Unclear for C2c, by claim 16.** Claim 16 is instructions that "determine normalized
  probability of occurrence of a symbol" "by commanding one or more arithmetic logic units (ALUs) to determine an
  approximate normalized probability", "generate finite state entropy (FSE) tables" and "encode a stream of
  characters based on the FSE tables". zstd's encoder does this with integer arithmetic: `(count[s]*step) >> scale`.
  The deciding element is "approximate normalized probability": in plain words zstd's rounded value meets it, but
  the description means a loop of shifts, comparisons and additions without a multiplier. Claims 1 and 11 need
  "normalized probability approximation circuitry", which the design lacks. Decoding is not claimed. Prior art:
  [zstd 1.3.0](https://raw.githubusercontent.com/facebook/zstd/v1.3.0/lib/compress/fse_compress.c) has the same integer code and predates
  the 2020-06-23 priority.
- **21, US 12,299,940 and 22, US 8,907,823: Unclear, claims not read.** The page text ends before the claims. The
  description of row 22 is about H.264 binary arithmetic coding.

### Huffman tables and general decoding (C1b, C1c, C2b)

- **25, US 9,787,323: Reads on C1 and on C2b with `ruzstd`, by claim 8.** It is a method with no hardware:
  - "receiving a first table that associates a plurality of unencoded symbols to a corresponding plurality of
    coded symbol bitlengths": the code lengths of a canonical Huffman code.
  - "generating a second table that associates each of the corresponding plurality of bitlengths to a respective
    starting index": `offs` in [zlib-rs](https://raw.githubusercontent.com/trifectatechfoundation/zlib-rs/main/zlib-rs/src/inflate/inftrees.rs),
    `rank_indexes` in ruzstd, `next_code` in [miniz_oxide 0.9.1](https://docs.rs/miniz_oxide/latest/src/miniz_oxide/inflate/core.rs.html).
  - "generating the decode lookup table based on the first table and the second table": all three do this.
  - miniz_oxide's table holds the first code of each length, so there it depends on that being an "index". The
    `zstd` crate starts from weights (tableLog + 1 - length), so there it is **Unclear** at "bitlengths".
  - Claims 1 and 15 need "an integrated circuit". Prior art: [zlib 1.2.3](https://raw.githubusercontent.com/madler/zlib/v1.2.3/inftrees.c)
    (copyright 1995-2005) builds the same tables. The priority is 2016-12-11.
- **28, US 9,882,583 (granted from US 2016/0233881): Unclear for C2; does not read on C1.** Claim 1 needs "literal
  groups" and "copy groups" with lengths and an offset, a first portion of the groups Huffman coded, and "a second
  portion [...] without Huffman coding". A zstd frame with a Huffman block and a later raw-literals block does this.
  The deciding element is that a literal group is "not being preceded in the data file by an identical group",
  which a real match finder does not ensure. Deflate literals carry no group length. Turning off Huffman coding
  of literals would avoid it. The parent, US 9,337,862, **does not read** on miniz_oxide, which sorts the counts:
  claims 1, 6, 12 and 13 build a code "without first sorting the counts". zlib-rs and zstd were not checked.
- **24, US 12,511,044: Unclear for C2; does not read on C1.** Claim 1 needs symbols of type "Literal" or "Copy"
  processed "in one of a plurality of processing stream", chosen by type, then "merging the uncompressed data
  bytes from different processing streams". zstd decodes literals to a buffer and merges them with copies in
  order. The deciding element is "processing stream", whose examples in the description are hardware data paths.
  A Deflate decoder writes both kinds from one loop. Prior art: zstd (2016) predates the 2023-09-10 priority.

### LZ77 matching (C1a, C2a)

- **23, US 12,021,550: Unclear for C1 and C2.** Claims 10 and 17 need "configuring a memory to store input data
  corresponding to a search window size of an applied compression scheme" and "applying one of multiple lossless
  data compression schemes" with a "number of searches based on the applied compression scheme". Every level sets
  a window and a search depth. The deciding element is whether one format with levels, or a program that has both
  Deflate and Zstandard, offers "multiple lossless data compression schemes". One format with fixed settings
  would avoid it. Claim 1 needs "encoder circuitry". Prior art: RFC 1951 and zstd (2016) predate 2020-12-11.
- **55, US 8,090,027: Reads on C1, by claims 1, 8 and 14.** Claim 1, for Deflate:
  - "performing Lempel-Ziv ("LZ") compression [...] to produce compressed data including offsets that are
    represented as fixed-bit-length (FBL) encoded integers", with literals and lengths: matches held as integers.
  - "encoding the offsets [...] into variable-bit-length (VBL) encoded integers", "for each offset, determining a
    number of bits to use" and "generating a prefix [...] that indicates the number of bits": Deflate's distance
    code sets how many extra bits follow it.
  - Claim 8 is the same in the decoder, then "copying data from the portion to a tail end".
  - Limits: the description's own prefix is a run of 1 bits, but only dependent claim 5 requires that. C2 is
    **Unclear** at "prefix": the zstd offset code gives the number of extra bits, but it is FSE coded.
  - Prior art: RFC 1951 (1996) has the same distance codes. The priority is 2007-08-29.
- **47, US 9,577,665: Unclear for C1a and C2a.** Claims 1, 17 and 18 need a match longer than the previous one "by at
  least one more unit than a minimum length parameter", where the "parameter comprises an integer". Ordinary
  searches, such as `if (currentMl > ml)` in [zstd](https://raw.githubusercontent.com/facebook/zstd/v1.5.7/lib/compress/zstd_lazy.c), ask for
  one unit more, so they meet it only if the integer may be 0. The description gives 1, 2, 3 "or some other
  integer". Prior art: hash chains that keep the longest match, RFC 1951 (1996), predate 2014-05-09.
- **50, US 10,224,957: Reads on C1 with `zlib-rs` at levels 3 to 6, by claims 11 and 21.**
  - "identify a hash table entry", "perform data matching" for "a primary match result and a backward match
    result for the current position": hash search, then `fizzle_matches`.
  - "the output match result determined based on the primary match result for the current position [...] and a
    backward match result determined for a subsequent position": `fizzle_matches` in
    [medium.rs](https://raw.githubusercontent.com/trifectatechfoundation/zlib-rs/main/zlib-rs/src/deflate/algorithm/medium.rs) moves the next match
    back byte by byte and shortens the current one. The [level table](https://raw.githubusercontent.com/trifectatechfoundation/zlib-rs/main/zlib-rs/src/deflate/algorithm/mod.rs)
    uses it for levels 3 to 6.
  - Avoided by `miniz_oxide`, whose source extends no match backward, or by zlib-rs at another level.
  - C2a is **Unclear** at the same element: zstd picks a match first and then extends it backward ("catch up").
  - Prior art: [zlib-ng's deflate_medium.c](https://raw.githubusercontent.com/zlib-ng/zlib-ng/1.9.9-b1/deflate_medium.c), "Copyright (C) 2013
    Intel Corporation", has the same function. The priority is 2017-11-27.
- **61, US 10,116,327 (published as row 62): Reads on C2a at levels 3 and 4, by claims 1, 13 and 24.**
  - "produce, for each of multiple string prefixes of different string prefix sizes, an associated hash":
    zstd's double-fast search hashes 8 bytes and 5 bytes at the same position.
  - "write, to a different hash table for each string prefix size, a pointer to the present position":
    `hashLong[hl0] = hashSmall[hs0] = curr` ([source](https://raw.githubusercontent.com/facebook/zstd/v1.5.7/lib/compress/zstd_double_fast.c)).
  - Avoided by levels 1, 2 or 5 to 9, which use one prefix size for inputs above 256 KB
    ([level table](https://raw.githubusercontent.com/facebook/zstd/v1.5.7/lib/compress/clevels.h)). C1 uses one hash size.
  - Prior art: [zstd 0.6.1](https://raw.githubusercontent.com/facebook/zstd/v0.6.1/lib/compress/zstd_opt.h) (13 May, copyright 2016) writes a
    3-byte and a longer hash to two tables. The priority is 2016-07-22.
- **63, US 8,868,584: Unclear for C1a and C2a.** Claim 1 is hash matching: "a hash table address for each subpiece", a
  pointer, the "historical data" there, and "comparing each associated piece of the historical data to each
  subpiece of the input data". Every hash match finder does this if each piece is compared with its own subpiece,
  as in the description's basic example. It does not if each is compared with all. No crate or level avoids it.
  Claims 8 and 17 are close to it. Prior art: Stac (1989) and RFC 1951 (1996) predate 2012-01-13.
- **48, US 9,264,068 (parent of 47): Reads on C1 with `miniz_oxide`, by claim 14.**
  - "identifying a longest candidate string having a length" with a match "within a maximum distance corresponding
    to the length", then "replacing the longest candidate string with a copy pair": miniz_oxide drops a match when
    `cur_match_len == MIN_MATCH_LEN.into() && cur_match_dist >= 8 * 1024`, and allows 32 KB for longer ones
    ([source](https://docs.rs/miniz_oxide/latest/src/miniz_oxide/deflate/core.rs.html)).
  - An encoder with one distance limit for all lengths would avoid it, unless one limit also counts as
    "corresponding to the length". On that point `zlib-rs` (not checked) and C2a (one window) are **Unclear**.
  - Claim 1 needs "a distance multiple A" and claim 9 two kinds of "literal label". The crates have neither.
  - Prior art: [zlib 1.2.3](https://raw.githubusercontent.com/madler/zlib/v1.2.3/deflate.c) (copyright 1995-2005), "Matches of length 3 are
    discarded if their distance exceeds TOO_FAR". The priority is 2014-05-09.
- **36, US 10,812,630: Unclear for C1a and C2a.** Claim 7 (and device claim 19) describes lazy matching: a "best match
  for each of one or more byte positions within a window", then the "length-distance pair" if the current one is
  best, or else "the literal of the original data". The deciding element is "a path block of a search engine of a
  processing device": a hardware stage in the description, but the claim does not say hardware. Levels
  without lazy matching (zstd 1 to 5) would avoid claim 7. Prior art: RFC 1951 section 4 (1996) describes lazy
  matching. The priority is 2018-11-19. The other independent claims were read in part.

### Checksums (C1c, C3)

- **69, US 7,886,214: Reads on C3, and on C1c where a CRC-32 is made, on x86-64 with folding.** Claims 1 and 9:
  - "accessing a strict subset of the segments representing the message, the strict subset consisting of the most
    significant segments": the leading 128-bit registers in [crc32fast 1.5.6](https://docs.rs/crc32fast/latest/src/crc32fast/specialized/pclmulqdq.rs.html).
  - "transforming the strict subset of segments into a smaller set of segments", "redefining the segments" and
    "repeating": the loop of `reduce128` over 64 bytes at a time.
  - "determining the modular remainder based on the output set of segments": the final Barrett reduction.
  - This turns on one speedup, chosen at run time when the processor has PCLMULQDQ. The CPU's own CRC-32
    instruction (Arm) or a byte-at-a-time table would avoid folding. The claims do not name the instruction, so
    a table method that takes many bytes per step needs a check too.
  - Prior art: US 8,229,109 (row 70, lapsed, priority 2006-06-27) is about reduction by folding. Its text was not
    compared with these claims. The priority is 2007-12-18.
- **71, US 8,112,691 and 72, US 8,453,035: Unclear, and only if Adler-32 is computed.** Both need sub-partial sums
  held per SIMD lane, "scaling said SIMD second partial checksum, using a shift operation", and "correcting" it.
  [adler2 2.0.1](https://docs.rs/adler2/latest/src/adler2/algo.rs.html), used by miniz_oxide, keeps four sums, does `b_vec *= 4` and then corrects.
  The deciding elements are "a shift operation" and "a single SIMD pipeline" (71), or the "Single Instruction
  Multiple Data (SIMD)" sum (72): the source has a multiplication, which the compiler may turn into both.
  Adler-32 belongs to the zlib wrapper. ZIP entries hold raw Deflate with CRC-32, so raw Deflate avoids both.

### Does not read

Every independent claim of each patent has the element shown, and the design has no such element. "T" marks a
machine translation.

| # | Patent | Independent claims | Missing element |
|---|---|---|---|
| 7 | US 9,847,791 | 1, 6, 11 | "rANS technique using a Markov model of symbols" and "an escape code" to "a secondary probability distribution table" |
| 9 | US 12,355,470 | 1, 9, 17 | "sequence of restricted packets" without "excluded symbols", on "a channel" |
| 12 | US 12,726,640 | 1, 9, 10 | "out-of-range (OOR)" values that switch between two distribution functions |
| 14 | CN 117155405 (T) | 1 | tANS table built by "adjusting a state value according to the gradient" over several passes; RFC 8878 uses one fixed spread rule |
| 15 | CN 110602498 (T) | 1 | "dynamically maintaining and updating the frequency set" per symbol, and an encryption step; zstd counts are fixed per block |
| 16 | CN 116248130 (T) | 1, 8, 9, 10 | output in fixed pieces while a value is "greater than a first threshold"; FSE takes its bit count from a table |
| 18 | CN 116961675 (T) | 1 (10 not seen) | "period reduction factor" for "medical care data" |
| 19 | CN 114301468 (T) | 1, 7, 8, 9 | splitting the symbols at each one with "no dependency relationship" |
| 29 | US 8,125,357 | 1, 13, 18 | "decrement values" of the bits "unused" per code; the crates count bits used |
| 30 | US 9,094,039 | 1, 8, 14 | "a plurality of candidate addresses", one per code group; the crates do one lookup |
| 33 | US 11,663,119 | 1, 11, 16 | "selected decompression headers to be saved" when writing "is to be stalled" |
| 34 | US 11,500,638 | 1, 6, 12 | a "compression/decompression circuit" and cache memory |
| 35 | US 10,169,073 | 1, 9, 17 | "a hardware compression and decompression accelerator" |
| 40, 41 | US 10,630,312; US 10,831,497 | 1, 12, 17; 1, 11, 16 | one processor instruction complying "to an industry standard for compression" |
| 42 | US 11,226,839 | 1, 7, 13 | two machine generations with virtual machines |
| 45 | US 10,944,423 | 1 | test of "deflate compression accelerator hardware" |
| 46 | US 10,135,461 | 1 | "a hardware apparatus" with "a plurality of decoders" |
| 49 | US 9,590,655 | 1, 8, 16 | "hardware logic circuitry" or a "hardware data compression pipeline" |
| 53 | US 9,065,469 | 1, 9, 15 | "a trie structure" made by "overwriting a suffix array" |
| 56 | US 8,704,686 | 1, 11, 23 | "a plurality of dictionary memories" and "a best coverage of the current cycle of data" |
| 57, 89 | US 9,509,335; CN 105978573 (Chinese) | 1, 10, 19 | Huffman table from only "the initial fraction of the input block"; both formats count the whole block |
| 58 | US 9,515,678 | 1, 8, 15 | coding "without a memory to intermediately store the back pointers"; the crates store them (zlib-rs level 1 not checked) |
| 67 | US 10,379,853 | 1, 8 | instructions that write "a distance and number of matches" to sections of one register |
| 73 | US 11,748,098 | 1, 7 | a processor's "first checksum instruction" |
| 74 | US 8,610,605 | 1, 8, 15 | "unary size codes" |
| 75 | US 10,798,420 | 1, 7, 14 | "a predicted pixel intensity value" and two byte streams; the note on prediction and byte splitting must judge the whole pipeline |
| 76 | US 10,652,583 | 1, 11, 20, 24 | "a hybrid-compressed structure" of lossy color and lossless Alpha data |
| 81 | US 9,420,070 | 1, 12 | a header that marks "a streamable ZIP file", read from a data stream |
| 82, 83 | US 10,250,670; US 10,965,732 | 1, 9, 15 each | container sent over a network, with "a resumption point" (row 82 claim 15 seen in part) |
| 86 | US 9,628,111 | 1, 7, 13 | "a hardware data compressor"; its two hash tables are otherwise close to zstd levels 3 and 4 |
| 87 | US 9,983,851 | 1, 5, 14, 20 | "a first multiplexer" |
| 88 | CN 106788447 (T, in part) | 1, 8 | merging N parallel match lengths in pairs |
| - | [US 7,739,319](https://patents.google.com/patent/US7739319B2/en) (Intel, filed 2003-07-01, in force to 2027-03-10) | 1, 10, 20, 28, 35 | table lookup by "packed data shuffle"; the decoders index tables in memory |

## Search log

All on 2026-12-31. "WS" is the web search tool (US only; about 10 links per query). Queries are shortened.

| Database | Query | Date | Hits | Result |
|---|---|---|---|---|
| WS | US 11,234,023 rANS; tANS/FSE state table patent; Facebook zstd patent Collet FSE; ANS/FSE state table symbol spread (Google Patents only); tabled ANS claims; tANS encoding 2019-2025 | 12-31 | ~10 each | 1, 7, 9, 14; no Meta zstd patent |
| WS | ANS decoder normalized counts, Intel Apple Huawei; ANS interleaved states reverse decoding; FSE hardware Intel IBM Samsung; FSE table construction 2024-2025; Google ANS application | 12-31 | ~10 each | 15, 21; abandoned app |
| WS | zstd hardware decompressor (twice); zstd match finding software; zstd sequences and repeat offsets; Meta compression patents Collet; row-based match finder patent; LZ77 repeat offset cache | 12-31 | ~10 each | 19, 20, 23, 55; no Meta zstd or row patent |
| WS | DEFLATE LZ77 hash chain active patent; lazy matching Microsoft IBM Red Hat; SIMD tag row match finder | 12-31 | ~10 each | 47-52, 59, 60, 64 |
| WS | Huffman multiple streams jump table; table-driven decoding; length-limited canonical; interleaved branchless | 12-31 | ~10 each | 24-28, 38 |
| WS | SIMD match compare and copy; overlapping copy shuffle; stored block on incompressible data | 12-31 | ~10 each | 66, 74; no overlap-copy patent |
| WS | PCLMULQDQ CRC patent; Intel "determining a message residue"; Adler-32 SIMD; IBM Deflate instruction; ZIP entry precompressed CRC patent; ZIP without recompressing | 12-31 | ~10 each | 40-45, 68-73, 78-84 |
| WS | Apple LZFSE patent; Apple "Improved Compression System" 15/083,296 (again in stage 2); numbers and titles of 20, 21, 23, 30, 31, 34, 40-42, 84 | 12-31 | ~10 each | 76, 77; little else |
| WS | Expired LZ77 patents; prior art (LZ77, Huffman, canonical, decoding tables, CRC, LZX, xxHash, Huff0, zstd) | 12-31 | ~10 each | Prior art section |
| WS | IETF IPR disclosure RFC 8878/8478/1951; zstd PATENTS removal | 12-31 | ~10 each | no disclosure page shown |
| Google Patents | Status, loaded: rows 1-3, 7-11, 14, 15, 24-27, 47, 49-53, 55-60, 66, 68-73; US 2017/0164007 | 12-31 | 1 each | see table |
| Google Patents | Stage 1 status, refused (503): 57 rows and US 5,686,915 | 12-31 | 0 | read later in stage 2, except US 5,686,915 |
| Google Patents | Stage 2, claims of every in-force row (not reached for 8, 21, 22); status of rows 2, 4-6, 12, 13, 16-23, 28-46, 48, 54, 61, 63-65, 67, 74-76, 78-89 | 12-31 | 1 each | see table; no 503 |
| Google Patents | Relatives: GB 2538218 A, US 2023/0057492, 9,882,583, 9,337,862, 10,630,987, 9,325,813 (unrelated); the 12 older numbers in Open uncertainties | 12-31 | 1 each | see Claim analysis; of the 12, 1 active, 11 expired |
| Google Patents, UK IPO | EP 4138394 A1; US 9,983,851 B2; GB 2538218 B document (UK IPO) | 12-31 | 0 | 404; 404 but loaded as B1; redirected to a search page |
| Crate and library source | zstd 1.5.7, 1.3.0, 0.6.1; ruzstd 0.9.1; miniz_oxide 0.9.1; adler2 2.0.1; crc32fast 1.5.6; zlib-rs (main); zlib 1.2.3; zlib-ng 1.9.9-b1 | 12-31 | - | linked where used |
| Other | RFC 1950, 1951, 8878; APPNOTE 6.3.10; zstd PATENTS, LICENSE, PR 801, releases; arXiv; blogs; LOC; FAQ | 12-31 | - | read |

Refused or failed: Google Patents returned HTTP 503 from partway through stage 1 until its end, and never in
stage 2. In stage 1, datatracker.ietf.org IPR search returned 403 (RFC 8878, 8478, 1951 and the 8478bis draft). patents.justia.com
and freepatentsonline.com returned 403. USPTO PDF downloads and patentimages gave no answer or 403.
gzip.org/algorithm.txt returned 404. The dhirschb "Prefix.pdf" came back unreadable.

## Open uncertainties

- **For a person to decide:** whether to accept the "Reads" rows (11, 25, 48, 50, 55, 61, 69), given that each has
  older prior art in this note, and whether the "Unclear" elements in the Summary matter.
- **Claims to check in the PDF:** rows 8, 21 and 22 (granted claims not read), and every "Reads" row. A small model
  returned all quotes, and shortened some claims (rows 3, 6, 15, 33-36, 41, 42, 57, 58, 73, 76, 82, 83, 88).
- **Pending, so no verdict:** rows 2, 4, 13 and 17. They could still be granted with other claims. Row 13 has a
  US relative (18/178,437) that was not looked up. Row 65 is "Withdrawn". Row 77 has no publication number.
- **Relatives:** other countries' members of the "Reads" families were not searched. US 10,057,603, 10,313,672 and
  10,630,987, first listed as relatives of row 22, appear to be from another family (priority 2011).
- **Crate code may change:** zlib-rs was read from its main branch, and its other levels were not compared.
  `flate2`, the `zip` crate and ruzstd's encoder were not read.
- **Search not complete for any element.** New queries were still turning up candidates when stage 1 ended,
  and citation lists were not followed. Only US 11,234,023's citing list was read. All elements are unfinished.
- **Espacenet, USPTO Patent Public Search and CNIPA were not searched.** Non-English and non-US patents are thinly
  covered. Candidates rest on titles, abstracts and summaries from a small model or a search tool, and status
  lines came the same way. No Zstandard patent by Meta was found, but inventor and assignee searches were not possible.
- **Older hits, now looked up.** Google Patents shows "Expired - Lifetime" for US 7,043,088, 7,129,864, 7,348,901,
  6,573,847 and 5,912,636, and "Expired - Fee Related" for US 7,283,591, 7,333,037, 6,580,377, 6,094,151,
  6,621,428 and 9,229,719. US 7,739,319 is in force and is in the "Does not read" table.
- **Left out as outside the design:** video and image coders, LZW, ZIP encryption, storage systems (US 8,456,332).
- **No prior art found** for SIMD match comparison, overlapping copy, or SIMD decoding beyond Giesen 2014. No
  dated source was read for the row-based match finder, 1995 LZX repeat offsets, or lazy matching before 1996.
- **IETF disclosures** need a person to open the datatracker. Whether the old zstd grant matters for code from
  1.3.1 or later is a legal question. Crate licenses were not searched for patent terms.
