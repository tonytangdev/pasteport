// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "PasteportKit",
    // macOS is here for the tests: they run on the computer, without a simulator.
    platforms: [.iOS(.v18), .macOS(.v15)],
    products: [.library(name: "PasteportKit", targets: ["PasteportCore", "PasteportAdapters"])],
    targets: [
        .target(name: "PasteportCore"),
        .target(name: "PasteportAdapters", dependencies: ["PasteportCore"]),
        .testTarget(name: "PasteportCoreTests", dependencies: ["PasteportCore", "PasteportAdapters"]),
    ]
)
