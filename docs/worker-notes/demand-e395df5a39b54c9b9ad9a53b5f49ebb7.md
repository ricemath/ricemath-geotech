Plan: remove matlab/build/ricemath_geotech_mex.mex from git, add *.mex patterns to .gitignore, make the build step produce it, add a gate check that fails on tracked compiled files.
- removed mex from git, gitignore, check script, gate line; next CHANGELOG and gate run
- 2026-12-26T08:36:15Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .gitignore, CHANGELOG.md, docs/worker-notes/demand-e395df5a39b54c9b9ad9a53b5f49ebb7.md, matlab/build/ricemath_geotech_mex.mex, tools/check_no_compiled_files.py, tools/gate.sh.
- 2026-12-26T08:37:16Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .gitignore, CHANGELOG.md, docs/worker-notes/demand-e395df5a39b54c9b9ad9a53b5f49ebb7.md, matlab/build/ricemath_geotech_mex.mex, tools/check_no_compiled_files.py, tools/gate.sh.
- 2026-12-26T08:38:16Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .gitignore, CHANGELOG.md, docs/worker-notes/demand-e395df5a39b54c9b9ad9a53b5f49ebb7.md, matlab/build/ricemath_geotech_mex.mex, tools/check_no_compiled_files.py, tools/gate.sh.
- gate GREEN; in-place build ok; committing
