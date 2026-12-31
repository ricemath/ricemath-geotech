# Per-language function gaps

Gap storage moved from the shared list to `tools/language_gaps/LANGUAGE.txt`.
A one-time comparison against the old list at the assigned base found 629
(language, function) pairs before and after; the sets were equal. The old list
was unchanged from the assigned base when migrated. There are 11 language files.

There are no new library signatures or numerical calculations; numerical accuracy
is unchanged. This change adds no language functions and no new gap entries.
The checker retains its coverage and exception checks, rejects legacy storage
and invalid filenames, and writes only lists whose set of functions shrinks.

`tests/language_parity.rs` checks selective updates, unchanged bytes and modification
times, sorting, empty-file deletion, refusal to restore gaps, invalid storage,
command-line behavior, and a real Git merge of independent language completions.
The merge test skips only when Git is unavailable; repository tooling tests return
when run from a packaged crate without the checker. The full gate runs at merge.
