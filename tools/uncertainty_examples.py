"""Execute every uncertainty-guide program and compare its displayed output.

The Rust-only mode is a fast repository test. The gate runs all language forms.
Compilers and interpreters must be installed; an absent tool is a failure.
"""

from __future__ import annotations

import argparse
import asyncio
import os
import re
import runpy
import shutil
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs/guide/numbers-with-an-uncertainty.md"
HELPERS = runpy.run_path(str(ROOT / "tools/document_examples.py"))
KINDS = {
    "rust",
    "python",
    "go",
    "c",
    "js",
    "perl",
    "r",
    "matlab",
    "php",
    "java",
    "kotlin",
    "swift",
    "csharp",
    "vb",
    "fortran",
    "ada",
    "cobol",
    "excel",
    "xll",
}


def examples(text: str) -> list[tuple[str, str, str]]:
    """Reject missing output, missing language coverage and unsupported fences."""
    blocks = HELPERS["FENCES"].findall(text)
    if len(blocks) != len(KINDS) * 2:
        msg = "uncertainty guide needs one program and output per language form"
        raise ValueError(msg)
    result = []
    for index in range(0, len(blocks), 2):
        kind, body = blocks[index]
        output_kind, expected = blocks[index + 1]
        if kind not in KINDS or output_kind != "output":
            msg = f"unsupported example or missing output: {kind}"
            raise ValueError(msg)
        result.append((kind, body, expected))
    if {kind for kind, _, _ in result} != KINDS:
        msg = "uncertainty guide is missing a language form"
        raise ValueError(msg)
    return result


def execute(command: list[str], env: dict[str, str], cwd: Path) -> str:
    """Use the existing bounded example runner for each build and program."""
    return asyncio.run(HELPERS["run"](command, env, cwd))


def compiled(kind: str, body: str, work: Path, env: dict[str, str]) -> str:
    """Compile the native-language programs directly against the current library."""
    static = str(Path(env["RICEMATH_GEOTECH_LIB"]).with_suffix(".a"))
    binary = work / "example"
    source = (
        work
        / {
            "c": "example.c",
            "fortran": "example.f90",
            "cobol": "example.cob",
            "ada": "example.adb",
        }[kind]
    )
    source.write_text(body, encoding="utf-8")
    common = [static, "-ldl", "-lpthread", "-lm"]
    if kind == "c":
        command = [
            "cc",
            "-std=c99",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-I",
            str(ROOT / "capi/include"),
            str(source),
            *common,
            "-o",
            str(binary),
        ]
    elif kind == "fortran":
        sources = [
            ROOT / "fortran/src" / f"ricemath_geotech{s}.f90"
            for s in ("_capi", "_core", "_functions", "")
        ]
        command = [
            "gfortran",
            "-ffree-line-length-none",
            *map(str, sources),
            str(source),
            *common,
            "-o",
            str(binary),
        ]
    elif kind == "cobol":
        wrapper = work / "wrapper.o"
        execute(
            ["cc", "-c", str(ROOT / "cobol/src/geotech_cobol.c"), "-o", str(wrapper)],
            env,
            work,
        )
        command = [
            "cobc",
            "-x",
            "-free",
            "-fstatic-call",
            "-I",
            str(ROOT / "cobol/copy"),
            str(source),
            str(wrapper),
            *common,
            "-o",
            str(binary),
        ]
    else:
        command = [
            "gnatmake",
            "-q",
            "-gnat2022",
            "-I" + str(ROOT / "ada/src"),
            str(source),
            "-o",
            str(binary),
        ]
    execute(command, env, work)
    return execute([str(binary)], env, work)


