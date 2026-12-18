/// What became of something sent to the computer.
public enum Delivery: Equatable, Sendable {
    case opened
    case copied
    case failed(Problem)

    /// What happened, in a few words.
    public var title: String {
        switch self {
        case .opened: "Opened on your computer"
        case .copied: "Copied to your computer"
        case .failed(let problem): problem.title
        }
    }

    /// What to do about it; empty when there is nothing to do.
    public var advice: String {
        if case .failed(let problem) = self { problem.advice } else { "" }
    }

    /// Everything the person who sent it has to know, as one text.
    public var message: String { advice.isEmpty ? title : "\(title). \(advice)" }

    public var whereabouts: Whereabouts {
        switch self {
        case .opened, .copied, .failed(.unusable): .atTheComputer
        case .failed(.cutOff): .unknown
        case .failed: .here
        }
    }
}

/// Where something is that was sent.
public enum Whereabouts: Sendable {
    /// The computer has nothing of it, so it is safe to send again.
    case here
    /// It may have arrived.
    case unknown
    case atTheComputer
}

/// Why something was not opened or copied.
public enum Problem: Equatable, Sendable {
    case notPaired
    case nothingToSend
    case outOfReach
    /// What answered is not the paired computer.
    case someoneElse
    case cutOff
    /// The computer has removed this device.
    case forgotten
    case unusable
    /// The key of this device is out of reach until it has been unlocked.
    case locked

    /// Whether sending again is pointless until this device has been paired.
    public var needsPairing: Bool {
        switch self {
        case .notPaired, .someoneElse, .forgotten: true
        case .nothingToSend, .outOfReach, .cutOff, .unusable, .locked: false
        }
    }

    fileprivate var title: String {
        switch self {
        case .notPaired: "Not paired with a computer yet"
        case .nothingToSend: "Nothing to send"
        case .outOfReach: "Could not reach your computer"
        case .someoneElse: "Nothing was sent"
        case .cutOff: "The connection broke"
        case .forgotten: "Your computer no longer knows this device"
        case .unusable: "Your computer received it but could not use it"
        case .locked: "This device is still locked"
        }
    }

    fileprivate var advice: String {
        switch self {
        case .notPaired: "Open PhonePaste and pair it with your computer first"
        case .nothingToSend, .unusable: ""
        case .outOfReach: "Is PhonePaste running there, on the same Wi-Fi or with Tailscale on both?"
        case .someoneElse: "What answered is not the computer you paired with. Pair with your computer again"
        case .cutOff: "Check on your computer whether it arrived"
        case .forgotten: "Pair with it again"
        case .locked: "Unlock it once, then try again"
        }
    }
}
