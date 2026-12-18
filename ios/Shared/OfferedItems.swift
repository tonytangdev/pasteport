import Foundation
import PhonePasteCore
import UniformTypeIdentifiers

/// Reads what another app put on the clipboard or in the share sheet.
@MainActor
func whatToSend(from items: [NSItemProvider]) async -> String {
    var links: [String] = []
    var texts: [String] = []
    for item in items {
        // A file is offered as a link too, but one that only this device can open.
        if !item.hasItemConformingToTypeIdentifier(UTType.fileURL.identifier), let link = await item.read(URL.self) {
            links.append(link.absoluteString)
        } else if let text = await item.read(String.self) {
            texts.append(text)
        }
    }
    return whatToSend(links: links, texts: texts)
}

extension NSItemProvider {
    @MainActor
    fileprivate func read<Value: _ObjectiveCBridgeable & Sendable>(_ type: Value.Type) async -> Value?
    where Value._ObjectiveCType: NSItemProviderReading {
        guard canLoadObject(ofClass: type) else { return nil }
        return await withCheckedContinuation { continuation in
            _ = loadObject(ofClass: type) { value, _ in continuation.resume(returning: value) }
        }
    }
}
