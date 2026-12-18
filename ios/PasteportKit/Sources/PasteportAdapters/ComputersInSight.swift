import Network

/// The names of the computers that are adding a device right now, as they come
/// and go, until the task that reads them ends.
public func computersAddingADevice() -> AsyncStream<[String]> {
    AsyncStream { continuation in
        let browser = NWBrowser(for: .bonjourWithTXTRecord(type: bonjourType, domain: nil), using: .tcp)
        browser.browseResultsChangedHandler = { results, _ in
            let names = results.compactMap { result -> String? in
                guard case .service(let name, _, _, _) = result.endpoint,
                    case .bonjour(let record) = result.metadata, record["pair"] == "1"
                else { return nil }
                return name
            }
            continuation.yield(Set(names).sorted())
        }
        continuation.onTermination = { _ in browser.cancel() }
        browser.start(queue: .global())
    }
}
