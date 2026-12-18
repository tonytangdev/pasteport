package io.github.tonytangdev.pasteport

import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Test
import java.net.HttpURLConnection
import java.net.InetAddress
import java.net.ServerSocket
import java.net.Socket
import java.net.URI
import java.net.UnknownHostException
import kotlin.concurrent.thread

/** Receiving from the computer, with a stand-in phone behind the listener. */
class ReceivingTest {
    private val copied = mutableListOf<String>()
    private val offered = mutableListOf<String>()
    private val sitesShown = mutableListOf<String>()
    private var phoneIsBroken = false
    private val phone = object : Phone {
        override fun copy(text: String): Boolean {
            if (!phoneIsBroken) copied += text
            return !phoneIsBroken
        }

        override fun offerLink(link: WebLink): Boolean {
            if (!phoneIsBroken) {
                offered += link.address
                sitesShown += link.site
            }
            return !phoneIsBroken
        }
    }
    private val macbook = InetAddress.getByName("100.64.0.10")

    /** A real socket on localhost whose callers all seem to come from [sender]. */
    private var sender = macbook
    private val socket = object : ServerSocket(0, 50, InetAddress.getLoopbackAddress()) {
        override fun accept(): Socket {
            val connection = object : Socket() {
                override fun getInetAddress(): InetAddress = sender
            }
            implAccept(connection)
            return connection
        }
    }

    private fun listen(computer: String = "100.64.0.10", names: Map<String, List<InetAddress>> = emptyMap()) {
        val receiver = Receiver(phone) { Computer(computer) { names[it] ?: throw UnknownHostException(it) } }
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
    fun `every shared example is offered or copied as agreed with the computer`() {
        listen()
        val examples = checkNotNull(javaClass.getResource("/sends.txt")).readText().lines()
            .filter { it.isNotEmpty() && !it.startsWith('#') }

        examples.forEach { example ->
            val (outcome, site, content) = example.split(' ', limit = 3)
            val reply = send(content)

            if (outcome == "link") {
                assertEquals(example, "offered", reply.body)
                assertEquals(example, content to site, offered.last() to sitesShown.last())
            } else {
                assertEquals(example, "copied", reply.body)
                assertEquals(example, content, copied.last())
            }
        }
    }

    @Test
    fun `a link hidden behind control characters is offered clean`() {
        listen()

        send("\u0001https://example.com/a")

        assertEquals(listOf("https://example.com/a"), offered)
    }

    @Test
    fun `the computer is told when the phone could not do it`() {
        listen()
        phoneIsBroken = true

        listOf("https://example.com", "482913").forEach { assertEquals(it, 500, send(it).status) }
    }

    /** Sends a request written by hand and returns the status line; null if the phone hung up. */
    private fun sendRaw(request: String): String? =
        Socket(InetAddress.getLoopbackAddress(), socket.localPort).use { raw ->
            raw.getOutputStream().write(request.toByteArray())
            raw.shutdownOutput()
            raw.getInputStream().bufferedReader().readLine()
        }

    @Test
    fun `text cut short by a lost connection is not copied`() {
        listen()

        val status = sendRaw("POST /send HTTP/1.1\r\nContent-Length: 14\r\n\r\nhunter2")

        assertEquals(null, status)
        assertEquals(emptyList<String>(), copied)
    }

    @Test
    fun `a message over one mebibyte is refused and nothing happens`() {
        listen()

        val status = sendRaw("POST /send HTTP/1.1\r\nContent-Length: 1048577\r\n\r\n")

        assertEquals("HTTP/1.1 413 -", status)
        assertEquals(emptyList<String>(), copied)
    }

    @Test
    fun `copied text loses the stray whitespace around it`() {
        listen()

        send(" hunter2 s3cret\n")

        assertEquals(listOf("hunter2 s3cret"), copied)
    }

    @Test
    fun `a sender that is not the computer is refused and nothing happens`() {
        listen()
        sender = InetAddress.getByName("100.64.0.30")

        val reply = send("https://example.com")

        assertEquals(403, reply.status)
        assertEquals(emptyList<String>(), copied + offered)
    }

    @Test
    fun `a computer chosen by name may send from any of its tailnet addresses`() {
        listen("macbook-pro", mapOf("macbook-pro" to listOf(InetAddress.getByName("192.168.1.10"), macbook)))

        assertEquals(200, send("482913").status)
    }

    @Test
    fun `a name that leads outside the tailnet lets nobody in`() {
        sender = InetAddress.getByName("192.168.1.10")
        listen("macbook-pro", mapOf("macbook-pro" to listOf(sender)))

        assertEquals(403, send("482913").status)
        assertEquals(emptyList<String>(), copied)
    }

    @Test
    fun `a name nobody knows lets nobody in`() {
        listen("macbook-pro")

        assertEquals(403, send("482913").status)
    }

    @Test
    fun `a web page open on the computer cannot send`() {
        listen()
        val content = "https://evil.example/x"

        // Written by hand: Java's own client refuses to send an Origin header.
        val status = sendRaw(
            "POST /send HTTP/1.1\r\nHost: phone\r\nOrigin: https://evil.example\r\n" +
                "Content-Length: ${content.length}\r\n\r\n$content",
        )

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
