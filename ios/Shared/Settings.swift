import Foundation
import PasteportAdapters
import PasteportCore
import Security

/// What the app remembers. The share extension is a separate program, so it is
/// kept where both can read it.
enum Settings {
    private static let group = "group.io.github.tonytangdev.pasteport"
    private static var shared: UserDefaults? { UserDefaults(suiteName: group) }

    static var computer: PairedComputer? {
        get {
            guard let kept = shared?.stringArray(forKey: "computer"), kept.count == 3,
                let fingerprint = Fingerprint(hex: kept[0])
            else { return nil }
            return PairedComputer(fingerprint: fingerprint, name: kept[2], identifier: kept[1])
        }
        set {
            shared?.set(newValue.map { [$0.fingerprint.hex, $0.identifier, $0.name] }, forKey: "computer")
        }
    }

    /// The network as this device, or nil when the keychain is out of reach.
    static var neighbourhood: NeighbourhoodOverTLS<LastAddress>? {
        identity.map { NeighbourhoodOverTLS(identity: $0, lastSeen: LastAddress()) }
    }

    struct LastAddress: LastSeen {
        var address: String? {
            get { shared?.string(forKey: "computer_last_seen") }
            nonmutating set { shared?.set(newValue, forKey: "computer_last_seen") }
        }

        var tailscaleAddress: String? {
            get { shared?.string(forKey: "computer_tailscale") }
            nonmutating set { shared?.set(newValue, forKey: "computer_tailscale") }
        }
    }

    /// Made the first time it is needed. It stays on this device, and is there
    /// for the share sheet once the device has been unlocked after a restart.
    private static var identity: Identity? {
        let item: [CFString: Any] = [
            kSecClass: kSecClassGenericPassword, kSecAttrService: "pasteport", kSecAttrAccount: "identity",
            kSecAttrAccessGroup: group,
        ]
        var found: CFTypeRef?
        let status = SecItemCopyMatching(item.merging([kSecReturnData: true]) { $1 } as CFDictionary, &found)
        if status == errSecSuccess, let kept = found as? Data { return try? Identity(kept: kept) }
        // Only when there is none: a new identity means pairing again.
        guard status == errSecItemNotFound, let new = try? Identity() else { return nil }
        let kept: [CFString: Any] = [
            kSecValueData: new.kept, kSecAttrAccessible: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
        ]
        return SecItemAdd(item.merging(kept) { $1 } as CFDictionary, nil) == errSecSuccess ? new : nil
    }
}

/// Sends to the paired computer.
func sendToComputer(_ content: String) async -> Delivery {
    guard let neighbourhood = Settings.neighbourhood else {
        return .failed("Unlock this device once, then try again")
    }
    return await send(content, to: Settings.computer, over: neighbourhood)
}
