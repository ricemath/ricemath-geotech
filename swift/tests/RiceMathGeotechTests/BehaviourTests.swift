import XCTest
import RiceMathGeotech

final class BehaviourTests: XCTestCase {
    private func kind(_ body: () throws -> Void) -> GeotechError? {
        do { try body() } catch let error as GeotechError { return error } catch { return nil }
        return nil
    }

    func testAnInvalidInputThrowsAnErrorWithKindAndArgument() {
        let error = kind { _ = try Geotech.voidRatioFromPorosity(porosity: 2.0) }
        XCTAssertEqual(error?.kind, .outOfRange)
        XCTAssertEqual(error?.argument, "porosity")
        XCTAssertEqual(kind { _ = try Geotech.voidRatioFromPorosity(porosity: Double.nan) }?.kind, .notFinite)
    }

    func testBatchErrorGivesTheIndexOfTheFirstInvalidElement() throws {
        let error = kind { _ = try Geotech.voidRatioFromPorosityBatch(porosity: [0.3, 2.0, 0.4]) }
        XCTAssertEqual(error?.badIndex, 1)
        XCTAssertEqual(try Geotech.voidRatioFromPorosityBatch(porosity: [0.25]).count, 1)
        let length = kind { _ = try Geotech.effectiveVerticalStressBatch(totalStress: [1, 2], porePressure: [1]) }
        XCTAssertEqual(length?.kind, .length)
    }

    func testResultsAreValueStructs() throws {
        let phi = 30.0 * Double.pi / 180.0
        let b = try Geotech.terzaghiBearingCapacity(
            c: 0, q: 18000, gamma: 18000, b: 2, phi: phi, shape: Geotech.shapeContinuous, localShear: false)
        XCTAssertEqual(b.qUlt, 764203.34913378233, accuracy: 1e-3)
        let f: Float = try Geotech.voidRatioFromPorosity(porosity: Float(0.25))
        XCTAssertEqual(f, Float(try Geotech.voidRatioFromPorosity(porosity: Double(Float(0.25)))))
    }

    func testUncertainResultAndCorrelation() throws {
        let exact = try Geotech.atRestCoefficientU(phi: Measured(0.5), ocr: Measured(2.0))
        XCTAssertEqual(exact.value, try Geotech.atRestCoefficient(phi: 0.5, ocr: 2.0))
        XCTAssertEqual(exact.stdDev, 0)
        XCTAssertNil(exact.warning)
        let with = try Geotech.atRestCoefficientU(phi: Measured(0.5, stdDev: 0.05), ocr: Measured(2.0))
        XCTAssertGreaterThan(with.stdDev, 0)
        let p = try Geotech.atRestCoefficientPropagate(
            values: [0.5, 2.0], stdDevs: [0.05, 0], correlation: [[1, 0], [0, 1]])
        XCTAssertEqual(p.result.stdDev, with.stdDev, accuracy: 1e-12)
        XCTAssertEqual(p.gradient.count, 2)
    }

    func testPropagateChecksLengthsAndStdDev() {
        XCTAssertEqual(kind { _ = try Geotech.atRestCoefficientPropagate(values: [0.5], stdDevs: [0]) }?.kind, .length)
        XCTAssertEqual(
            kind { _ = try Geotech.atRestCoefficientPropagate(values: [0.5, 2.0], stdDevs: [-1, 0]) }?.kind,
            .badStdDev)
        let bad = kind {
            _ = try Geotech.atRestCoefficientPropagate(
                values: [0.5, 2.0], stdDevs: [0.1, 0.1], correlation: [[1, 0.5], [0.2, 1]])
        }
        XCTAssertEqual(bad?.kind, .badCorrelation)
        XCTAssertEqual(
            kind { _ = try Geotech.atRestCoefficientPropagate(values: [0.5, 2.0], stdDevs: [0, 0], correlation: [[1]]) }?.kind,
            .length)
    }

    func testTextAndArrayArguments() throws {
        XCTAssertNotNil(kind {
            _ = try Geotech.terzaghiBearingCapacityTable(
                setKey: "no_such_set", c: 0, q: 18000, gamma: 18000, b: 2, phi: 0.5,
                shape: Geotech.shapeContinuous, localShear: false)
        })
        let slice = SlipSlice(weight: 100, width: 1, alpha: 0.4, u: 0, c: 0, phi: 0.5)
        XCTAssertGreaterThan(try Geotech.felleniusSlices(slices: [slice]), 0)
        XCTAssertEqual(kind { _ = try Geotech.felleniusSlices(slices: []) } != nil, true)
    }

    func testFourThreadsGiveTheSameResult() async throws {
        let once = try Geotech.atRestCoefficient(phi: 0.5, ocr: 2.0)
        let sums = try await withThrowingTaskGroup(of: Double.self) { group in
            for _ in 0..<4 {
                group.addTask {
                    var sum = 0.0
                    for _ in 0..<2000 { sum += try Geotech.atRestCoefficient(phi: 0.5, ocr: 2.0) }
                    return sum
                }
            }
            var all: [Double] = []
            for try await sum in group { all.append(sum) }
            return all
        }
        XCTAssertEqual(sums.count, 4)
        for sum in sums { XCTAssertEqual(sum, 2000 * once, accuracy: 1e-9) }
    }
}
