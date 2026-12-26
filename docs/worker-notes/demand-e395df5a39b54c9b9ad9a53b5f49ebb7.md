Plan: remove matlab/build/ricemath_geotech_mex.mex from git, add *.mex patterns to .gitignore, make the build step produce it, add a gate check that fails on tracked compiled files.
- removed mex from git, gitignore, check script, gate line; next CHANGELOG and gate run
