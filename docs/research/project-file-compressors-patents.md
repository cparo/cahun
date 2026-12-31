# Patent status of the project-file compressors (Deflate, Zstandard, ZIP entry)

Research note, 2026-12-31. This is not legal advice and does not replace the judgment of legal counsel. It
was made by a demonstration workflow and records what public sources show, so a reviewer can check it.
Legal statuses come from Google Patents, whose status is Google's own estimate and not a legal conclusion.

Stage 1 only (GitHub issue #45). No claim has been compared with the design. The candidate search is
**unfinished**: see "Open uncertainties".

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
| C1 Deflate | Not yet assessed (claims not read) | - |
| C2 Zstandard | Not yet assessed (claims not read) | - |
| C3 ZIP entry | Not yet assessed (claims not read) | - |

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
excerpts. Hardware patents are listed where their claims might be broad enough to reach software; that is
unread for most. All links are Google Patents. "-" means the value was not read in any source.

| # | Patent | Assignee | Priority / filing | Est. term end | Element | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| 1 | US 11,234,023 (rANS; claims 1, 19, 20 are a two-phase decoder) | Microsoft | 2019-06-28 | 2039-06-28 | C2c | [GP](https://patents.google.com/patent/US11234023B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 2 | US 2022/0109891 (continuation of 1, app 17/552,295) | Microsoft | 2019-06-28 / 2021-12-15 | - | C2c | [GP](https://patents.google.com/patent/US20220109891A1/en) | | status pending |
| 3 | EP 3 991 303 B1 (family of 1) | Microsoft | 2019-06-28 / 2020-05-11 | - | C2c | [GP](https://patents.google.com/patent/EP3991303B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 4 | EP 4 607 803 (family of 1) | Microsoft | 2019-06-28 | - | C2c | [GP](https://patents.google.com/patent/EP4607803A3/en) | | fetch refused (503) |
| 5 | CN 114073009 B (family of 1) | Microsoft | 2019-06-28 | - | C2c | [GP](https://patents.google.com/patent/CN114073009B/en) | | fetch refused (503) |
| 6 | KR 102922298 B1 (family of 1) | Microsoft | 2019-06-28 | - | C2c | [GP](https://patents.google.com/patent/KR102922298B1/en) | | fetch refused (503) |
| 7 | US 9,847,791 (rANS tables; also published as US 2016/0248440) | Petagene | 2015-02-11 / 2016-02-11 | 2036-02-11 | C2c | [GP](https://patents.google.com/patent/US9847791B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 8 | GB 2538218 B (family of 7) | Individual (Greenfield, Rrustemi) | 2015-02-11 | 2035-02-11 | C2c | [GP](https://patents.google.com/patent/GB2538218B/en) | In force | agent (Google Patents), 2026-12-31 |
| 9 | US 12,355,470 (packet encoding, tANS in description) | Samsung Display | 2022-01-23 / 2022-04-04 | 2044-04-06 | C2c | [GP](https://patents.google.com/patent/US12355470/en) | In force | agent (Google Patents), 2026-12-31 |
| 10 | US 12,113,554 (parallel Huffman and ANS-style coder) | Samsung | 2022-07-12 / 2022-09-07 | 2043-04-06 | C2b, C2c | [GP](https://patents.google.com/patent/US12113554B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 11 | US 12,119,847 (noniterative entropy coding) | Synaptics | 2022-10-21 | 2043-03-06 | C2c, C2d | [GP](https://patents.google.com/patent/US12119847B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 12 | US 12,726,640 (cites 1) | Nokia | - | - | C2c | [GP](https://patents.google.com/patent/US12726640B2/en) | | fetch refused (503) |
| 13 | JP 2023-184342 (family cites 1) | Kioxia | - | - | C2c | [GP](https://patents.google.com/patent/JP2023184342A/en) | | fetch refused (503) |
| 14 | CN 117155405 B (building tANS tables) | Haifei Technology | 2023-08-09 | 2043-08-09 | C2c | [GP](https://patents.google.com/patent/CN117155405B/en) | In force | agent (Google Patents), 2026-12-31 |
| 15 | CN 110602498 A/B (adaptive finite state entropy) | Tang Chipeng | 2019-09-20 | 2039-09-20 | C2c | [GP](https://patents.google.com/patent/CN110602498A/en) | In force | agent (Google Patents), 2026-12-31 |
| 16 | CN 116248130 B (family cites 1) | - | - | - | C2c | [GP](https://patents.google.com/patent/CN116248130B/en) | | fetch refused (503) |
| 17 | CN 116366071 A (family cites 1) | - | - | - | C2c | [GP](https://patents.google.com/patent/CN116366071A/en) | | fetch refused (503) |
| 18 | CN 116961675 B (family cites 1) | - | - | - | C2c | [GP](https://patents.google.com/patent/CN116961675B/en) | | fetch refused (503) |
| 19 | CN 114301468 A (FSE encoding for zstd) | - | - | - | C2c | [GP](https://patents.google.com/patent/CN114301468A/zh) | | fetch refused (503) |
| 20 | US 11,973,519 / US 2020/0326910 (FSE table accelerator; link between the two numbers is inferred from the title) | - | - | - | C2c | [GP](https://patents.google.com/patent/US11973519B2/en) | | fetch refused (503) |
| 21 | US 12,299,940 (interleaved variable-rate streams, ANS; prior pub. US 2023/0057492; EP 4138394) | - | - | - | C2c, C2d | [GP](https://patents.google.com/patent/US12299940B2/en) | | fetch refused (503) |
| 22 | US 8,907,823 (interleaved entropy coders; relatives US 10,057,603, 10,313,672, 10,630,987) | - | - | - | C2b, C2d | [GP](https://patents.google.com/patent/US8907823B2/en) | | fetch refused (503) |
| 23 | US 12,021,550 / US 2021/0135685 (zstd and zlib compression engine; numbers linked by title) | - | - | - | C1a, C2a | [GP](https://patents.google.com/patent/US12021550B2/en) | | fetch refused (503) |
| 24 | US 12,511,044 (also US 2025/0085852; decompression in several streams by symbol type) | Rivos, now Meta | 2023-09-10 / 2024-09-10 | 2044-09-10 | C1c, C2d | [GP](https://patents.google.com/patent/US12511044B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 25 | US 9,787,323 (Huffman decode table rebuild) | Microsoft | 2016-12-11 / 2017-03-30 | 2037-03-30 | C1c, C2b | [GP](https://patents.google.com/patent/US9787323B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 26 | US 9,252,805 (parallel Huffman decoder) | IBM | 2015-03-28 | 2035-03-28 | C1c | [GP](https://patents.google.com/patent/US9252805B1/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 27 | US 9,697,899 (parallel Deflate decoding with CAM) | Intel | 2015-12-21 | 2035-12-21 | C1c | [GP](https://patents.google.com/patent/US9697899B1/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 28 | US 2016/0233881 (also WO 2015/191456; length-limited canonical Huffman) | - | - | - | C1b, C2b | [GP](https://patents.google.com/patent/US20160233881A1/en) | | fetch refused (503) |
| 29 | US 8,125,357 (Deflate decompressor) | - | - | - | C1c | [GP](https://patents.google.com/patent/US8125357B1/en) | | fetch refused (503) |
| 30 | US 9,094,039 (efficient Deflate decompression) | - | - | - | C1c | [GP](https://patents.google.com/patent/US9094039B2/en) | | fetch refused (503) |
| 31 | US 8,933,824 (Deflate hardware decompression) | IBM | app 14/012,452 | - | C1c | [GP](https://patents.google.com/patent/US8933824B1/en) | | fetch refused (503) |
| 32 | US 9,374,106 (Deflate decompression context save) | - | - | - | C1c | [GP](https://patents.google.com/patent/US9374106B2/en) | | fetch refused (503) |
| 33 | US 11,663,119 (decompression headers and symbol starts) | - | - | - | C1c | [GP](https://patents.google.com/patent/US11663119B2/en) | | fetch refused (503) |
| 34 | US 11,500,638 (hardware compression engine) | - | - | - | C1, C2 | [GP](https://patents.google.com/patent/US11500638B1/en) | | fetch refused (503) |
| 35 | US 10,169,073 (stateful compression accelerators) | - | - | - | C1, C2 | [GP](https://patents.google.com/patent/US10169073B2/en) | | fetch refused (503) |
| 36 | US 10,812,630 (merging in a compression accelerator) | - | - | - | C1a, C2a | [GP](https://patents.google.com/patent/US10812630B2/en) | | fetch refused (503) |
| 37 | US 7,538,695 (Deflate in a compression engine) | - | - | - | C1a, C1b | [GP](https://patents.google.com/patent/US7538695B2/en) | | fetch refused (503) |
| 38 | US 7,538,696 (Huffman decoding in a compression engine) | - | - | - | C1c | [GP](https://patents.google.com/patent/US7538696B2/en) | | fetch refused (503) |
| 39 | US 7,307,552 (hardware Deflate) | - | - | - | C1 | [GP](https://patents.google.com/patent/US7307552B2/en) | | fetch refused (503) |
| 40 | US 10,630,312 (compress/decompress instruction) | IBM | 2019-01-31 | - | C1 | [GP](https://patents.google.com/patent/US10630312B1/en) | | fetch refused (503) |
| 41 | US 10,831,497 (instruction with history buffer) | IBM | - | - | C1 | [GP](https://patents.google.com/patent/US10831497B2/en) | | fetch refused (503) |
| 42 | US 11,226,839 (same feature set, compatibility) | IBM | - | - | C1 | [GP](https://patents.google.com/patent/US11226839B2/en) | | fetch refused (503) |
| 43 | US 8,806,292 (hybrid accelerator and software) | - | - | - | C1b | [GP](https://patents.google.com/patent/US8806292B2/en) | | fetch refused (503) |
| 44 | US 9,171,007 (accelerator protocol) | - | - | - | C1 | [GP](https://patents.google.com/patent/US9171007B2/en) | | fetch refused (503) |
| 45 | US 10,944,423 (verifying a Deflate accelerator) | - | - | - | C1 | [GP](https://patents.google.com/patent/US10944423B2/en) | | fetch refused (503) |
| 46 | US 10,135,461 (decompression with hardware and software) | Intel | - | - | C1c | [GP](https://patents.google.com/patent/US10135461B2/en) | | fetch refused (503) |
| 47 | US 9,577,665 (Deflate match selection) | Tidal Systems | 2014-05-09 / 2016-02-12 | 2034-05-09 | C1a | [GP](https://patents.google.com/patent/US9577665B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 48 | US 9,264,068 (parent of 47) | - | - | - | C1a | [GP](https://patents.google.com/patent/US9264068B2/en) | | fetch refused (503) |
| 49 | US 9,590,655 (parallel hashing, lazy selection, Huffman) | Microsoft | 2015-03-27 / 2015-06-12 | 2035-06-16 | C1a | [GP](https://patents.google.com/patent/US9590655B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 50 | US 10,224,957 (hash matching with backward matching) | Intel | 2017-11-27 | 2037-11-27 | C1a, C2a | [GP](https://patents.google.com/patent/US10224957B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 51 | US 10,097,201 (hash chains on data runs) | Intel | 2017-11-30 | 2037-11-30 | C1a, C2a | [GP](https://patents.google.com/patent/US10097201B1/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 52 | US 9,768,802 (look-ahead hash chain) | Intel | 2015-09-24 / 2017-01-13 | 2035-09-24 | C1a, C2a | [GP](https://patents.google.com/patent/US9768802B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 53 | US 9,065,469 (trie match enumeration) | Microsoft | 2011-06-03 / 2013-07-19 | 2031-06-03 | C1a, C2a | [GP](https://patents.google.com/patent/US9065469B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 54 | US 8,493,249 (parent of 53) | - | - | - | C1a, C2a | [GP](https://patents.google.com/patent/US8493249B2/en) | | fetch refused (503) |
| 55 | US 8,090,027 (variable-length offsets; dependent claim 6 reuses an earlier offset) | Red Hat | 2007-08-29 | 2030-11-02 | C2a | [GP](https://patents.google.com/patent/US8090027B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 56 | US 8,704,686 (parallel match selection) | IBM | 2013-01-03 | 2033-01-03 | C1a | [GP](https://patents.google.com/patent/US8704686B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 57 | US 9,509,335 (Huffman tables from part of a block) | VIA Alliance, now Zhaoxin | 2015-05-11 / 2015-10-14 | 2035-10-14 | C1b | [GP](https://patents.google.com/patent/US9509335B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 58 | US 9,515,678 (encode LZ77 tokens directly; app pub. US 2016/0336960) | VIA Alliance, now Zhaoxin | 2015-05-11 / 2015-10-14 | 2035-10-14 | C1b | [GP](https://patents.google.com/patent/US9515678B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 59 | US 8,766,827 (parallel LZ77 and Huffman) | Intel | 2013-03-15 / 2013-03-29 | 2033-03-29 | C1a | [GP](https://patents.google.com/patent/US8766827B1/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 60 | US 9,813,079 (LZ77 match extension) | IBM | 2016-02-29 | 2036-04-29 | C1a | [GP](https://patents.google.com/patent/US9813079B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 61 | US 10,116,327 (several hash tables) | Intel | - | - | C1a, C2a | [GP](https://patents.google.com/patent/US10116327B2/en) | | fetch refused (503) |
| 62 | US 2018/0026652 (several hash tables) | - | - | - | C1a, C2a | [GP](https://patents.google.com/patent/US20180026652A1/en) | | fetch refused (503) |
| 63 | US 8,868,584 (compression pattern matching) | - | - | - | C1a, C2a | [GP](https://patents.google.com/patent/US8868584B2/en) | | fetch refused (503) |
| 64 | JP 2019-522940 (SIMD hash search) | - | - | - | C1a, C2a | [GP](https://patents.google.com/patent/JP2019522940A/en) | | fetch refused (503) |
| 65 | DE 11 2017 003708 T5 (parallel LZ77 matching) | - | - | - | C1a, C2a | [GP](https://patents.google.com/patent/DE112017003708T5/en) | | fetch refused (503) |
| 66 | US 9,489,199 (vector compare for LZ77 matching) | Intel | 2012-12-28 | 2034-11-20 | C1c | [GP](https://patents.google.com/patent/US9489199B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 67 | US 10,379,853 (later member of 66) | - | - | - | C1c | [GP](https://patents.google.com/patent/US10379853B2/en) | | fetch refused (503) |
| 68 | US 8,689,078 (CRC by segments) | Intel | 2007-07-13 | 2029-09-03 | C1c, C3 | [GP](https://patents.google.com/patent/US8689078B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 69 | US 7,886,214 (CRC by repeated transforms) | Intel | 2007-12-18 | 2029-05-16 | C1c, C3 | [GP](https://patents.google.com/patent/US7886214B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 70 | US 8,229,109 (modular reduction by folding) | Intel | 2006-06-27 | - | C1c | [GP](https://patents.google.com/patent/US8229109B2/en) | Lapsed (fees) | agent (Google Patents), 2026-12-31 |
| 71 | US 8,112,691 (SIMD Fletcher/Adler) | Oracle (Sun) | 2008-03-25 | 2030-12-08 | C1c | [GP](https://patents.google.com/patent/US8112691B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 72 | US 8,453,035 (continuation of 71) | Oracle | 2008-03-25 / 2012-01-05 | 2028-03-25 | C1c | [GP](https://patents.google.com/patent/US8453035B1/en) | In force | agent (Google Patents), 2026-12-31 |
| 73 | US 11,748,098 (Adler instructions; also US 2022/0357947) | Apple | 2021-05-05 | 2041-05-05 | C1c | [GP](https://patents.google.com/patent/US11748098B2/en) | In force | agent (Google Patents), 2026-12-31 |
| 74 | US 8,610,605 (data compression; block handling unread) | - | - | - | C1b | [GP](https://patents.google.com/patent/US8610605B2/en) | | fetch refused (503) |
| 75 | US 10,798,420 (lossless coding of single-channel images) | - | - | - | C1, C2 | [GP](https://patents.google.com/patent/US10798420B2/en) | | fetch refused (503) |
| 76 | US 10,652,583 (image assets using LZFSE) | Apple | - | - | C2c | [GP](https://patents.google.com/patent/US10652583B2/en) | | fetch refused (503) |
| 77 | US app 15/083,296 "Improved compression system" (LZFSE; outcome unknown) | Apple | 2016-03-29 | - | C2a, C2c | [mention](https://patents.google.com/patent/US20180054630A1/en) | | no publication number found |
| 78 | US 7,844,579 (archive file management) | PKWARE | - | - | C3 | [GP](https://patents.google.com/patent/US7844579B2/en) | | fetch refused (503) |
| 79 | US 8,230,482 (archive file management) | PKWARE | - | - | C3 | [GP](https://patents.google.com/patent/US8230482B2/en) | | fetch refused (503) |
| 80 | US 8,959,582 (archive file management) | PKWARE | - | - | C3 | [GP](https://patents.google.com/patent/US8959582B2/en) | | fetch refused (503) |
| 81 | US 9,420,070 (streaming ZIP) | - | - | - | C3 | [GP](https://patents.google.com/patent/US9420070B2/en) | | fetch refused (503) |
| 82 | US 10,250,670 (streaming ZIP) | - | - | - | C3 | [GP](https://patents.google.com/patent/US10250670B2/en) | | fetch refused (503) |
| 83 | US 10,965,732 (streaming ZIP) | - | - | - | C3 | [GP](https://patents.google.com/patent/US10965732B2/en) | | fetch refused (503) |
| 84 | US 2013/0346379 (streaming ZIP, app 13/531,105) | - | - | - | C3 | [GP](https://patents.google.com/patent/US20130346379A1/en) | | fetch refused (503) |
| 85 | US 8,909,813 (processing compressed traffic) | - | - | - | C1c | [GP](https://patents.google.com/patent/US8909813B2/en) | | fetch refused (503) |
| 86 | US 9,628,111 (several match-search hash tables) | - | - | - | C1a | [GP](https://patents.google.com/patent/US9628111B2/en) | | fetch refused (503) |
| 87 | US 9,983,851 (Adler-32 checksum circuit) | - | - | - | C1c | [GP](https://patents.google.com/patent/US9983851B2/en) | | fetch refused (503) |
| 88 | CN 106788447 B (LZ77 match length output) | - | - | - | C1a, C1c | [GP](https://patents.google.com/patent/CN106788447B/en) | | fetch refused (503) |
| 89 | CN 105978573 B (hardware compressor, Huffman tables) | - | - | - | C1b | [GP](https://patents.google.com/patent/CN105978573B/en) | | fetch refused (503) |

Abandoned: US 2017/0164007 (Google, mixed Boolean and symbol ANS, priority 2015-12-07, C2c),
[GP](https://patents.google.com/patent/US20170164007A1/en); Status **Abandoned**, agent (Google Patents),
2026-12-31.

Expired by term (filing date + 20 years is past; printed adjustments not checked), listed for completeness.
Numbers, holders and filing dates are from the
[compression FAQ](http://www.faqs.org/faqs/compression-faq/part1/section-7.html) unless linked:

- US 4,701,745, Ferranti (later Stac), 1986-03-03: LZ77 with hashing (Waterworth).
- US 4,853,696, Univ. of Central Florida, 1987-04-13: Huffman code converter.
- US 4,906,991, Xerox, 1988-04-29: tree-based LZ77.
- US 4,955,066, Microsoft, 1989-10-13: run-length, phrase and Huffman stages.
- US 5,003,307, Stac, 1989-10-06; US 5,016,009, Stac, 1989-01-13; US 5,126,739, Stac, 1990-11-27: LZ77
  search and offset hash tables.
- US 5,049,881, Intersecting Concepts, 1990-06-18: LZ77 with hashing.
- US 5,051,745, Katz (PKWARE), 1990-08-21: LZ77 search with sorted hash tables.
- US 5,155,484, Salient Software, 1991-09-13: direct lookup table.
- US 5,455,577, Microsoft, 1993-03-12: two-level search structure.
- [US 5,686,915](https://patents.google.com/patent/US5686915A/en), Xerox, filed 1995: interleaved Huffman.
- [US 5,970,177](https://patents.google.com/patent/US5970177), filed 1997: Deflate-style selective encoding.

The filing years of the last two come from search results; their pages were not read.

## Claim analysis

Left for the claims stage.

## Search log

All on 2026-12-31. "WS" is the web search tool (US only; about 10 links per query). Queries are shortened.

| Database | Query | Date | Hits | Result |
|---|---|---|---|---|
| WS | US 11,234,023 rANS; tANS/FSE state table patent; Facebook zstd patent Collet FSE | 12-31 | ~10 each | 1; no Meta zstd patent |
| WS | ANS/FSE state table symbol spread (Google Patents only); tabled ANS claims; tANS encoding 2019-2025 | 12-31 | ~10 each | 7, 9, 14 |
| WS | ANS decoder normalized counts, Intel Apple Huawei; ANS interleaved states reverse decoding | 12-31 | ~10 each | 21 |
| WS | FSE hardware Intel IBM Samsung; FSE table construction 2024-2025; Google ANS application | 12-31 | ~10 each | 15; abandoned app |
| WS | zstd hardware decompressor (twice); zstd match finding software; zstd sequences and repeat offsets | 12-31 | ~10 each | 19, 20, 23 |
| WS | Meta compression patents Collet; row-based match finder patent; LZ77 repeat offset cache | 12-31 | ~10 each | 55; no Meta zstd or row patent |
| WS | DEFLATE LZ77 hash chain active patent; lazy matching Microsoft IBM Red Hat; SIMD tag row match finder | 12-31 | ~10 each | 47-52, 59, 60, 64 |
| WS | Huffman multiple streams jump table; table-driven decoding; length-limited canonical; interleaved branchless | 12-31 | ~10 each | 24-28, 38 |
| WS | SIMD match compare and copy; overlapping copy shuffle; stored block on incompressible data | 12-31 | ~10 each | 66, 74; no overlap-copy patent |
| WS | PCLMULQDQ CRC patent; Intel "determining a message residue"; Adler-32 SIMD | 12-31 | ~10 each | 68-73 |
| WS | IBM Deflate instruction; ZIP entry precompressed CRC patent; ZIP without recompressing | 12-31 | ~10 each | 40-45, 78-84 |
| WS | Apple LZFSE patent; Apple "Improved Compression System" 15/083,296 | 12-31 | ~10 each | 76, 77 |
| WS | Numbers and titles of 20, 21, 23, 30, 31, 34, 40-42, 84 (for dates and owners) | 12-31 | ~10 each | little found |
| WS | Expired LZ77 patents; prior art (LZ77, Huffman, canonical, decoding tables, CRC, LZX, xxHash, Huff0, zstd) | 12-31 | ~10 each | Prior art section |
| WS | IETF IPR disclosure RFC 8878/8478/1951; zstd PATENTS removal | 12-31 | ~10 each | no disclosure page shown |
| Google Patents | Status, loaded: rows 1-3, 7-11, 14, 15, 24-27, 47, 49-53, 55-60, 66, 68-73; US 2017/0164007 | 12-31 | 1 each | see table |
| Google Patents | Status, refused (503): every row marked so, and US 5,686,915; most tried once, rows 20 and 40 three or more times | 12-31 | 0 | blank |
| Other | RFC 1950, 1951, 8878; APPNOTE 6.3.10; zstd PATENTS, LICENSE, PR 801, releases; arXiv; blogs; LOC; FAQ | 12-31 | - | read |

Refused or failed: Google Patents returned HTTP 503 from partway through the run until its end.
datatracker.ietf.org IPR search returned 403 (RFC 8878, 8478, 1951 and the 8478bis draft). patents.justia.com
and freepatentsonline.com returned 403. USPTO PDF downloads and patentimages gave no answer or 403.
gzip.org/algorithm.txt returned 404. The dhirschb "Prefix.pdf" came back unreadable.

## Open uncertainties

- **Statuses:** every blank Status row needs a later retry or a human. Nothing was guessed from dates.
- **Search not complete for any element.** New queries were still turning up candidates when the run ended,
  and citation lists could not be followed once Google Patents refused. Only US 11,234,023's citing list was
  read. The elements C1a-C1c, C2a-C2d and C3 are all unfinished.
- **Espacenet, USPTO Patent Public Search and CNIPA were not searched.** Only the web search tool and single
  patent pages were used. Non-English and non-US patents are thinly covered.
- **Excerpt screening:** candidates rest on titles, abstracts and summaries returned by a small model or a
  search tool. Element labels are first guesses. Long pages were read only in part (often the first 100,000
  characters), so claims were mostly not seen. Status lines came through the same tool.
- **Older hits not listed or dated:** US 7,043,088, 7,129,864, 7,283,591, 7,333,037, 7,348,901, 6,573,847,
  6,580,377, 5,912,636, 6,094,151, 6,621,428 and general SIMD shuffle patents (US 7,739,319, 9,229,719)
  came up. Their filing dates were not read, so they are neither cleared as expired nor checked.
- **Other hits left out as apparently outside the design:** video and image entropy coders, LZW, encryption
  ZIP patents, storage-system compression (for example US 8,456,332). A reviewer may disagree.
- **No prior art found** for SIMD match comparison or overlapping copy, or for the SIMD decoding tricks
  beyond Giesen 2014. No dated source was read for the row-based match finder, for LZX repeat offsets from
  1995, or for lazy matching before 1996.
- **Zstandard patents by Meta:** none found in these searches. Inventor and assignee searches on a patent
  database were not possible.
- **IETF disclosures** need a person to open the datatracker.
- **The old zstd grant:** whether it still matters for code taken from 1.3.1 or later is a legal question
  this note does not answer. Crate licenses (`flate2`, `miniz_oxide`, `zlib-rs`, `zstd`, `ruzstd`) were not
  searched for patent terms.
