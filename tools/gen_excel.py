"""Write excel/generated/ from capi/include/ricemath_geotech.h.

The header is read with the reader of tools/gen_wasm_js.py (one parser of the header, no second one).
Output: the function list of excel/README.md, excel/generated/table.ts (the function table), excel/generated/functions.json (the Office.js
custom function metadata) and excel/generated/manifest.xml (the add-in manifest).

Usage: gen_excel.py [--check]   (--check fails when a committed file differs)
"""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_wasm_js as w  # the reader of the header

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "excel" / "generated"
NAMESPACE = "RICEMATH.GEOTECH"
SUFFIX = {"plain": "", "with": "", "u": "_U", "propagate": "_PROPAGATE", "batch": "_BATCH"}
SETTINGS_ARG = {"name": "settings", "type": "settings", "optional": True,
                "doc": "Optional. Text of a settings file, or a range of key, value and standard deviation."}
# The settings functions are written by hand in excel/src/settings.ts; their metadata is here.
SETTINGS_FUNCTIONS = [
    ("SETTINGS_DEFAULT", [], "The settings of the library as config text (YAML), without a default of the workbook."),
    ("SETTINGS_YAML", [SETTINGS_ARG], "The settings in use as config text (YAML)."),
    ("SETTINGS_FROM_FILE", [{"name": "file_text", "type": "string", "optional": False,
                             "doc": "The text of a settings file (YAML)."}],
     "The settings after the text of a settings file, as config text (YAML)."),
    ("SETTINGS_FROM_ENV", [{"name": "env_text", "type": "string", "optional": False,
                            "doc": "Lines NAME=value of the variables RICEMATH_GEOTECH_*."}],
     "The settings after the variables RICEMATH_GEOTECH_*, as config text (YAML)."),
    ("SETTINGS_SET_DEFAULT", [SETTINGS_ARG],
     "Use these settings for each later call that has no settings argument. Empty: back to the library defaults."),
    ("SETTINGS_DESCRIBE", [SETTINGS_ARG],
     "One row for each key: key, value, standard deviation and source."),

    ("SETTINGS_APPLY_YAML", [SETTINGS_ARG | {"optional": False},
                              {"name": "text", "type": "string", "optional": False}],
     "Apply YAML text to the supplied settings; return the resulting settings text."),
    ("SETTINGS_FINGERPRINT", [SETTINGS_ARG], "The 64-bit settings fingerprint as hexadecimal text, without rounding."),
    ("SETTINGS_GET", [SETTINGS_ARG | {"optional": False},
                      {"name": "key", "type": "string", "optional": False}],
     "One row: value and standard deviation of a numeric key."),
    ("SETTINGS_SET", [SETTINGS_ARG | {"optional": False},
                      {"name": "key", "type": "string", "optional": False},
                      {"name": "value", "type": "number", "optional": False},
                      {"name": "std_dev", "type": "number", "optional": True}],
     "Set a numeric key and return settings text; omitted standard deviation means zero."),
    ("SETTINGS_SET_FRACTION", [SETTINGS_ARG | {"optional": False},
                               {"name": "key", "type": "string", "optional": False},
                               {"name": "numerator", "type": "number", "optional": False},
                               {"name": "denominator", "type": "number", "optional": False}],
     "Set an exact fraction and return settings text; integer magnitudes are at most 2^53 and the denominator is positive."),
    ("SETTINGS_SET_NAMED", [SETTINGS_ARG | {"optional": False},
                            {"name": "key", "type": "string", "optional": False},
                            {"name": "set_key", "type": "string", "optional": False}],
     "Select a named set and return settings text."),
    ("SETTINGS_VALIDATE", [SETTINGS_ARG], "Return valid when the settings pass validation; otherwise return a cell error."),
    ("SETTINGS_INFO_COUNT", [], "The number of settings description entries."),
    ("SETTINGS_INFO", [{"name": "index", "type": "number", "optional": False}],
     "A zero-based settings description entry: header row then key, unit, citation, locator, text and exact flag."),
]


def user_params(form):
    return [(n, k) for n, k in form["params"] if k not in ("S", "oX", "oB", "TL", "L") and not k.startswith("o")]


