//! Coverage of the Excel XLL add-in: each function of the C header, except the `_batch` calls,
//! must be named in `excel-xll/src/udf_list.h` or `excel-xll/src/udf_u_list.h`.
use std::collections::BTreeSet;
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

fn header_functions() -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for line in read("capi/include/ricemath_geotech.h").lines() {
        if let Some(rest) = line
            .strip_prefix("int32_t rm_geotech_")
            .or_else(|| line.strip_prefix("size_t rm_geotech_"))
        {
            if let Some(end) = rest.find('(') {
                names.insert(rest[..end].to_string());
            }
        }
    }
    names
}

fn listed_functions() -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for file in ["excel-xll/src/udf_list.h", "excel-xll/src/udf_u_list.h"] {
        for line in read(file).lines().filter(|l| l.starts_with("XLL_UDF(")) {
            // the strings of the line: worksheet name, kinds, C functions, ...
            let strings: Vec<&str> = line.split('"').skip(1).step_by(2).collect();
            for name in strings[2].split_whitespace() {
                names.insert(name.to_string());
            }
        }
    }
    names
}

#[test]
fn each_header_function_has_an_excel_xll_form() {
    let listed = listed_functions();
    let missing: Vec<String> = header_functions()
        .into_iter()
        .filter(|n| !n.ends_with("_batch") && !listed.contains(n))
        .collect();
    assert!(
        missing.is_empty(),
        "no Excel XLL form for: {}",
        missing.join(", ")
    );
}

#[test]
fn the_lists_name_only_functions_of_the_header() {
    let header = header_functions();
    let extra: Vec<String> = listed_functions()
        .into_iter()
        .filter(|n| !header.contains(n))
        .collect();
    assert!(
        extra.is_empty(),
        "not in the C header: {}",
        extra.join(", ")
    );
}
