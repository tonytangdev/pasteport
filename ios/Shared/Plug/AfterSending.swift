import PhonePasteCore

// How the blocks sit once something was sent, the same in the app and the share sheet.

extension Fit {
    init(after delivery: Delivery?) {
        switch delivery {
        case .failed(.outOfReach), .failed(.someoneElse), .failed(.cutOff), .failed(.notPaired), .failed(.forgotten):
            self = .apart
        case nil, .opened, .copied, .failed(.nothingToSend), .failed(.unusable), .failed(.locked):
            self = .pluggedIn
        }
    }
}

extension ComputerLook {
    init(after delivery: Delivery?) {
        switch delivery {
        case .failed(.outOfReach), .failed(.notPaired): self = .missing
        case .failed(.someoneElse): self = .wrong
        default: self = .there
        }
    }
}

extension ParcelPlace {
    /// None for what never was a parcel: an empty clipboard.
    init?(after delivery: Delivery) {
        switch delivery {
        case .failed(.nothingToSend): return nil
        default: self.init(delivery.whereabouts)
        }
    }
}
