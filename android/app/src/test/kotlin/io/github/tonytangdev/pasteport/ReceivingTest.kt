package io.github.tonytangdev.pasteport

import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Test
import java.net.HttpURLConnection
import java.net.InetAddress
import java.net.ServerSocket
import java.net.URI
import kotlin.concurrent.thread

/** Receiving from the computer, with a stand-in phone behind the listener. */
class ReceivingTest {
    private val copied = mutableListOf<String>()
    private val offered = mutableListOf<String>()
    private val phone = object : Phone {
        override fun copy(text: String) {
            copied += text
        }
        override fun offerLink(link: String) {
            offered += link
        }
    }
    private val socket = ServerSocket(0, 50, InetAddress.getLoopbackAddress())

    private fun listen(senderIsAllowed: Boolean = true) {
        val receiver = Receiver(phone) { senderIsAllowed }
        thread(isDaemon = true) { receiver.serve(socket) }
    }

    private class Reply(val status: Int, val body: String)

    private fun send(
        content: String,
        method: String = "POST",
        path: String = "/send",
        headers: Map<String, String> = emptyMap(),
    ): Reply {
        val connection = URI("http://127.0.0.1:${socket.localPort}$path").toURL().openConnection() as HttpURLConnection
        connection.requestMethod = method
        headers.forEach { (name, value) -> connection.setRequestProperty(name, value) }
        if (method == "POST") {
            connection.doOutput = true
            connection.outputStream.use { it.write(content.toByteArray(Charsets.UTF_8)) }
        }
        val status = connection.responseCode
        val stream = if (status < 400) connection.inputStream else connection.errorStream
        return Reply(status, stream?.use { it.readBytes().toString(Charsets.UTF_8) }.orEmpty())
    }

    @After
    fun stopListening() {
        socket.close()
    }

    @Test
    fun `text from the computer is copied`() {
        listen()

        val reply = send("pässwörd ☕ 密码")

        assertEquals(200, reply.status)
        assertEquals("copied", reply.body)
        assertEquals(listOf("pässwörd ☕ 密码"), copied)
        assertEquals(emptyList<String>(), offered)
    }

    @Test
    fun `a link from the computer is offered and not copied`() {
        listen()

        val reply = send("https://example.com/article?id=7\n")

        assertEquals("offered", reply.body)
        assertEquals(listOf("https://example.com/article?id=7"), offered)
        assertEquals(emptyList<String>(), copied)
    }

    @Test
    fun `only a message that is nothing but a web link is offered as one`() {
        listen()
        val notWebLinks = listOf(
            "https://example.com is the site, the code is 482913",
            "file:///etc/hosts",
            "intent://scan/#Intent;scheme=zxing;end",
            "http://",
        )

        notWebLinks.forEach { send(it) }

        assertEquals(notWebLinks, copied)
        assertEquals(emptyList<String>(), offered)
    }

    @Test
    fun `copied text loses the stray whitespace around it`() {
        listen()

        send(" hunter2 s3cret\n")

        assertEquals(listOf("hunter2 s3cret"), copied)
    }

    @Test
    fun `a sender that is not the computer is refused and nothing happens`() {
        listen(senderIsAllowed = false)

        val reply = send("https://example.com")

        assertEquals(403, reply.status)
        assertEquals(emptyList<String>(), copied + offered)
    }

    @Test
    fun `a web page open on the computer cannot send`() {
        listen()
        val content = "https://evil.example/x"

        // Written by hand: Java's own client refuses to send an Origin header.
        val status = java.net.Socket(InetAddress.getLoopbackAddress(), socket.localPort).use { raw ->
            raw.getOutputStream().write(
                (
                    "POST /send HTTP/1.1\r\nHost: phone\r\nOrigin: https://evil.example\r\n" +
                        "Content-Length: ${content.length}\r\n\r\n$content"
                    ).toByteArray(),
            )
            raw.getInputStream().bufferedReader().readLine()
        }

        assertEquals("HTTP/1.1 403 -", status)
        assertEquals(emptyList<String>(), copied + offered)
    }

    @Test
    fun `an empty message is rejected and nothing happens`() {
        listen()

        assertEquals(400, send("  \n").status)
        assertEquals(emptyList<String>(), copied + offered)
    }

    @Test
    fun `only a send does anything`() {
        listen()

        assertEquals(404, send("", method = "GET").status)
        assertEquals(404, send("482913", path = "/elsewhere").status)
        assertEquals(emptyList<String>(), copied + offered)
    }
}
