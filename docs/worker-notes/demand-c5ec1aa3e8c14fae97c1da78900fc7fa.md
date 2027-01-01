Check Java and WASM settings APIs against the four reported gaps.
Document existing alternate names or implement missing bindings with focused replay tests.
Regenerate language gaps and run focused checks; the launcher runs the whole gate.
Confirmed all four reported APIs need bindings; Java metadata already exists outside task gaps. Preparing fraction setters and WASM metadata with replay tests.
Added fraction fixture replay and metadata specification checks. First focused Node run failed because the WASM artifact is absent; building offline artifacts next.
Implemented all four bindings and generated TypeScript declarations. Fraction setters delegate validation to C; WASM rejects lossy integer conversions before calls.
Focused WASM API test now passes: generated fraction bits, metadata fields, invalid inputs, and released settings. Gap checker passes with all four entries removed; checking Java and generators next.
Java settings, replay, coverage, errors, uncertainty, threads, and example tests pass; strict compilation, javadoc, TypeScript, generator checks, and lint pass. Added failure atomicity and repeated metadata memory checks.
