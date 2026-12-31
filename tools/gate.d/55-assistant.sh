step "Assistant: descriptions, examples and word search of the Python package"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
PYTHONPATH=python python3 tools/check_assistant.py pyrmathgeotech --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathgeotech
