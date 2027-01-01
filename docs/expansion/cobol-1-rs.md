# COBOL explicit settings and batch calls

The generated COBOL page now gives complete CALL forms and storage types for the seven
batch exports, the explicit-settings functions and their measured cyclic stress ratio
wrapper, and settings fractions, named sets, validation and fingerprints. Signatures
follow the C header; measured records pass by reference through the existing C wrapper.

These are documentation additions to existing ABI calls. No numerical implementation
or measured accuracy changes. Existing COBOL invalid-input tests call every export;
the scalar replay tests read the oracle tables in tests/data/, and settings tests
exercise validation and fingerprint changes. The Rust regression checks that all 20
completed gaps have public CALL forms and existing test calls.

Other uncertain and propagated forms remain outside this task. No coverage exception
or change to the language-name checker is needed.
