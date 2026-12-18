package io.github.tonytangdev.pasteport

import java.io.IOException
import java.net.HttpURLConnection
import java.net.Proxy
import java.net.URI

private const val TIMEOUT_MILLIS = 4000

/**
 * Sends a link or a piece of text to [computer].
 * Blocks for a few seconds at most; call it off the main thread.
 */
fun sendToComputer(computer: Computer, content: String): Delivery {
    if (!computer.isChosen) return Delivery.Failed("Open pasteport and enter your computer's address first")
    if (!computer.looksRight) return Delivery.Failed("That computer address does not look right")
    if (content.isBlank()) return Delivery.Failed("Nothing to send")

    return try {
        val endpoint = computer.endpoint()
            ?: return Delivery.Failed("That computer is not on your tailnet. Is Tailscale on?")
        val url = URI("http://${endpoint.address.hostAddress}:${endpoint.port}/send").toURL()
        // A proxy set for the web must not see what is sent: it goes device to device.
        val connection = url.openConnection(Proxy.NO_PROXY) as HttpURLConnection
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
