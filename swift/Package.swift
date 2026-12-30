// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathGeotech",
    products: [
        .library(name: "RiceMathGeotech", targets: ["RiceMathGeotech"]),
        .executable(name: "RiceMathGeotechExample", targets: ["RiceMathGeotechExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathGeotech"),
        .target(name: "RiceMathGeotech", dependencies: ["CRiceMathGeotech"]),
        .executableTarget(name: "RiceMathGeotechExample", dependencies: ["RiceMathGeotech"]),
        .testTarget(
            name: "RiceMathGeotechTests",
            dependencies: ["RiceMathGeotech"],
            path: "tests/RiceMathGeotechTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
