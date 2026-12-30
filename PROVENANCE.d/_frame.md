# Provenance

Every citation needs a source, locator and read value (`direct`, `via` or `none`).
Write `missing` for a locator that was not read. Before a task uses a source, it adds a row here
(title, address, date, sha256 of the fetched file, terms, what is used).

## Constants of the first version (`spec/constants.tsv`)

Used from each source: numbers and the names of quantities, with a citation. No text is copied.
The planner of the ricemath libraries read these documents on 2026-12-24. The first task reads them again and adds the sha256 values.

| Source | Address | What is used |
|---|---|---|
| CODATA 2022 adjustment (Mohr, Newell, Taylor, Tiesinga 2024) | https://arxiv.org/abs/2409.03787 | G, c, h, k, e, Stefan-Boltzmann constant (Table XXXII) |
<!-- parts -->

## Planner records (`spec/calibrations/*.md`)

The records name their sources. A record is not a value of the library until a task reads its source again,
see `spec/calibrations/README.md`.

## Fetched documents (`docs/sources/`; never in the package)

| Title | Address | Date | sha256 | Terms | What is used |
|---|---|---|---|---|---|
| CODATA recommended values of the fundamental physical constants: 2022 (Mohr, Newell, Taylor, Tiesinga) | https://arxiv.org/pdf/2409.03787 | 2026-12-25 | e28b75e78eb78978772f8bd7fb61735e62c9f7532e25d77afaf8183321c8d1a5 | arXiv e-print; the task text states the arXiv non-exclusive licence or a more open one. The file itself prints no licence line. It is read and cited; its text is not republished. | The numbers of Table XXXII for G, c, h, k, e and the Stefan-Boltzmann constant. Read: direct. |
| UFC 3-220-20, Foundations and Earth Structures, 16 January 2025 (Unified Facilities Criteria, US Department of Defense) | https://www.wbdg.org/FFC/DOD/UFC/ufc_3_220_20_2025.pdf | 2026-12-25 | 9e4376d730b0bcae7daffb1c2afabf31a85622fb471541f0ce33eba4bcec204f | Public document of the United States government; page 1 of the document prints "Approved for public release; distribution unlimited" and says that copyrighted material in it is marked at its point of use; the pages read here carry no such mark. Saved as docs/sources/ufc-3-220-20-2025.pdf, not in the package. Read and cited; its text and tables are not republished. | File pages 325 to 334 (printed pages 287 to 296): Eq. 5-15 to 5-21, Table 5-2 (the N-gamma column of Terzaghi), Tables 5-4 to 5-8 and Figure 5-5, each number read on the text layer and on the page image. Read: direct. |
| UFC 3-220-20, Foundations and Earth Structures, 16 January 2025 (same file as the row above) | https://www.wbdg.org/FFC/DOD/UFC/ufc_3_220_20_2025.pdf | 2026-12-25 | 9e4376d730b0bcae7daffb1c2afabf31a85622fb471541f0ce33eba4bcec204f | Same terms as the row above. Read and cited; its text and tables are not republished. | Printed page 177 (file page 215): Eq. 4-2 (K0); printed page 214 (file page 252): Eq. 4-15 (K_AE) and the text on seismic pressures; each number read on the text layer, and the page image of file page 252. Read: direct. |
| UFC 3-220-20, Foundations and Earth Structures, 16 January 2025 (same file as the rows above) | https://www.wbdg.org/FFC/DOD/UFC/ufc_3_220_20_2025.pdf | 2026-12-25 | 9e4376d730b0bcae7daffb1c2afabf31a85622fb471541f0ce33eba4bcec204f | Same terms as the rows above. Read and cited; its text and tables are not republished. | Printed pages 411 to 416 (file pages 449 to 454): Eq. 6-6 and 6-7 (beta method), Eq. 6-8 (alpha method), Eq. 6-9 (alpha = 0.28 (su/Pa)^-0.44; exponent read on the page image of file page 454); printed page 421 and 423: Eq. 6-27 (tip, Nc term); printed pages 431 and 432: Eq. 6-37 (group) and Table 6-26 (read as text, not used in code). Tables 6-13 to 6-15 and 6-17 are not used: the factors are arguments. Read: direct. |
| NIST report on liquefaction and shear-wave velocity: Draft Guidelines for Evaluating Liquefaction Resistance Using Shear Wave Velocity Measurements and Simplified Procedures (NISTIR 6277, PB99117897; the text cites it as NIST GCR 99-777) | https://nehrpsearch.nist.gov/static/files/NIST/PB99117897.pdf | 2026-12-25 | 89f0682ea2abf656884a5e28048210a14c2784051f9897ea5d441f0e93bed80d | Publication of the National Institute of Standards and Technology (United States government). A scanned page near the front carries the generic NTIS notice "Protected under international copyright, all rights reserved" for the reproduced copy; the owner decision of 2026-12-25 allows government publications, so the equations are used and cited, and the text, tables and figures are not republished. | Printed page 15 (file page 33), section 2.4.1: Eq. 2.13 (MSF = (M/7.5)^n; n = -2.56 and n = -3.3, read on the page image and the text layer); printed section 2.1, Eq. 2.1 (CSR with the factor 0.65). The report prints no equation for CRR against (N1)60. |
