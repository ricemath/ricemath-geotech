Will inspect the existing documentation runners and repository specifications.
Will add task guides and an index using documented formulas and examples.
Will extend the existing page checks to reject incorrect guide results.
Will run focused checks, formatting and clippy; the review runs the full gate.
Inspected page checks; added Rust acceptance tests before the guides and runner. Next: confirm failure, then implement.
Initial acceptance tests fail: guide runner and pages do not exist yet. Implementing generated examples and executable checks.
Generated all six examples from existing oracle tables; runner and gate part added. Running focused Rust checks.
Checking generated blocks, local links and lint; next fix any focused-test failures before broader checks.
Fixed isolated test links and support for separate Cargo dependency folders. Running all twelve guide programs next.
Rust examples pass; direct page execution exposed toolchain selection outside the checkout. Compiler now runs from the repository; examples retain isolated working folders.
Clippy passed for the workspace. Checking Python examples, page conventions, part joins and repository hygiene.
All twelve guide examples and six focused Rust tests pass. Verifying the packaged guide test skips before accessing absent tools or pages.
Final page checks pass: six guides, twelve Rust/Python examples; formatting, Ruff, Clippy and repository checks pass. Full gate is reserved for review by the task.
Packaged guide tests pass with an empty PATH and no guide folder. Removed a lint suppression; rerunning the final focused checks.
Finished: six guides and index, README link, generated examples, gate step and regression tests are complete. Twelve examples, six focused tests, package fallback, Ruff, formatting and workspace Clippy pass; full gate awaits review as instructed.
