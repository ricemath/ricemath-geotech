Plan: add tools/check_pages.py (as given) and a gate step; add language line and footer to README.md, docs/pages/functions.md, new under-construction.md and each language page; add Release notes where missing; add a test in tests/.
Why: user pages need the mark, language line and footer.
- Read layout; pages already have the mark at the top. Generators only rewrite the function list between marks, so edit pages directly.
- Done: check_pages.py, gate step, pages, test tests/user_pages.rs; verified
