I will inspect the repository rules and the uncertainty guide checks named by the task.
I will reproduce the failures with focused tests and fix their cause within the task scope.
I will preserve the existing notice packaging work and avoid changing public mathematics.
I will run focused validation only; the factory owns the full gate run.
The reported output shows successful checks through Kotlin followed by the shared 30-second timeout; I am checking the next language (Swift) and the existing Rust guide regressions.
The oracle example check passes. mw-test cannot run Rust here: it injects --collect-only into cargo test. I am using focused cargo tests and building the prerequisite core/C library offline.
Added a focused Rust regression for a single Swift frontend and two backend threads. The local Swift launcher fails before compilation with a bwrap mount error; checking compiler invocation independently avoids depending on that launcher.
The new Swift invocation regression failed before the fix and passes after adding whole-module compilation with optimization disabled and two backend threads. Existing guide and notice Rust checks pass so far; the full focused run and packaging comparison are next.
All eight focused Rust tests pass, including no_std; lint and generated oracle checks pass. Wheel licence contents and go/NOTICE match the root files. Retrying the actual Swift guide succeeds within the unchanged 30-second bound; checking all guide languages next.
The all-language guide run matches Rust, Python, Go and C, then stops because this checkout has no built wasm/js/ricemath_geotech.wasm. Swift passes separately. This is a missing build prerequisite, not an example mismatch; the factory full gate builds package artifacts.
Finished: Swift uses one frontend with two backend threads; its real guide example passes under the original timeout. All eight focused Rust tests, oracle freshness, notice packaging, lint, formatting and whitespace checks pass. Full cross-language validation remains with merge tests because the local bundled WebAssembly artifact is absent.
