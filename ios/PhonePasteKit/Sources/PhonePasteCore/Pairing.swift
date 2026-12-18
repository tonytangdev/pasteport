/// What to show next while pairing.
public enum PairingStep: Equatable, Sendable {
    /// Both screens show a code; the person says whether they are the same.
    case compare(Comparison)
    case paired(PairedComputer)
    /// The reason is shown to the person as it is.
    case failed(String)
}

public struct Comparison: Equatable, Sendable {
    public let computerName: String
    public let code: String
    let computer: Fingerprint
    let place: Place
}

/// The person here saw another code than the computer shows.
public let differentCodes = PairingStep.failed(
    "Nothing was paired, because the codes were different. Cancel on your computer too, then try again")

private let lost = PairingStep.failed("Lost your computer. Are both on the same Wi-Fi, or on Tailscale?")

/// Starts pairing with the computer at `place`.
public func pair(
    withComputerAt place: Place, as myName: String, over neighbourhood: some Neighbourhood
) async -> PairingStep {
    do {
        // The empty line says that this device cannot receive.
        let begun = try await neighbourhood.post("\(myName)\n\n", path: "/pair", to: place, expecting: nil)
        switch begun.status {
        case 200: break
        case 409: return .failed("Your computer is pairing with another device. Try again in a moment")
        default: return .failed("Choose “Add a device…” in PhonePaste’s menu on your computer first")
        }
        // Chosen only now: the computer is bound to its half before it sees this one.
        let ours = neighbourhood.random()
        let revealed = try await neighbourhood.post(
            hexFrom(ours), path: "/pair/reveal", to: place, expecting: begun.from)
        let transcript = Transcript(
            computer: begun.from, device: neighbourhood.me, sha256: { neighbourhood.sha256($0) })
        guard let theirs = bytesFrom(hex: revealed.line(0)),
            hexFrom(transcript.commitment(to: theirs)) == begun.line(0)
        else { return .failed("Something is wrong with that computer, so nothing was paired") }
        return .compare(
            Comparison(
                computerName: String(begun.line(1).prefix(64)), code: transcript.code(theirs, ours),
                computer: begun.from, place: place))
    } catch {
        return lost
    }
}

/// The person here has confirmed; waits until the one at the computer has too.
public func confirm(_ comparison: Comparison, over neighbourhood: some Neighbourhood) async -> PairingStep {
    // Not by name: the computer drops it as soon as its person answers.
    let place = if case .named = comparison.place { Place.lastSeen } else { comparison.place }
    // One a second: the computer gives up after two minutes as well.
    for _ in 0..<120 {
        do {
            let reply = try await neighbourhood.post(
                "", path: "/pair/confirm", to: place, expecting: comparison.computer)
            switch reply.status {
            case 202: await neighbourhood.pause()
            case 200:
                // First what was typed, since the last address belongs to another computer.
                neighbourhood.computersAddress = if case .tailscale(let typed) = place { typed } else { nil }
                neighbourhood.hear(reply.tailscale)
                return .paired(
                    PairedComputer(
                        fingerprint: comparison.computer, name: comparison.computerName, identifier: reply.line(0)))
            default: return .failed("Pairing was cancelled on your computer")
            }
        } catch {
            return lost
        }
    }
    return .failed("Nobody confirmed on your computer")
}
