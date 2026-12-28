// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathOptimSmall",
    products: [
        .library(name: "RiceMathOptimSmall", targets: ["RiceMathOptimSmall"]),
        .executable(name: "RiceMathOptimSmallExample", targets: ["RiceMathOptimSmallExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathOptimSmall", path: "Sources/CRiceMathOptimSmall"),
        .target(name: "RiceMathOptimSmall", dependencies: ["CRiceMathOptimSmall"]),
        .executableTarget(name: "RiceMathOptimSmallExample", dependencies: ["RiceMathOptimSmall"]),
        .testTarget(
            name: "RiceMathOptimSmallTests",
            dependencies: ["RiceMathOptimSmall"],
            path: "tests/RiceMathOptimSmallTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