def jvm(kind: str, body: str, work: Path, env: dict[str, str]) -> str:
    """Compile the Java boundary and the guide's Java or Kotlin main program."""
    classes = work / "classes"
    classes.mkdir()
    sources = sorted((ROOT / "java/src").rglob("*.java"))
    sources += sorted((ROOT / "java/generated").rglob("*.java"))
    execute(["javac", "--release", "22", "-d", str(classes), *map(str, sources)], env, work)
    source = work / ("Example.java" if kind == "java" else "Example.kt")
    source.write_text(body, encoding="utf-8")
    classpath = str(classes)
    if kind == "java":
        execute(["javac", "-cp", classpath, "-d", classpath, str(source)], env, work)
        main = "Example"
    else:
        compiler = shutil.which("kotlinc")
        if compiler is None:
            msg = "uncertainty guide: kotlinc is required"
            raise SystemExit(msg)
        stdlib = Path(compiler).resolve().parent.parent / "lib/kotlin-stdlib.jar"
        execute(
            [
                compiler,
                "-jvm-target",
                "22",
                "-cp",
                classpath,
                "-d",
                classpath,
                str(ROOT / "kotlin/src/main/kotlin"),
                str(source),
            ],
            env,
            work,
        )
        classpath += os.pathsep + str(stdlib)
        main = "ExampleKt"
    return execute(
        [
            "java",
            "--enable-native-access=ALL-UNNAMED",
            "-Dricemath.geotech.lib=" + env["RICEMATH_GEOTECH_LIB"],
            "-cp",
            classpath,
            main,
        ],
        env,
        work,
    )


def dotnet(kind: str, body: str, work: Path, env: dict[str, str]) -> str:
    """Build a temporary console program over the existing C# package."""
    extension = "cs" if kind == "csharp" else "vb"
    project = work / f"Example.{extension}proj"
    project.write_text(
        '<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><OutputType>Exe</OutputType>'
        "<TargetFramework>net10.0</TargetFramework><ImplicitUsings>enable</ImplicitUsings>"
        "<RootNamespace></RootNamespace><NuGetAudit>false</NuGetAudit></PropertyGroup>"
        f'<ItemGroup><ProjectReference Include="{ROOT / "csharp/Ricemath.Geotech.csproj"}" />'
        "</ItemGroup></Project>",
        encoding="utf-8",
    )
    (work / f"Program.{extension}").write_text(body, encoding="utf-8")
    execute(["dotnet", "restore", str(project), "-p:RestoreSources=" + str(work)], env, work)
    execute(
        ["dotnet", "build", str(project), "--no-restore", "-o", str(work / "bin")],
        env,
        work,
    )
    return execute(["dotnet", str(work / "bin/Example.dll")], env, work)


def spreadsheet(kind: str, body: str, work: Path, env: dict[str, str]) -> str:
    """Evaluate actual Office.js functions or the XLL native core from the formulas."""
    calls = []
    for line in body.splitlines():
        match = re.fullmatch(r"=RICEMATH\.GEOTECH\.(\w+)\(([^()]*)\)", line)
        if match is None:
            msg = "invalid spreadsheet formula"
            raise ValueError(msg)
        calls.append((match[1], [float(x) for x in match[2].split(",")]))
    if kind == "excel":
        script = work / "excel.mjs"
        script.write_text(
            f'import {{functionTable}} from "{(ROOT / "excel/src/index.ts").as_uri()}";\n'
            f'import {{loadWasm}} from "{(ROOT / "excel/src/node.mjs").as_uri()}";\n'
            f"await loadWasm({str(ROOT / 'wasm/js/ricemath_geotech.wasm')!r});\n"
            "const table = functionTable();\n"
            + "".join(
                f"{{ const v = await table.{name}(...{args!r}); "
                'console.log(Array.isArray(v) ? v.map(r => r.join("\\t")).join("\\n") : v); }\n'
                for name, args in calls
            ),
            encoding="utf-8",
        )
        return execute(["node", "--no-warnings", str(script)], env, work)
    statements = [
        """{
            xarg a[] = {"""
        + ",".join("{.kind=XA_NUM,.num=" + str(x) + "}" for x in args)
        + '''};
            xret r; rt_ret_init(&r);
            const xl_udf *u = NULL;
            for (int i=0; i<xl_udf_count; ++i)
                if (!strcmp(xl_udfs[i].ws_name, "'''
        + name
        + """")) u=&xl_udfs[i];
            if (!u || u->core(a, """
        + str(len(args))
        + """, &r) != XL_OK) return 1;
            for (size_t i=0; i<r.rows*r.cols; ++i) {
                if (i) printf("\\t");
                if (!r.cells[i].is_str) printf("%.0f", r.cells[i].num);
                else if (r.cells[i].str) printf("%s", r.cells[i].str);
            }
            printf("\\n"); rt_ret_free(&r);
        }"""
        for name, args in calls
    ]
    source = work / "xll.c"
    source.write_text(
        '#include "rt.h"\n#include <stdio.h>\n#include <string.h>\n'
        "\nint main(void) {\n" + "\n".join(statements) + "\nreturn 0; }\n",
        encoding="utf-8",
    )
    binary = work / "xll"
    execute(
        [
            "cc",
            "-I",
            str(ROOT / "excel-xll/src"),
            "-I",
            str(ROOT / "capi/include"),
            str(source),
            str(ROOT / "excel-xll/src/generated.c"),
            str(ROOT / "excel-xll/src/rt.c"),
            str(ROOT / "excel-xll/src/xll.c"),
            str(Path(env["RICEMATH_GEOTECH_LIB"]).with_suffix(".a")),
            "-lm",
            "-o",
            str(binary),
        ],
        env,
        work,
    )
    return execute([str(binary)], env, work)