def arg_for(name, kind, structs):
    if kind == "m":
        return {"name": name, "type": "number", "optional": False, "measured": True}
    if kind in ("d", "i"):
        return {"name": name, "type": "number", "optional": False}
    if kind == "T":
        return {"name": name, "type": "string", "optional": False}
    if kind in ("D", "P"):
        return {"name": name, "type": "numbers", "optional": False}
    if kind == "PC":
        return {"name": name, "type": "numbers", "optional": True}
    if kind.startswith("A:"):
        fields = [f["name"] for f in structs[kind[2:]]["fields"]]
        return {"name": name, "type": "records", "fields": fields, "optional": False}
    raise SystemExit(f"gen_excel: no Excel type for kind {kind} of {name}")


def result_type(form):
    kinds = [k for _, k in form["params"] if k.startswith("o")]
    if "oU" in kinds:
        return "uncertain"
    if "od" in kinds:
        return "number"
    if "oD" in kinds:
        return "column"
    if any(k.startswith("oA:") for k in kinds):
        return "table"
    if any(k.startswith("o:") for k in kinds):
        return "record"
    raise SystemExit(f"gen_excel: no result type for {form['c']}")


def build_defs(table, structs):
    defs = []
    for js, entry in sorted(table.items()):
        forms = entry["forms"]
        for form_name in ("plain", "with", "u", "propagate", "batch"):
            if form_name not in forms or (form_name == "with" and "plain" in forms):
                continue
            form = forms[form_name]
            has_settings = form_name == "with" or any(k == "S" for _, k in form["params"]) or (
                form_name == "plain" and "with" in forms)
            args = [arg_for(n, k, structs) for n, k in user_params(form)]
            if form_name == "u":
                args = (args + [{"name": a["name"] + "_std_dev", "type": "number", "optional": False,
                                 "sdOf": a["name"], "doc": "Standard deviation of " + a["name"] + "."}
                                for a in args if a.get("measured")])
            if has_settings:
                args.append(SETTINGS_ARG.copy())
            defs.append({"id": entry["stem"].upper() + SUFFIX[form_name], "wasm": js,
                         "form": "plain" if form_name == "with" else form_name,
                         "doc": entry["doc"], "args": args, "result": result_type(form),
                         "n": entry.get("n", 0)})
    ids = [d["id"] for d in defs]
    if len(ids) != len(set(ids)):
        raise SystemExit("gen_excel: two functions have the same Excel name")
    return defs


def meta(defs):
    out = [meta_one(d["id"], d["doc"], d["args"], d["result"]) for d in defs]
    for fid, args, doc in SETTINGS_FUNCTIONS:
        out.append(meta_one(fid, doc, args, "table" if fid in ("SETTINGS_DESCRIBE", "SETTINGS_GET", "SETTINGS_INFO") else
                            "number" if fid == "SETTINGS_INFO_COUNT" else "string"))
    return out


def meta_one(fid, doc, args, result):
    params = []
    for a in args:
        p = {"name": a["name"], "description": a.get("doc") or a["name"],
             "dimensionality": "matrix" if a["type"] in ("numbers", "records", "settings") else "scalar"}
        if a["type"] in ("number", "string"):
            p["type"] = a["type"]
        if a["optional"]:
            p["optional"] = True
        params.append(p)
    return {"id": fid, "name": fid,
            "description": doc or fid.lower().replace("_", " "),
            "parameters": params,
            "result": {"dimensionality": "scalar" if result in ("number", "string") else "matrix"},
            "options": {"requiresAddress": False, "stream": False, "cancelable": False}}


def table_ts(defs):
    lines = ["// Generated by tools/gen_excel.py from capi/include/ricemath_geotech.h. Do not edit.",
             'import type { FunctionDef } from "../src/types.ts";',
             "export const FUNCTIONS: FunctionDef[] = ["]
    for d in defs:
        lines.append("  " + json.dumps({k: d[k] for k in ("id", "wasm", "form", "args", "result", "n")},
                                        separators=(",", ":")) + ",")
    lines.append("];")
    return "\n".join(lines) + "\n"


