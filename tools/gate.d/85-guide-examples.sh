# The core and C library are already built by the main gate.
step "Task guides: Rust and Python examples match their displayed results"
python3 -I tools/oracle/guide_examples.py --check
python3 -I tools/document_examples.py
