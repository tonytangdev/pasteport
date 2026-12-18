/// What became of something sent to the computer.
public enum Delivery: Equatable, Sendable {
    case opened
    case copied
    /// The reason is shown to the sender as it is.
    case failed(String)

    /// One line to show the person who sent it.
    public var message: String {
        switch self {
        case .opened: "Opened on your computer"
        case .copied: "Copied to your computer"
        case .failed(let reason): reason
        }
    }
}
