import Foundation
import XCTest
@testable import RiceMathGeotech

final class ReplayTests: XCTestCase {
    private func close(_ got: Double, _ want: Double) -> Bool {
        got == want || abs(got - want) <= 1e-9 * max(abs(want), 1e-300)
    }

    /// Replay tests/data/*.tsv like java/tests/ReplayTest.java: the same rows and the same tolerance.
    func testReplayOfTheReferenceData() throws {
        let dir = repoRoot().appendingPathComponent("tests/data")
        let files = try FileManager.default.contentsOfDirectory(atPath: dir.path)
            .filter { $0.hasSuffix(".tsv") }.sorted()
        XCTAssertFalse(files.isEmpty, "no data file in tests/data")
        var compared = 0
        var floatCompared = 0
        var seen = Set<String>()
        for file in files {
            let text = try String(contentsOf: dir.appendingPathComponent(file), encoding: .utf8)
            for line in text.split(separator: "\n", omittingEmptySubsequences: true) {
                let cells = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
                guard cells.count >= 3, cells[0] != "name", let want = Double(cells[2]) else { continue }
                let inputs = cells[1].split(separator: ";").compactMap { Double($0) }
                guard inputs.count == cells[1].split(separator: ";").count else { continue }
                guard let row = replayTable[cells[0]], row.count == inputs.count, !want.isNaN else { continue }
                let got = try row.double(inputs)
                XCTAssertTrue(close(got, want), "\(file) \(cells[0]) \(cells[1]): \(got) vs \(want)")
                compared += 1
                seen.insert(cells[0])
                // The Float form rounds the inputs to Float, computes in Double and rounds the result.
                let rounded = inputs.map { Double(Float($0)) }
                let wantFloat = Float(try row.double(rounded))
                XCTAssertEqual(Float(try row.float(inputs)), wantFloat, "\(file) \(cells[0]) \(cells[1]) in Float")
                floatCompared += 1
            }
        }
        XCTAssertGreaterThanOrEqual(compared, 50, "only \(compared) reference rows compared")
        let none = try headerFunctionNames().filter { !seen.contains($0) && !$0.hasPrefix("settings_") }
        print("swift replay: \(compared) rows in Double, \(floatCompared) rows in Float")
        print("swift replay: no replay data for \(none.count) functions (the data files have no row for them): "
            + none.joined(separator: ", "))
    }
}
