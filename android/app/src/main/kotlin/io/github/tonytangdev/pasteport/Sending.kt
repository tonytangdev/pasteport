package io.github.tonytangdev.pasteport

import java.io.IOException
import java.net.HttpURLConnection
import java.net.URI

/** What became of something sent to the computer. */
sealed interface Delivery {
    /** The computer opened it as a link. */
    data object Opened : Delivery

    /** The computer put it on its clipboard. */
    data object Copied : Delivery

    /** It did not arrive, or the computer could not use it; [reason] says which, for the sender. */
    data class Failed(val reason: String) : Delivery

    /** One line to show the person who sent it. */
    val message: String
        get() = when (this) {
            Opened -> "Opened on your computer"
            Copied -> "Copied to your computer"
            is Failed -> reason
        }
}

private const val DEFAULT_PORT = 7777
private const val TIMEOUT_MILLIS = 4000
private val HOST_AND_PORT = Regex("""[A-Za-z0-9.-]+(:\d{1,5})?""")

/**
 * Where to send for a computer given as a tailnet name, an address, or a full link.
 * Null when [address] cannot be a computer.
 */
fun endpointOf(address: String): String? {
    val hostAndPort = address.trim()
        .removePrefix("http://")
        .substringBefore('/')
    if (!HOST_AND_PORT.matches(hostAndPort)) return null
    val withPort = if (':' in hostAndPort) hostAndPort else "$hostAndPort:$DEFAULT_PORT"
    return "http://$withPort/send"
}

/** The computer's name or address alone, without port or path. Null when [address] cannot be a computer. */
fun hostOf(address: String): String? = endpointOf(address)?.let { URI(it).host }

/**
 * Sends a link or a piece of text to the computer at [address].
 * Blocks for a few seconds at most; call it off the main thread.
 */
fun sendToComputer(address: String, content: String): Delivery {
    if (address.isBlank()) return Delivery.Failed("Open pasteport and enter your computer's address first")
    val endpoint = endpointOf(address) ?: return Delivery.Failed("That computer address does not look right")
    if (content.isBlank()) return Delivery.Failed("Nothing to send")

    return try {
        val connection = URI(endpoint).toURL().openConnection() as HttpURLConnection
        try {
            connection.requestMethod = "POST"
            connection.connectTimeout = TIMEOUT_MILLIS
            connection.readTimeout = TIMEOUT_MILLIS
            connection.doOutput = true
            connection.setRequestProperty("Content-Type", "text/plain; charset=utf-8")
            connection.outputStream.use { it.write(content.toByteArray(Charsets.UTF_8)) }
            deliveryFor(connection)
        } finally {
            connection.disconnect()
        }
    } catch (_: IOException) {
        Delivery.Failed("Could not reach your computer. Is Tailscale on, and pasteport running there?")
    }
}

private fun deliveryFor(connection: HttpURLConnection): Delivery = when (connection.responseCode) {
    HttpURLConnection.HTTP_OK ->
        when (connection.inputStream.use { it.readBytes() }.toString(Charsets.UTF_8)) {
            "opened" -> Delivery.Opened
            else -> Delivery.Copied
        }

    HttpURLConnection.HTTP_FORBIDDEN -> Delivery.Failed("That computer does not allow this phone to send to it")

    else -> Delivery.Failed("Your computer received it but could not use it")
}
