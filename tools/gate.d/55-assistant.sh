step "Assistant: descriptions, examples and word search of the Python package"
PYTHONPATH=python python3 tools/check_assistant.py pyrmathgeotech --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathgeotech
