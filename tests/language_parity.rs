//! Regression tests for the per-language gap lists.

use std::process::Command;

fn python_test(body: &str) -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_language_functions.py").is_file() {
        return Ok(()); // Repository tooling is absent from an unpacked crate.
    }
    let setup = r"
import importlib.util
import pathlib
import subprocess
import sys
import tempfile

spec = importlib.util.spec_from_file_location('language_check', 'tools/check_language_functions.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
function, other = module.functions(module.ROOT)[:2]
head = '# Functions of the C header that this language does not have yet. Write them; add no line.\n'
";
    let output = Command::new("python3")
        .args(["-I", "-c", &format!("{setup}\n{body}")])
        .current_dir(root)
        .output()?;
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}

#[test]
fn gap_files_preserve_other_languages_and_never_add_lines()
-> Result<(), Box<dyn core::error::Error>> {
    // Given two languages missing the same function, when one implements it, then only its file changes.
    python_test(
        r"
with tempfile.TemporaryDirectory() as temporary:
    path = pathlib.Path(temporary) / 'tools/language_gaps'
    original = {('java', function), ('java', other), ('go', function)}
    module.write_gaps(path, original, [])
    assert sorted(p.name for p in path.iterdir()) == ['go.txt', 'java.txt']
    assert module.read_gaps(path) == original
    for language in ('java', 'go'):
        expected = sorted(name for lang, name in original if lang == language)
        assert (path / (language + '.txt')).read_text() == head + ''.join(n + '\n' for n in expected)
    untouched = path / 'go.txt'
    before = (untouched.read_bytes(), untouched.stat().st_mtime_ns)
    lost = original - {('java', function)}
    assert module.check(lost, [], original) == [f'java: {function} is there: run --write']
    module.write_gaps(path, lost, [])
    assert (untouched.read_bytes(), untouched.stat().st_mtime_ns) == before
    assert (path / 'java.txt').read_text() == head + other + '\n'
    snapshots = {p: (p.read_bytes(), p.stat().st_mtime_ns) for p in path.iterdir()}
    module.write_gaps(path, original | {('go', other), ('ada', function)}, [])
    assert module.read_gaps(path) == lost
    assert {p: (p.read_bytes(), p.stat().st_mtime_ns) for p in path.iterdir()} == snapshots
    assert f'java: {function} is absent' in module.check(original, [], module.read_gaps(path))
    module.write_gaps(path, {('go', function)}, [])
    assert not (path / 'java.txt').exists()
    assert (untouched.read_bytes(), untouched.stat().st_mtime_ns) == before
    module.write_gaps(path, set(), [])
    assert not list(path.iterdir())
    (path / 'java.txt').write_text(head)
    module.write_gaps(path, set(), [])
    assert not list(path.iterdir())
    module.write_gaps(path, original, [])
    assert not list(path.iterdir())
",
    )
}

#[test]
fn gap_files_reject_unknown_names_and_legacy_storage() -> Result<(), Box<dyn core::error::Error>> {
    // Given invalid gap storage, when read or written, then validation fails before any mutation.
    python_test(
        r"
with tempfile.TemporaryDirectory() as temporary:
    path = pathlib.Path(temporary) / 'tools/language_gaps'
    path.mkdir(parents=True)
    for filename, content in [('unknown.txt', function), ('java.csv', function),
                              ('java.txt', function + '\n' + function),
                              ('go.txt', function + ': java')]:
        bad = path / filename
        bad.write_text(content + '\n')
        for operation in (lambda: module.read_gaps(path),
                          lambda: module.write_gaps(path, set(), [])):
            try:
                operation()
            except ValueError as error:
                assert filename in str(error)
            else:
                raise AssertionError('invalid gap storage accepted: ' + filename)
        assert bad.read_text() == content + '\n'
        bad.unlink()
    legacy = path.with_suffix('.txt')
    legacy.write_text(function + ': java\n')
    for operation in (lambda: module.read_gaps(path),
                      lambda: module.write_gaps(path, set(), [])):
        try:
            operation()
        except ValueError as error:
            assert 'git rm tools/language_gaps.txt' in str(error)
            assert 'python3 -I tools/check_language_functions.py --write' in str(error)
        else:
            raise AssertionError('legacy gap storage accepted')
    assert legacy.exists()
",
    )
}

#[test]
fn language_gap_cli_keeps_coverage_checks_strict() -> Result<(), Box<dyn core::error::Error>> {
    // Given a gap that sources now implement, when --write runs, then stale gaps disappear only there.
    python_test(
        r"
import shutil
with tempfile.TemporaryDirectory() as temporary:
    root = pathlib.Path(temporary)
    (root / 'tools').mkdir()
    shutil.copyfile(module.ROOT / 'tools/check_language_functions.py',
                    root / 'tools/check_language_functions.py')
    include = root / 'capi/include'
    include.mkdir(parents=True)
    (include / 'ricemath_geotech.h').write_text(f'double rm_geotech_{function}(void);\n')
    for language in ('go', 'java'):
        (root / language).mkdir()
    command = [sys.executable, '-I', str(root / 'tools/check_language_functions.py')]
    def run(*args):
        return subprocess.run(command + list(args), capture_output=True, text=True, check=False)
    assert run('--write').returncode == 0
    go = root / 'tools/language_gaps/go.txt'
    before = (go.read_bytes(), go.stat().st_mtime_ns)
    (root / 'java/Functions.java').write_text(function)
    result = run()
    assert result.returncode != 0 and f'java: {function} is there: run --write' in result.stderr
    assert run('--write').returncode == 0
    assert not (root / 'tools/language_gaps/java.txt').exists()
    assert (go.read_bytes(), go.stat().st_mtime_ns) == before
    (root / 'java/Functions.java').write_text('')
    result = run('--write')
    assert result.returncode != 0 and f'java: {function} is absent' in result.stderr
    assert (go.read_bytes(), go.stat().st_mtime_ns) == before
    (root / 'tools/language_gaps/unknown.txt').write_text(function)
    assert run().returncode != 0
",
    )
}

#[test]
fn different_language_completions_merge_without_conflict() -> Result<(), Box<dyn core::error::Error>>
{
    // Given two language completions of one function, when their commits merge, then both gaps vanish.
    python_test(
        r"
import os
import shutil
if shutil.which('git') is None:
    print('git absent: skip merge regression')
    sys.exit(0)
with tempfile.TemporaryDirectory() as temporary:
    root = pathlib.Path(temporary)
    path = root / 'tools/language_gaps'
    initial = {(language, name) for language in ('java', 'go') for name in (function, other)}
    module.write_gaps(path, initial, [])
    environment = {key: value for key, value in os.environ.items() if not key.startswith('GIT_')}
    environment.update(GIT_CONFIG_NOSYSTEM='1', GIT_CONFIG_GLOBAL=os.devnull,
                       GIT_AUTHOR_NAME='Test', GIT_COMMITTER_NAME='Test',
                       GIT_AUTHOR_EMAIL='test@example.invalid', GIT_COMMITTER_EMAIL='test@example.invalid')
    def git(*args):
        return subprocess.run(['git', '-c', 'core.hooksPath=' + os.devnull,
                               '-c', 'commit.gpgSign=false', *args], cwd=root,
                              env=environment, capture_output=True, text=True, check=True)
    git('init', '--initial-branch=initial')
    git('add', 'tools')
    git('commit', '-m', 'Initial gaps')
    git('checkout', '-b', 'first')
    module.write_gaps(path, initial - {('java', function)}, [])
    git('add', 'tools')
    git('commit', '-m', 'Complete Java function')
    git('checkout', '-b', 'second', 'initial')
    module.write_gaps(path, initial - {('go', function)}, [])
    git('add', 'tools')
    git('commit', '-m', 'Complete Go function')
    git('merge', '--no-edit', 'first')
    assert module.read_gaps(path) == initial - {('java', function), ('go', function)}
    assert not git('status', '--porcelain').stdout
",
    )
}
