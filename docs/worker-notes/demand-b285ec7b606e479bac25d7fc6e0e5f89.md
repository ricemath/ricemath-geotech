I will inspect the repository rules and the uncertainty guide checks named by the task.
I will reproduce the failures with focused tests and fix their cause within the task scope.
I will preserve the existing notice packaging work and avoid changing public mathematics.
I will run focused validation only; the factory owns the full gate run.
The reported output shows successful checks through Kotlin followed by the shared 30-second timeout; I am checking the next language (Swift) and the existing Rust guide regressions.
The oracle example check passes. mw-test cannot run Rust here: it injects --collect-only into cargo test. I am using focused cargo tests and building the prerequisite core/C library offline.
Added a focused Rust regression for a single Swift frontend and two backend threads. The local Swift launcher fails before compilation with a bwrap mount error; checking compiler invocation independently avoids depending on that launcher.
