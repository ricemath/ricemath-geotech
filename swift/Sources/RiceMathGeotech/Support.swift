import CRiceMathGeotech

/// A measured number: a value and its standard deviation. A standard deviation of 0 means an exact number.
public struct Measured: Sendable, Equatable {
    /// The value.
    public var value: Double
    /// The standard deviation, in the unit of the value.
    public var stdDev: Double

    /// Make a measured number.
    public init(_ value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_geotech_measured { rm_geotech_measured(value: value, std_dev: stdDev) }
}

/// The kind of a warning of an uncertain result.
public enum WarningKind: Int32, Sendable {
    /// An input is near the limit of its range.
    case nearLimit = 1
    /// An input is outside the range of the calibration.
    case outsideCalibration = 2
}

/// A warning: its kind and the name of the input that causes it.
public struct Warning: Sendable, Equatable {
    /// The kind of the warning.
    public var kind: WarningKind
    /// The name of the input.
    public var input: String
}

/// A result with a standard deviation.
public struct Uncertain: Sendable, Equatable {
    /// The value.
    public var value: Double
    /// The standard deviation, in the unit of the value.
    public var stdDev: Double
    /// The warning, or nil when there is none.
    public var warning: Warning?

    init(_ c: rm_geotech_uncertain) {
        value = c.value
        stdDev = c.std_dev
        if let kind = WarningKind(rawValue: c.warning_kind) {
            warning = Warning(kind: kind, input: Support.text(c.warning_input))
        } else {
            warning = nil
        }
    }
}

/// A result with a standard deviation, and the derivative of the result with respect to each input.
public struct Propagated: Sendable, Equatable {
    /// The result.
    public var result: Uncertain
    /// The derivative of the value with respect to each input.
    public var gradient: [Double]
}

/// An error of the library.
public struct GeotechError: Error, Sendable, Equatable {
    /// The kind of the error.
    public var kind: GeotechErrorKind
    /// The name of the invalid argument.
    public var argument: String
    /// A short text with the reason.
    public var reason: String
    /// The line of a settings text, or 0.
    public var line: Int
    /// The start of the fault in the settings text.
    public var start: Int
    /// The end of the fault in the settings text.
    public var end: Int
    /// The index of the first invalid element of a batch call, or nil.
    public var badIndex: Int?
}

/// The default settings of the library, read only.
struct DefaultSettings: @unchecked Sendable {
    let pointer: UnsafeRawPointer

    static let shared: DefaultSettings = {
        let memory = UnsafeMutableRawPointer.allocate(
            byteCount: rm_geotech_settings_size(), alignment: rm_geotech_settings_align())
        var detail = rm_geotech_detail()
        let status = rm_geotech_settings_default(memory, &detail)
        precondition(status == 0, "the default settings of the C library are not valid")
        return DefaultSettings(pointer: UnsafeRawPointer(memory))
    }()
}

enum Support {
    static func text<T>(_ field: T) -> String {
        withUnsafeBytes(of: field) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
    }

    static func lengthError(_ names: String, _ reason: String) -> GeotechError {
        GeotechError(kind: .length, argument: names, reason: reason, line: 0, start: 0, end: 0, badIndex: nil)
    }

    static func check(_ status: Int32, _ detail: rm_geotech_detail, badIndex: Int? = nil) throws {
        if status == 0 { return }
        throw GeotechError(
            kind: GeotechErrorKind(status: status),
            argument: text(detail.argument), reason: text(detail.reason),
            line: Int(detail.line), start: Int(detail.start), end: Int(detail.end),
            badIndex: badIndex)
    }

    static func sameLength(_ names: String, _ counts: [Int]) throws {
        if Set(counts).count > 1 {
            throw lengthError(names, "the arrays have different lengths")
        }
    }

    static func expectCount(_ names: String, _ count: Int, _ expected: Int) throws {
        if count != expected {
            throw lengthError(names, "expected \(expected) numbers")
        }
    }

    static func flatten(_ matrix: [[Double]]?, _ size: Int) throws -> [Double]? {
        guard let matrix else { return nil }
        try expectCount("correlation", matrix.count, size)
        for row in matrix { try expectCount("correlation", row.count, size) }
        return matrix.flatMap { $0 }
    }
}
