package io.github.tonytangdev.pasteport

import java.io.IOException
import java.net.HttpURLConnection
import java.net.InetSocketAddress

/** Where the computer is on the network. */
interface Neighbourhood : Tailnet {
    /** Whether there is a local network to look on, rather than mobile data only. */
    val isOnLocalNetwork: Boolean

    /** Where the computer was last on the Wi-Fi, which is quicker to try than to search. */
    var lastAddress: InetSocketAddress?

    /** Searches the Wi-Fi for [patienceMillis] at most; null when nothing answers to [identifier]. */
    fun find(identifier: String, patienceMillis: Int): InetSocketAddress?
}

private const val PAIR_FIRST = "Open pasteport and pair it with your computer first"
private const val OUT_OF_REACH =
    "Could not reach your computer. Is pasteport running there, on the same Wi-Fi or with Tailscale on both?"
private const val SOMEONE_ELSE =
    "Nothing was sent: what answered is not the computer you paired with. Pair with your computer again"
private const val CUT_OFF = "The connection broke. Check on your computer whether it arrived"

/** Less than usual: on somebody else's Wi-Fi this is all spent before Tailscale is tried. */
private const val LAST_ADDRESS_BEFORE_TAILSCALE_MILLIS = 1000
private const val SEARCH_BEFORE_TAILSCALE_MILLIS = 2000

/**
 * Sends a link or a piece of text to [computer], on the Wi-Fi or else over Tailscale.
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

    val parcel = Parcel(computer, content, encryption, neighbourhood.ownAddress)
    var problem = Delivery.Failed(OUT_OF_REACH)
    for (route in routesTo(computer, neighbourhood)) {
        when (val attempt = parcel.deliver(route)) {
            is Sent -> {
                if (route.kind != Route.Kind.TAILSCALE) neighbourhood.lastAddress = route.address
                neighbourhood.hear(attempt.tailscale)
                return attempt.delivery
            }

            // Someone else at the last address only means that addresses have moved on.
            SomeoneElse -> if (route.kind != Route.Kind.LAST_ADDRESS) problem = Delivery.Failed(SOMEONE_ELSE)

            OutOfReach -> Unit
        }
    }
    return problem
}

private class Route(val kind: Kind, val address: InetSocketAddress, val patienceMillis: Int = PATIENCE_MILLIS) {
    enum class Kind { LAST_ADDRESS, FOUND, TAILSCALE }
}

/** Each is looked for only when the one before did not work, since searching takes time. */
private fun routesTo(computer: PairedComputer, neighbourhood: Neighbourhood) = sequence {
    val tailscale = neighbourhood.computersAddress
    val hasTailscale = tailscale != null
    if (!hasTailscale || neighbourhood.isOnLocalNetwork) {
        neighbourhood.lastAddress?.let {
            val patience = if (hasTailscale) LAST_ADDRESS_BEFORE_TAILSCALE_MILLIS else PATIENCE_MILLIS
            yield(Route(Route.Kind.LAST_ADDRESS, it, patience))
        }
        val patience = if (hasTailscale) SEARCH_BEFORE_TAILSCALE_MILLIS else PATIENCE_MILLIS
        neighbourhood.find(computer.identifier, patience)?.let { yield(Route(Route.Kind.FOUND, it)) }
    }
    tailscale?.let { yield(Route(Route.Kind.TAILSCALE, it)) }
}

/** The first two mean that nothing has left the phone, so it may be tried elsewhere. */
private sealed interface Attempt

private data object OutOfReach : Attempt

private data object SomeoneElse : Attempt

/** The content may have arrived, so it is never sent again: a link would open twice. */
private class Sent(val delivery: Delivery, val tailscale: String? = null) : Attempt

private class Parcel(
    private val computer: PairedComputer,
    private val content: String,
    private val encryption: Encryption,
    private val ownAddress: String?,
) {
    fun deliver(route: Route): Attempt {
        val connection = try {
            encryption.connect(route.address, route.patienceMillis)
        } catch (_: IOException) {
            return OutOfReach
        }
        return connection.use {
            if (it.peer != computer.fingerprint) return SomeoneElse
            try {
                val reply = it.post("/send", content, ownAddress)
                Sent(deliveryFor(reply), reply.tailscale)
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
}
