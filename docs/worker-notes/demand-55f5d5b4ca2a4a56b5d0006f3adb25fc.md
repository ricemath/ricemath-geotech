# Worker notes demand-55f5d5b4ca2a4a56b5d0006f3adb25fc
- Plan: add capi/build.rs (SONAME / install_name link args), a Linux test in capi/tests/ (readelf + relocated link), workflow steps in c-release.yml, doc line in docs/pages/ and CHANGELOG.d line.
- Then run tools/gate.sh; commit; stop.
- Workflow steps added (name check + relocated run); docs/sources/ci copy is the roots workflow, left unchanged (read-only pinned copy). tools/c_package_files.py absent.
- Test soname passes; running gate.
