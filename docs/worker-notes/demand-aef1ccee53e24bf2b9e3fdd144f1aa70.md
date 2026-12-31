Read the repository rules and uncertainty specification, then inventory numerical derivative users.
Replace remaining uncertainty derivatives with checkable exact formulas without changing plain functions.
Add Rust comparisons against test-only central differences and run focused tests.
The full gate is reserved for merge tests by the session instructions.
Inventory found one remaining caller, terzaghi_bearing_capacity_table_u; no generated Rust directory or generator reference exists. Added a failing regression before changing its implementation; adapting the focused runner to Rust target arguments.
Replaced the sole numerical caller with exact forward-mode derivatives and analytic table-knot detection; removed the unused module. Added central-difference comparisons using existing oracle-generated inputs. mw-test incorrectly adds pytest --collect-only to Cargo, so focused Cargo targets are running directly with offline, locked and two-job options.
Focused tests exposed two shifted oracle points that landed exactly on integer-degree knots; changed the test-only shift to one tenth degree. Existing bearing tests passed. Fixed Clippy's float-comparison finding without adding an exception.
The 40 numerical comparisons passed with maximum relative difference 2.8054654155340586e-9; plain API bit checks, property/edge/lint tests and 17 C-boundary tests passed. Added edge tests for transformed local-shear knots, smooth custom nodes and domain/calibration warnings; checking them and final lint now.
