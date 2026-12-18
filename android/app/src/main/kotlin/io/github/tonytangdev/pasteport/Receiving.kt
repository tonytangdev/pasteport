package io.github.tonytangdev.pasteport

import java.io.BufferedInputStream
import java.io.IOException
import java.io.InputStream
import java.net.HttpURLConnection.HTTP_BAD_REQUEST
import java.net.HttpURLConnection.HTTP_ENTITY_TOO_LARGE
import java.net.HttpURLConnection.HTTP_FORBIDDEN
import java.net.HttpURLConnection.HTTP_INTERNAL_ERROR
import java.net.HttpURLConnection.HTTP_NOT_FOUND
import java.net.HttpURLConnection.HTTP_OK
import java.net.InetAddress
import java.net.ServerSocket
import java.net.Socket
import kotlin.concurrent.thread

/**
 * What the listener can do to the phone it runs on. Each answers once it is
 * done, with whether it worked, because the computer is told so.
 */
interface Phone {
    fun copy(text: String): Boolean

    /**
     * Offers a link to open, without opening it: the phone may be in a pocket.
     * Only [WebLink.site] may be shown: the rest can carry a sign-in token.
     */
    fun offerLink(link: WebLink): Boolean
}

/** The computer stops at the same size: see `protocol/sends.txt`. */
private const val LARGEST_MESSAGE_BYTES = 1024 * 1024
private const val PATIENCE_MILLIS = 5000
private const val LONGEST_HEADER_LINE = 8192

/**
 * Receives what the computer sends: text is copied, a link is offered.
 * Only the [computer] chosen at that moment can make the phone do anything.
 */
class Receiver(private val phone: Phone, private val computer: () -> Computer) {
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
            // Part of a password is a wrong password: a message cut short is dropped.
            val content = readBytes(input, length)?.toString(Charsets.UTF_8) ?: return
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
        if (!computer().isAt(sender)) return Reply(HTTP_FORBIDDEN, "this device is not allowed to send here")
        // Browsers name the page a cross-site request comes from; pasteport never does.
        if ("origin" in headers) return Reply(HTTP_FORBIDDEN, "web pages are not allowed to send here")
        val (method, path) = requestLine.split(' ').let { it.getOrNull(0) to it.getOrNull(1) }
        if (method != "POST" || path != "/send") return Reply(HTTP_NOT_FOUND, "send with POST /send")

        val trimmed = content.trim()
        if (trimmed.isEmpty()) return Reply(HTTP_BAD_REQUEST, "nothing to send")
        val link = WebLink.from(trimmed)
        val done = if (link == null) phone.copy(trimmed) else phone.offerLink(link)
        return when {
            !done -> Reply(HTTP_INTERNAL_ERROR, "the phone could not do that")
            link == null -> Reply(HTTP_OK, "copied")
            else -> Reply(HTTP_OK, "offered")
        }
    }

    /** The next [count] bytes; null if the sender hung up first. */
    private fun readBytes(input: InputStream, count: Int): ByteArray? {
        val bytes = ByteArray(count)
        var filled = 0
        while (filled < count) {
            val read = input.read(bytes, filled, count - filled)
            if (read == -1) return null
            filled += read
        }
        return bytes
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
