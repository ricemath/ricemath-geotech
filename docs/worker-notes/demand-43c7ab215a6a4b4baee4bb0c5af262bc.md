start: plan = read AGENTS/soil.rs patterns, read UFC pp325-334 text, write src/bearing.rs + oracle + tests + docs.
read UFC text pp325-334; next view Table 5-8 image, write src/bearing.rs
- 2026-12-25T20:47:43Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-43c7ab215a6a4b4baee4bb0c5af262bc.md.
design: AD dual-number eval in src/bearing.rs; settings local_shear_fraction + set ufc_table_5_2 (Terzaghi Ng col). checking Fig 5-5 for Vesic Ng
- 2026-12-25T20:49:43Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-43c7ab215a6a4b4baee4bb0c5af262bc.md.
Fig 5-5 prints no Vesic Ng -> no Vesic set (gap). Writing settings+table via script then bearing.rs
- 2026-12-25T20:51:14Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/worker-notes/demand-43c7ab215a6a4b4baee4bb0c5af262bc.md, spec/calibrations/shipped.tsv, spec/settings.tsv, src/lib.rs, src/settings.rs, tests/settings_data.rs.
settings.rs/shipped.tsv/settings.tsv done; writing src/bearing.rs now
bearing.rs written (turn ~30); fixing compile errors
oracle+tests/data/bearing.tsv done; writing tests/bearing.rs then gate
bearing tests pass (11). Now gate, spec yaml, docs, PROVENANCE fix
docs, yaml, provenance, changelog done; final gate run
final: gate green; committing. Open gaps listed in docs/expansion note
