import AppIntents

/// Opens the app, which asks the computer as soon as it is in front. Only there
/// does iOS let it fill the clipboard. The control and the app both need this
/// file, or the control opens nothing.
struct GetFromComputer: AppIntent {
    static let title: LocalizedStringResource = "Get from computer"
    static let description = IntentDescription("Copies what your computer sent to this device.")
    static let openAppWhenRun = true

    func perform() async throws -> some IntentResult { .result() }
}
