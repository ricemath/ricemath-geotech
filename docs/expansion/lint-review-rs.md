# Lint cleanup review

No public signature was added or changed. The inherited cleanup removes 50 lint exceptions: the baseline falls from 166 to 116, with no per-file increase.

The lint checker uses the repository's existing parts join to apply overrides and removals. Its Rust regression proves that valid parts pass and an incorrect count fails. The test completes in less than one second.

Generated Python, JavaScript, Excel, Java, Perl, Fortran, MATLAB, COBOL, Kotlin, PHP and Swift documentation was refreshed through its generators after C header documentation changed. The shared baseline frame was restored; its reductions belong to the task's own part.

The plain API fixture test checks unchanged result bits. No numerical formula or calibration was changed in this review. Remaining lint exceptions are outside this bounded cleanup and retain their existing reasons in the source; the joined baseline identifies their files.

Validation: the full `tools/gate.sh` exited 0 and ended with `GATE GREEN`. Native grep, sed and find were used because the session wrappers shorten pipeline data. Rust fmt, clippy, workspace tests, package tests and the baseline regression all passed.