def interpreted(kind: str, body: str, work: Path, env: dict[str, str]) -> str:
    """Run scripting-language examples using only this checkout's packages."""
    if kind == "python":
        env = {k: v for k, v in env.items() if k != "RICEMATH_GEOTECH_LIB"}
        prefix = f"import sys\nsys.path.insert(0, {str(ROOT / 'python')!r})\n"
        return execute([sys.executable, "-I", "-c", prefix + body], env, work)
    if kind == "perl":
        return execute(["perl", "-I", str(ROOT / "perl/lib"), "-e", body], env, work)
    if kind == "php":
        source = work / "example.php"
        source.write_text(body, encoding="utf-8")
        return execute(["php", "-d", "ffi.enable=1", str(source)], env, ROOT)
    if kind == "js":
        body = body.replace('"@ricemath/geotech"', repr((ROOT / "wasm/js/index.mjs").as_uri()))
        source = work / "example.mjs"
        source.write_text(body, encoding="utf-8")
        return execute(["node", str(source)], env, work)
    if kind == "go":
        (work / "go.mod").write_text(
            "module guide\ngo 1.23\n"
            "require github.com/ricemath/ricemath-geotech/go v0.0.0\n"
            f"replace github.com/ricemath/ricemath-geotech/go => {ROOT / 'go'}\n",
            encoding="utf-8",
        )
        source = work / "main.go"
        source.write_text(body, encoding="utf-8")
        return execute(
            ["go", "run", "-mod=mod", "."],
            env | {"GOWORK": "off", "GOPROXY": "off"},
            work,
        )
    if kind == "r":
        library = work / "rlib"
        library.mkdir()
        package = work / "rpkg"
        shutil.copytree(ROOT / "r", package, ignore=shutil.ignore_patterns("*.o", "*.so"))
        renv = env | {
            "RICEMATH_CAPI_DIR": str(Path(env["RICEMATH_GEOTECH_LIB"]).parent),
            "RICEMATH_CAPI_INCLUDE": str(ROOT / "capi/include"),
            "R_LIBS": str(library),
        }
        renv.pop("RICEMATH_GEOTECH_LIB", None)
        execute(
            ["R", "CMD", "INSTALL", "--library=" + str(library), str(package)],
            renv,
            work,
        )
        command, final_env = ["Rscript", "-e", body], renv
    elif kind == "matlab":
        execute(["sh", str(ROOT / "matlab/build.sh"), str(work)], env, ROOT)
        prefix = f"addpath('{work}'); addpath('{ROOT / 'matlab'}');\n"
        command, final_env = ["octave-cli", "--no-gui", "--eval", prefix + body], env
    else:
        msg = f"no interpreter for {kind}"
        raise ValueError(msg)
    return execute(command, final_env, work)


