import Foundation
import PasteportCore

/// The one thing the app remembers. The share extension is a separate program,
/// so it is kept where both can read it.
enum Settings {
    private static let key = "computer_address"
    private static var shared: UserDefaults? { UserDefaults(suiteName: "group.io.github.tonytangdev.pasteport") }

    static var computerAddress: String {
        get { shared?.string(forKey: key) ?? "" }
        set { shared?.set(newValue, forKey: key) }
    }

    static var computer: Computer { Computer(entered: computerAddress) }
}
