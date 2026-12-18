package io.github.tonytangdev.pasteport

import java.io.BufferedInputStream
import java.io.IOException
import java.io.InputStream
import java.net.HttpURLConnection.HTTP_BAD_REQUEST
import java.net.HttpURLConnection.HTTP_ENTITY_TOO_LARGE
import java.net.HttpURLConnection.HTTP_FORBIDDEN
import java.net.HttpURLConnection.HTTP_NOT_FOUND
import java.net.HttpURLConnection.HTTP_OK
import java.net.InetAddress
import java.net.ServerSocket
import java.net.Socket
import java.net.URI
import java.net.URISyntaxException
import kotlin.concurrent.thread

/** What the listener can do to the phone it runs on. */
interface Phone {
    /** Puts text on the clipboard, replacing what was there. */
    fun copy(text: String)

    /** Offers a link to open, without opening it: the phone may be in a pocket. */
    fun offerLink(link: String)
}

private const val LARGEST_MESSAGE_BYTES = 1024 * 1024
private const val PATIENCE_MILLIS = 5000
private const val LONGEST_HEADER_LINE = 8192

/**
 * Receives what the computer sends: text is copied, a link is offered.
 * Only senders that [isAllowed] approves can make the phone do anything.
 */
class Receiver(private val phone: Phone, private val isAllowed: (InetAddress) -> Boolean) {
    private class Reply(val status: Int, val body: String)

    /** Answers senders until [listening] is closed. */
    fun serve(listening: ServerSocket) {
        while (true) {
            val connection = try {
                listening.accept()
            } catch (_: IOException) {
                return
            }
            thread(isDaemon = true) {
                // A sender that misbehaves or hangs up only loses its own connection.
                connection.use { runCatching { answer(it) } }
            }
        }
    }

    private fun answer(connection: Socket) {
        connection.soTimeout = PATIENCE_MILLIS
        val input = BufferedInputStream(connection.getInputStream())
        val requestLine = readLine(input) ?: return
        val headers = mutableMapOf<String, String>()
        while (true) {
            val line = readLine(input) ?: return
            if (line.isEmpty()) break
            headers[line.substringBefore(':').trim().lowercase()] = line.substringAfter(':', "").trim()
        }
        val length = headers["content-length"]?.toIntOrNull() ?: 0
        val reply = if (length !in 0..LARGEST_MESSAGE_BYTES) {
            Reply(HTTP_ENTITY_TOO_LARGE, "too much to send at once")
        } else {
            val content = readBytes(input, length).toString(Charsets.UTF_8)
            replyTo(connection.inetAddress, requestLine, headers, content)
        }

        val body = reply.body.toByteArray(Charsets.UTF_8)
        val head = "HTTP/1.1 ${reply.status} -\r\n" +
            "Content-Type: text/plain; charset=utf-8\r\n" +
            "Content-Length: ${body.size}\r\n" +
            "Connection: close\r\n\r\n"
        connection.getOutputStream().run {
            write(head.toByteArray(Charsets.ISO_8859_1))
            write(body)
            flush()
        }
    }

    private fun replyTo(
        sender: InetAddress,
        requestLine: String,
        headers: Map<String, String>,
        content: String,
    ): Reply {
        if (!isAllowed(sender)) return Reply(HTTP_FORBIDDEN, "this device is not allowed to send here")
        // Browsers name the page a cross-site request comes from; pasteport never does.
        if ("origin" in headers) return Reply(HTTP_FORBIDDEN, "web pages are not allowed to send here")
        val (method, path) = requestLine.split(' ').let { it.getOrNull(0) to it.getOrNull(1) }
        if (method != "POST" || path != "/send") return Reply(HTTP_NOT_FOUND, "send with POST /send")

        val trimmed = content.trim()
        if (trimmed.isEmpty()) return Reply(HTTP_BAD_REQUEST, "nothing to send")
        return if (isWebLink(trimmed)) {
            phone.offerLink(trimmed)
            Reply(HTTP_OK, "offered")
        } else {
            phone.copy(trimmed)
            Reply(HTTP_OK, "copied")
        }
    }

    /** The next [count] bytes, or fewer if the sender hung up first. */
    private fun readBytes(input: InputStream, count: Int): ByteArray {
        val bytes = ByteArray(count)
        var filled = 0
        while (filled < count) {
            val read = input.read(bytes, filled, count - filled)
            if (read == -1) break
            filled += read
        }
        return bytes.copyOf(filled)
    }

    /** One header line without its line ending; null if the sender hung up first. */
    private fun readLine(input: InputStream): String? {
        val line = StringBuilder()
        while (true) {
            when (val byte = input.read()) {
                -1 -> return null
                '\n'.code -> return line.toString().trimEnd('\r')
                else -> line.append(byte.toChar())
            }
            if (line.length > LONGEST_HEADER_LINE) return null
        }
    }
}

/** Whether the whole of [content] is a single web link. */
fun isWebLink(content: String): Boolean {
    if (content.any { it.isWhitespace() || it.isISOControl() }) return false
    val link = try {
        URI(content)
    } catch (_: URISyntaxException) {
        return false
    }
    return link.scheme?.lowercase() in setOf("http", "https") && !link.host.isNullOrEmpty()
}
