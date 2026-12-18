import Darwin

/// The IPv4 addresses the system's DNS, and so the tailnet's, has for a name.
/// An address leads to itself.
public func addresses(of name: String) async -> [String] {
    // Waits on the network, which the screen must not.
    await Task.detached { lookUp(name) }.value
}

private func lookUp(_ name: String) -> [String] {
    var hints = addrinfo()
    hints.ai_family = AF_INET
    hints.ai_socktype = SOCK_STREAM
    var first: UnsafeMutablePointer<addrinfo>?
    guard getaddrinfo(name, nil, &hints, &first) == 0, let first else { return [] }
    defer { freeaddrinfo(first) }
    return sequence(first: first, next: \.pointee.ai_next).compactMap { entry in
        var text = [CChar](repeating: 0, count: Int(NI_MAXHOST))
        let found = entry.pointee
        guard
            getnameinfo(
                found.ai_addr, found.ai_addrlen, &text, socklen_t(text.count), nil, 0, NI_NUMERICHOST) == 0
        else { return nil }
        return String(decoding: text.prefix { $0 != 0 }.map(UInt8.init(bitPattern:)), as: UTF8.self)
    }
}
