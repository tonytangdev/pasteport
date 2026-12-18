package io.github.tonytangdev.phonepaste

import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Test
import java.net.InetAddress
import java.net.InetSocketAddress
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
    private val tailnet = StandInTailnet(ownAddresses = listOf("100.64.0.20"))
    private val socket = TestDevices.phone.listen(0, InetAddress.getLoopbackAddress())

    private fun listen(computer: PairedComputer? = PairedComputer(TestDevices.macbook.fingerprint, "", "")) {
        val receiver = Receiver(phone, tailnet) { computer }
        thread(isDaemon = true) { receiver.serve(socket) }
    }

    private fun connect(sender: Encryption) =
        sender.connect(InetSocketAddress(InetAddress.getLoopbackAddress(), socket.localPort))

    private fun send(content: String, path: String = "/send", sender: Encryption = TestDevices.macbook): Reply =
        connect(sender).use { it.post(path, content) }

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
    private fun sendRaw(request: String): String? = connect(TestDevices.macbook).use { raw ->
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

        val reply = send("https://example.com", sender = TestDevices.stranger)

        assertEquals(403, reply.status)
        assertEquals(emptyList<String>(), copied + offered)
    }

    @Test
    fun `the computer and the phone swap Tailscale addresses with a send`() {
        listen()

        val reply = connect(TestDevices.macbook).use { it.post("/send", "482913", "100.64.0.10") }

        assertEquals("100.64.0.20", reply.tailscale)
        assertEquals(InetSocketAddress("100.64.0.10", DEVICE_PORT), tailnet.computersAddress)
    }

    @Test
    fun `a stranger learns no address and leaves none`() {
        listen()

        val reply = connect(TestDevices.stranger).use { it.post("/send", "482913", "100.64.0.30") }

        assertEquals(null, reply.tailscale)
        assertEquals(null, tailnet.computersAddress)
    }

    @Test
    fun `a phone that is not paired lets nobody in`() {
        listen(computer = null)

        assertEquals(403, send("482913").status)
        assertEquals(emptyList<String>(), copied)
    }

    @Test
    fun `a web page open on the computer cannot send`() {
        listen()
        val content = "https://evil.example/x"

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

        assertEquals("HTTP/1.1 404 -", sendRaw("GET /send HTTP/1.1\r\n\r\n"))
        assertEquals(404, send("482913", path = "/elsewhere").status)
        assertEquals(emptyList<String>(), copied + offered)
    }
}
