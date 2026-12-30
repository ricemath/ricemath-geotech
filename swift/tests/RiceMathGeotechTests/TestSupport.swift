import Foundation

/// The root of the repository: this file is swift/tests/RiceMathGeotechTests/TestSupport.swift.
func repoRoot() -> URL {
    var url = URL(fileURLWithPath: #filePath)
    for _ in 0..<4 { url.deleteLastPathComponent() }
    return url
}

/// Read a text file of the repository. A missing file is an error of the test.
func readRepoText(_ path: String) throws -> String {
    try String(contentsOf: repoRoot().appendingPathComponent(path), encoding: .utf8)
}

/// The C names of the functions in the header, read when the test runs.
func headerFunctionNames() throws -> [String] {
    let header = try readRepoText("capi/include/ricemath_geotech.h")
    let regex = try NSRegularExpression(pattern: "(?m)^(?:int32_t|size_t) rm_geotech_(\\w+)\\(")
    let range = NSRange(header.startIndex..., in: header)
    return regex.matches(in: header, range: range).compactMap { match in
        Range(match.range(at: 1), in: header).map { String(header[$0]) }
    }
}
