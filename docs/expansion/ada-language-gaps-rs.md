# Ada language gaps

Added seven `Soil.<Name>_Batch` procedures with caller-owned output, scalar status and first failing
input index. Added `Settings.Get`, `Set`, `Set_Fraction`, `Set_Named`, `Validate`, `Apply_Yaml`,
`Yaml`, `Fingerprint`, `Info_Count`, `Info` and `Info_Exact`. `Settings.Default` already exists.

Replay uses `tests/data/soil.tsv` with relative tolerance 1e-12 and exact comparison with scalar bits.
YAML uses the existing `spec/config_cases.tsv` cases, with numeric comparisons at
`Long_Float'Model_Epsilon`. The Rust integration test compares canonical YAML and fingerprints exactly.
Metadata and constants are generated from the existing specification tables.

Left out: file and environment loaders, other batch functions and the two relative-density uncertain
names outside the assigned scope. The root Rust library and C header are unchanged.
