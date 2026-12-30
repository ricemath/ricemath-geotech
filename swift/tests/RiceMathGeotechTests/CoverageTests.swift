import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// Each function of the header has a call in the wrapper, or a line with a reason in the tsv file.
    func testEveryFunctionOfTheHeaderIsWrappedOrExplained() throws {
        let names = try headerFunctionNames()
        XCTAssertFalse(names.isEmpty, "no function found in the header")
        let dir = repoRoot().appendingPathComponent("swift/Sources/RiceMathGeotech")
        let files = try FileManager.default.contentsOfDirectory(atPath: dir.path).filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(files.isEmpty, "no wrapper file found")
        var wrapper = ""
        for file in files {
            wrapper += try String(contentsOf: dir.appendingPathComponent(file), encoding: .utf8)
        }
        var reasons: [String: String] = [:]
        for line in try readRepoText("swift/not-in-this-package.tsv").split(separator: "\n") {
            let cells = line.split(separator: "\t", omittingEmptySubsequences: false)
            XCTAssertEqual(cells.count, 2, "bad line in not-in-this-package.tsv: \(line)")
            XCTAssertFalse(cells.last?.isEmpty ?? true, "no reason for \(cells[0])")
            reasons[String(cells[0])] = String(cells.last ?? "")
        }
        var missing: [String] = []
        for name in names where !wrapper.contains("rm_geotech_\(name)(") && reasons[name] == nil {
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no line in not-in-this-package.tsv for: \(missing)")
        let unknown = reasons.keys.filter { !names.contains($0) }.sorted()
        XCTAssertTrue(unknown.isEmpty, "not-in-this-package.tsv names a function that is not in the header: \(unknown)")
        let both = reasons.keys.filter { !$0.hasPrefix("settings_") && wrapper.contains("rm_geotech_\($0)(") }.sorted()
        XCTAssertTrue(both.isEmpty, "a function with a call and a line in the tsv file: \(both)")
        print("swift coverage: \(names.count - reasons.count) functions wrapped, \(reasons.count) with a reason")
    }
}