MANIFEST = """<?xml version="1.0" encoding="UTF-8"?>
<!-- Generated by tools/gen_excel.py. Do not edit. -->
<OfficeApp xmlns="http://schemas.microsoft.com/office/appforoffice/1.1"
           xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
           xmlns:bt="http://schemas.microsoft.com/office/officeappbasictypes/1.0"
           xmlns:ov="http://schemas.microsoft.com/office/taskpaneappversionoverrides"
           xsi:type="TaskPaneApp">
  <Id>5f0d2c1e-6a41-4c52-9d0e-3b7a7c1e4a10</Id>
  <Version>0.1.0.0</Version>
  <ProviderName>ricemath</ProviderName>
  <DefaultLocale>en-US</DefaultLocale>
  <DisplayName DefaultValue="ricemath geotech"/>
  <Description DefaultValue="Formulas of soil mechanics as Excel functions in the namespace RICEMATH.GEOTECH."/>
  <Hosts><Host Name="Workbook"/></Hosts>
  <DefaultSettings><SourceLocation DefaultValue="https://localhost:3000/taskpane.html"/></DefaultSettings>
  <Permissions>ReadWriteDocument</Permissions>
  <VersionOverrides xmlns="http://schemas.microsoft.com/office/taskpaneappversionoverrides" xsi:type="VersionOverridesV1_0">
    <Hosts>
      <Host xsi:type="Workbook">
        <AllFormFactors>
          <ExtensionPoint xsi:type="CustomFunctions">
            <Script><SourceLocation resid="Functions.Script.Url"/></Script>
            <Page><SourceLocation resid="Functions.Page.Url"/></Page>
            <Metadata><SourceLocation resid="Functions.Metadata.Url"/></Metadata>
            <Namespace resid="Functions.Namespace"/>
          </ExtensionPoint>
        </AllFormFactors>
      </Host>
    </Hosts>
    <Resources>
      <bt:Urls>
        <bt:Url id="Functions.Script.Url" DefaultValue="https://localhost:3000/functions.js"/>
        <bt:Url id="Functions.Metadata.Url" DefaultValue="https://localhost:3000/functions.json"/>
        <bt:Url id="Functions.Page.Url" DefaultValue="https://localhost:3000/functions.html"/>
      </bt:Urls>
      <bt:ShortStrings>
        <bt:String id="Functions.Namespace" DefaultValue="RICEMATH.GEOTECH"/>
      </bt:ShortStrings>
    </Resources>
  </VersionOverrides>
</OfficeApp>
"""


README = ROOT / "excel" / "README.md"
START, END = "<!-- functions -->", "<!-- /functions -->"
RESULT = {"number": "one number", "column": "a column of numbers", "record": "two rows: names, values",
          "table": "a header row and one row for each record",
          "uncertain": "one row: value, std_dev, note (a propagate row adds the gradient)"}


def units_of(stem):
    path = ROOT / "spec" / "functions" / f"{stem}.yaml"
    if path.is_file():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.startswith("units:"):
                return line[len("units:"):].strip().strip('"')
    return "-"


def readme_block(defs, table):
    stems = {d["wasm"]: table[d["wasm"]]["stem"] for d in defs}
    rows = ["| Excel function | Inputs | Units of the result | Result |", "| --- | --- | --- | --- |"]
    for d in defs:
        args = ", ".join(a["name"] + ("?" if a["optional"] else "") for a in d["args"])
        doc = d["doc"].replace("|", "/")
        units = units_of(stems[d["wasm"]])
        rows.append(f"| `{NAMESPACE}.{d['id']}` | {args or '-'} | {units if units != '-' else doc} | {RESULT[d['result']]} |")
    rows.append("")
    for fid, args, doc in SETTINGS_FUNCTIONS:
        rows.append(f"- `{NAMESPACE}.{fid}({', '.join(a['name'] for a in args)})`: {doc}")
    return "\n".join(rows)


def render_readme(defs, table):
    text = README.read_text(encoding="utf-8")
    a, b = text.index(START) + len(START), text.index(END)
    return text[:a] + "\n" + readme_block(defs, table) + "\n" + text[b:]


def main():
    text = w.HEADER.read_text()
    structs = w.parse_structs(text)
    funcs, docs = w.read_funcs(text)
    table = w.build_table(funcs, docs, w.group_names(funcs))
    defs = build_defs(table, structs)
    functions_json = json.dumps({"allowCustomDataForDataTypeAny": False, "functions": meta(defs)},
                                indent=1, sort_keys=True) + "\n"
    outputs = {OUT / "table.ts": table_ts(defs), OUT / "functions.json": functions_json,
               OUT / "manifest.xml": MANIFEST}
    if README.exists():
        outputs[README] = render_readme(defs, table)
    if "--check" in sys.argv:
        bad = [p.name for p, t in outputs.items() if not p.exists() or p.read_text() != t]
        if bad:
            sys.exit("gen_excel: committed file differs: " + ", ".join(bad))
        return
    OUT.mkdir(parents=True, exist_ok=True)
    for p, t in outputs.items():
        p.write_text(t)


if __name__ == "__main__":
    main()
