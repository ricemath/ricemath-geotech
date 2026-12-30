// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_geotech.h.
/// The kind of an error. The names are the names of the C library.
public enum GeotechErrorKind: Int32, Sendable {
    case nullPointer = 1
    case `internal` = 2
    case outOfRange = 3
    case notFinite = 4
    case badStdDev = 5
    case badCorrelation = 6
    case unavailable = 7
    case badUtf8 = 8
    case misaligned = 9
    case bufferTooSmall = 10
    case badIndex = 11
    case length = 12
    case cfgUnknownKey = 32
    case cfgUnknownSet = 33
    case cfgBadNumber = 34
    case cfgOutOfRange = 35
    case cfgNegativeStdDev = 36
    case cfgBadSyntax = 37
    case cfgTooDeep = 38
    case cfgDuplicateKey = 39
    case cfgDuplicateSection = 40
    case cfgNotSupported = 41
    /// A status that this package does not know.
    case unknown = -1

    init(status: Int32) {
        self = GeotechErrorKind(rawValue: status) ?? .unknown
    }
}
