# Step: the Kotlin, PHP, Swift and Visual Basic gate scripts stop when their tool is not installed.
printf '\n== %s\n' "Language gate scripts: a missing tool stops the script"
root="$(pwd)"
tools_dir="$root/target/language-gate-tools/bin"
mkdir -p "$tools_dir"
for program in bash dirname readlink; do
    ln -sf "$(command -v "$program")" "$tools_dir/$program"
done
lang_red=0
check_language_script() {
    script="$1"
    tool="$2"
    status=0
    out="$(env PATH="$tools_dir" "$tools_dir/bash" "$script" 2>&1)" || status=$?
    if [ "$status" -ne 1 ]; then
        echo "language gate: $script ends with status $status, expected 1 when $tool is missing" >&2
        lang_red=1
    fi
    if ! printf '%s\n' "$out" | grep -qxF "MISSING TOOL: $tool"; then
        echo "language gate: $script does not print MISSING TOOL: $tool" >&2
        lang_red=1
    fi
}
check_language_script kotlin/gate.sh kotlinc
check_language_script php/gate.sh php
check_language_script swift/gate.sh swift
check_language_script vb/gate.sh dotnet
for script in kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; do
    if grep -q 'S[K]IPPED' "$script"; then
        echo "language gate: $script has the word of a skipped check" >&2
        lang_red=1
    fi
done
if [ "$lang_red" -ne 0 ]; then
    exit 1
fi
echo "language gate tools: all four scripts stop on a missing tool"