def check(
    *,
    rust_only: bool,
    language: str | None = None,
    wrong_output: bool = False,
) -> None:
    """Run complete programs, require exact displayed output and report the count."""
    programs = examples(PAGE.read_text(encoding="utf-8"))
    env = {k: v for k, v in os.environ.items() if not k.startswith("RICEMATH_")}
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
    env["RICEMATH_GEOTECH_LIB"] = str(target / "debug/libricemath_geotech_capi.so")
    env["PERL5LIB"] = str(Path.home() / "perl5/lib/perl5")
    library = HELPERS["rust_library"]()
    dependencies = sorted({p.parent for p in target.glob("debug/**/*.rlib")})
    search = [arg for folder in dependencies for arg in ("-L", f"dependency={folder}")]
    count = 0
    with tempfile.TemporaryDirectory(prefix="geotech-uncertainty-") as raw:
        for kind, body, expected in programs:
            if (rust_only and kind != "rust") or (language is not None and kind != language):
                continue
            work = Path(raw) / kind
            work.mkdir()
            if kind == "rust":
                source = work / "example.rs"
                source.write_text(body, encoding="utf-8")
                binary = work / "example"
                execute(
                    [
                        "rustc",
                        "--edition=2024",
                        str(source),
                        "--extern",
                        f"ricemath_geotech={library}",
                        *search,
                        "-o",
                        str(binary),
                    ],
                    env,
                    ROOT,
                )
                actual = execute([str(binary)], env, work)
            elif kind in {"c", "ada", "fortran", "cobol"}:
                actual = compiled(kind, body, work, env)
            elif kind in {"java", "kotlin"}:
                actual = jvm(kind, body, work, env)
            elif kind in {"csharp", "vb"}:
                actual = dotnet(kind, body, work, env)
            elif kind in {"excel", "xll"}:
                actual = spreadsheet(kind, body, work, env)
            elif kind == "swift":
                source = work / "main.swift"
                source.write_text(body.replace("import RiceMathGeotech\n", ""), encoding="utf-8")
                binary = work / "example"
                execute(
                    [
                        "swiftc",
                        # Parse the generated wrappers once instead of once per source file.
                        "-whole-module-optimization",
                        "-Onone",
                        "-num-threads",
                        "2",
                        "-module-cache-path",
                        str(work / "module-cache"),
                        "-I",
                        str(ROOT / "swift/Sources/CRiceMathGeotech"),
                        *map(
                            str,
                            sorted((ROOT / "swift/Sources/RiceMathGeotech").glob("*.swift")),
                        ),
                        str(source),
                        "-L",
                        str(target / "debug"),
                        "-lricemath_geotech_capi",
                        "-Xlinker",
                        "-rpath",
                        "-Xlinker",
                        str(target / "debug"),
                        "-o",
                        str(binary),
                    ],
                    env,
                    work,
                )
                actual = execute([str(binary)], env, work)
            else:
                actual = interpreted(kind, body, work, env)
            displayed = ("incorrect output: " if wrong_output else "") + expected
            if actual.rstrip() != displayed.rstrip():
                msg = (
                    f"uncertainty guide: {kind} output mismatch\n"
                    f"actual: {actual!r}\nexpected: {displayed!r}"
                )
                raise SystemExit(msg)
            count += 1
            print(f"uncertainty guide: {kind} output matches", flush=True)
    print(f"uncertainty guide: {count} examples run and match")


def main() -> None:
    """Select the fast Rust check or all gate examples."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rust-only", action="store_true")
    parser.add_argument("--language", choices=sorted(KINDS))
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        try:
            check(rust_only=True, wrong_output=True)
        except SystemExit as error:
            if "output mismatch" not in str(error):
                raise
            print("uncertainty guide: wrong displayed output rejected")
            return
        msg = "uncertainty guide: wrong output was accepted"
        raise SystemExit(msg)
    check(rust_only=args.rust_only, language=args.language)


if __name__ == "__main__":
    main()
