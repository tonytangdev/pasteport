package io.github.tonytangdev.pasteport

import java.io.IOException
import java.net.HttpURLConnection
import java.net.InetSocketAddress

/** Where the computer is on the network. */
interface Neighbourhood {
    /** Where the computer was last, which is quicker to try than to search. */
    var lastAddress: InetSocketAddress?

    /** Searches for a few seconds at most; null when nothing answers to [identifier]. */
    fun find(identifier: String): InetSocketAddress?
}

private const val PAIR_FIRST = "Open pasteport and pair it with your computer first"
private const val OUT_OF_REACH = "Could not reach your computer. Is it on the same Wi-Fi, with pasteport running?"
private const val SOMEONE_ELSE =
    "Nothing was sent: what answered is not the computer you paired with. Pair with your computer again"
private const val CUT_OFF = "The connection broke. Check on your computer whether it arrived"

/**
 * Sends a link or a piece of text to [computer].
 * Blocks for a few seconds at most; call it off the main thread.
 */
fun sendToComputer(
    computer: PairedComputer?,
    content: String,
    encryption: Encryption,
    neighbourhood: Neighbourhood,
): Delivery {
    if (computer == null) return Delivery.Failed(PAIR_FIRST)
    if (content.isBlank()) return Delivery.Failed("Nothing to send")

    // Someone else at the old address only means that addresses have moved on.
    neighbourhood.lastAddress?.let { last ->
        deliver(computer, content, encryption, last).takeIf { it !is Missed }?.let { return it.delivery }
    }
    val address = neighbourhood.find(computer.identifier) ?: return Delivery.Failed(OUT_OF_REACH)
    val attempt = deliver(computer, content, encryption, address)
    if (attempt !is Missed) neighbourhood.lastAddress = address
    return attempt.delivery
}

private sealed interface Attempt {
    val delivery: Delivery
}

/** Nothing has left the phone, so it may be tried elsewhere. */
private class Missed(reason: String) : Attempt {
    override val delivery = Delivery.Failed(reason)
}

/** The content may have arrived, so it is never sent again: a link would open twice. */
private class Sent(override val delivery: Delivery) : Attempt

private fun deliver(
    computer: PairedComputer,
    content: String,
    encryption: Encryption,
    address: InetSocketAddress,
): Attempt {
    val connection = try {
        encryption.connect(address)
    } catch (_: IOException) {
        return Missed(OUT_OF_REACH)
    }
    return connection.use {
        if (it.peer != computer.fingerprint) return Missed(SOMEONE_ELSE)
        try {
            Sent(deliveryFor(it.post("/send", content)))
        } catch (_: IOException) {
            Sent(Delivery.Failed(CUT_OFF))
        }
    }
}

private fun deliveryFor(reply: Reply): Delivery = when (reply.status) {
    HttpURLConnection.HTTP_OK -> if (reply.line(0) == "opened") Delivery.Opened else Delivery.Copied

    HttpURLConnection.HTTP_FORBIDDEN ->
        Delivery.Failed("Your computer no longer knows this phone. Pair with it again")

    else -> Delivery.Failed("Your computer received it but could not use it")
}
