I will inspect the required project instructions and the exact base workflow.
I will make the requested shared image workflow change and changelog entry within scope.
I will update an existing workflow test only if it checks the replaced steps.
I will run focused checks and tools/gate.sh offline, then record their results.
The shared image workflow, executable setup script, Rust workflow assertions, and changelog line are now written.
Next I will run the focused Rust test, inspect the diff and run the repository gate.
The focused test and diff check pass; the full gate is progressing through its multi-language checks.
The gate has advanced through Go linting; its remaining checks are quiet, so I am polling for completion.
The first gate run found a rustfmt-only issue in the new test; I formatted that expression and will rerun the gate.
