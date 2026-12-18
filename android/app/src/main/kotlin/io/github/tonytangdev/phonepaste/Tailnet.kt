package io.github.tonytangdev.phonepaste

import java.io.IOException
import java.net.Inet4Address
import java.net.InetAddress
import java.net.InetSocketAddress

/** Where paired devices are when they are not on the same Wi-Fi, if they have Tailscale. */
interface Tailnet {
    /** Where the computer last said it is; null if it never did. */
    var computersAddress: InetSocketAddress?

    /** The addresses this phone has on private networks such as Tailscale. */
    val ownAddresses: List<InetAddress>
}

/** Paired devices tell each other their address in this header: see `protocol/pairing.md`. */
const val TAILSCALE_HEADER = "PhonePaste-Tailscale"

private const val FIRST = 100
private const val SECOND = 64
private const val SECOND_MASK = 0b1100_0000
private const val ADDRESS_BYTES = 4

/** Whether Tailscale could have assigned this address (100.64.0.0/10). */
val InetAddress.isOnTailnet: Boolean
    get() = this is Inet4Address && address[0].toInt() == FIRST && address[1].toInt() and SECOND_MASK == SECOND

/** This phone's own address, as it is told to the computer. */
val Tailnet.ownAddress: String?
    get() = ownAddresses.firstOrNull { it.isOnTailnet }?.hostAddress

/** Keeps the address the computer says it has. The last one stays when it says none. */
fun Tailnet.hear(told: String?) {
    computersAddress = toldAddress(told) ?: return
}

/** Read digit by digit, since anything else would be looked up as a name. */
fun toldAddress(told: String?): InetSocketAddress? {
    val parts = told?.split('.').orEmpty()
    val bytes = parts.mapNotNull { it.toUByteOrNull()?.toByte() }.toByteArray()
    if (parts.size != ADDRESS_BYTES || bytes.size != ADDRESS_BYTES) return null
    return InetAddress.getByAddress(bytes).takeIf { it.isOnTailnet }?.let { InetSocketAddress(it, DEVICE_PORT) }
}

/**
 * The computer whose Tailscale name or address somebody typed, found with
 * [lookUp]; null if that leads nowhere on the tailnet.
 */
fun tailnetAddress(typed: String, lookUp: (String) -> List<InetAddress>): InetSocketAddress? = try {
    typed.trim().takeIf { it.isNotEmpty() }
        ?.let(lookUp)
        ?.firstOrNull { it.isOnTailnet }
        ?.let { InetSocketAddress(it, DEVICE_PORT) }
} catch (_: IOException) {
    null
}
