package io.github.tonytangdev.pasteport

import java.io.IOException
import java.net.Inet4Address
import java.net.InetAddress
import java.net.InetSocketAddress

/**
 * The computer this phone sends to and receives from, as the person [entered]
 * it: a tailnet name, an address, or a full link. [lookUp] gives the addresses
 * a name has, and throws an [IOException] when it has none.
 */
class Computer(private val entered: String, private val lookUp: (String) -> List<InetAddress>) {
    private val parts = SHAPE.matchEntire(entered.trim().removePrefix("http://").substringBefore('/'))
    private val host = parts?.groupValues?.get(1).orEmpty()
    private val port = parts?.groupValues?.get(2).orEmpty().ifEmpty { DEFAULT_PORT.toString() }.toInt()

    val isChosen: Boolean
        get() = entered.isNotBlank()

    /** Whether what was entered could be a computer at all. */
    val looksRight: Boolean
        get() = host.isNotEmpty() && port in 1..LARGEST_PORT

    /** Where to send, or null when the name leads outside the tailnet. */
    @Throws(IOException::class)
    fun endpoint(): InetSocketAddress? = addresses().firstOrNull()?.let { InetSocketAddress(it, port) }

    /** Whether [sender] is this computer, the only one that may send here. */
    fun isAt(sender: InetAddress): Boolean = try {
        looksRight && sender in addresses()
    } catch (_: IOException) {
        false
    }

    private fun addresses(): List<InetAddress> {
        // An address is taken at its word; only a name can point somewhere unexpected.
        literalAddress()?.let { return listOf(it) }
        // A name that resolves outside the tailnet is not the computer that was meant.
        return lookUp(host).filter(::isInTailscaleRange)
    }

    private fun literalAddress(): InetAddress? {
        val numbers = host.split('.').map { it.toIntOrNull() ?: return null }
        if (numbers.size != IPV4_LENGTH || numbers.any { it !in 0..LARGEST_BYTE }) return null
        return InetAddress.getByAddress(numbers.map { it.toByte() }.toByteArray())
    }

    private companion object {
        const val LARGEST_PORT = 65_535
        const val LARGEST_BYTE = 255
        const val IPV4_LENGTH = 4
        val SHAPE = Regex("""([A-Za-z0-9.-]+)(?::(\d{1,5}))?""")
    }
}

/** The port pasteport listens on, on every device. */
const val DEFAULT_PORT = 7777

private const val TAILSCALE_FIRST_BYTE = 100
private const val TAILSCALE_SECOND_BYTE = 64
private const val TAILSCALE_SECOND_BYTE_MASK = 0b1100_0000

/**
 * Whether Tailscale could have assigned [address] (100.64.0.0/10). Some carrier
 * networks share that range, so this does not prove it is on the tailnet.
 */
private fun isInTailscaleRange(address: InetAddress): Boolean {
    if (address !is Inet4Address) return false
    val (first, second) = address.address.map { it.toInt() }
    return first == TAILSCALE_FIRST_BYTE && second and TAILSCALE_SECOND_BYTE_MASK == TAILSCALE_SECOND_BYTE
}
