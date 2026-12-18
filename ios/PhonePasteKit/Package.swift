// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "PhonePasteKit",
    // macOS is here for the tests: they run on the computer, without a simulator.
    platforms: [.iOS(.v18), .macOS(.v15)],
    products: [.library(name: "PhonePasteKit", targets: ["PhonePasteCore", "PhonePasteAdapters"])],
    targets: [
        .target(name: "PhonePasteCore"),
        .target(name: "PhonePasteAdapters", dependencies: ["PhonePasteCore"]),
        .testTarget(name: "PhonePasteCoreTests", dependencies: ["PhonePasteCore", "PhonePasteAdapters"]),
    ]
)
