package io.github.tonytangdev.pasteport

import com.sun.net.httpserver.HttpServer
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Test
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.UnknownHostException

/** Sending to a computer, with a stand-in computer on the other end. */
class SendToComputerTest {
    private class Received(val method: String, val path: String, val contentType: String?, val body: String)

    private val received = mutableListOf<Received>()
    private var server: HttpServer? = null

    /** Starts a stand-in computer that answers every send the same way; returns it. */
    private fun computerThatReplies(status: Int, reply: String): Computer {
        val server = HttpServer.create(InetSocketAddress("127.0.0.1", 0), 0)
        server.createContext("/") { exchange ->
            received += Received(
                exchange.requestMethod,
                exchange.requestURI.path,
                exchange.requestHeaders.getFirst("Content-Type"),
                exchange.requestBody.readBytes().toString(Charsets.UTF_8),
            )
            val bytes = reply.toByteArray()
            exchange.sendResponseHeaders(status, bytes.size.toLong())
            exchange.responseBody.use { it.write(bytes) }
        }
        server.start()
        this.server = server
        return computerAt("127.0.0.1:${server.address.port}")
    }

    /** A computer as the person enters it, in a tailnet that knows no names. */
    private fun computerAt(entered: String) = Computer(entered) { throw UnknownHostException(it) }

    @After
    fun stopComputer() {
        server?.stop(0)
    }

    @Test
    fun `a link the computer opened is reported as opened`() {
        val computer = computerThatReplies(200, "opened")

        val delivery = sendToComputer(computer, "https://example.com/article?id=7")

        assertEquals(Delivery.Opened, delivery)
        val request = received.single()
        assertEquals("POST", request.method)
        assertEquals("/send", request.path)
        assertEquals("https://example.com/article?id=7", request.body)
    }

    @Test
    fun `text the computer copied is reported as copied`() {
        val computer = computerThatReplies(200, "copied")

        assertEquals(Delivery.Copied, sendToComputer(computer, "482913"))
    }

    @Test
    fun `text arrives exactly as written, in any language`() {
        val computer = computerThatReplies(200, "copied")

        sendToComputer(computer, "pässwörd ☕ 密码")

        assertEquals("pässwörd ☕ 密码", received.single().body)
        assertEquals("text/plain; charset=utf-8", received.single().contentType)
    }

    @Test
    fun `a computer that does not allow this phone says so`() {
        val computer = computerThatReplies(403, "this device is not allowed to send here")

        val delivery = sendToComputer(computer, "482913")

        assertEquals(Delivery.Failed("That computer does not allow this phone to send to it"), delivery)
    }

    @Test
    fun `a computer that could not do it says so`() {
        val computer = computerThatReplies(500, "the computer could not do that")

        val delivery = sendToComputer(computer, "482913")

        assertEquals(Delivery.Failed("Your computer received it but could not use it"), delivery)
    }

    @Test
    fun `a computer that is off or out of reach is reported, not waited on forever`() {
        val computer = computerThatReplies(200, "copied")
        stopComputer()

        val delivery = sendToComputer(computer, "482913")

        assertEquals(
            Delivery.Failed("Could not reach your computer. Is Tailscale on, and pasteport running there?"),
            delivery,
        )
    }

    @Test
    fun `nothing is sent when there is nothing to send`() {
        val computer = computerThatReplies(200, "copied")

        val delivery = sendToComputer(computer, "  \n")

        assertEquals(Delivery.Failed("Nothing to send"), delivery)
        assertEquals(0, received.size)
    }

    @Test
    fun `sending before a computer is chosen asks for one`() {
        assertEquals(
            Delivery.Failed("Open pasteport and enter your computer's address first"),
            sendToComputer(computerAt("  "), "482913"),
        )
    }

    @Test
    fun `an address that cannot be a computer is rejected`() {
        listOf("not an address", "macbook-pro:99999", "macbook-pro:0").forEach {
            assertEquals(
                it,
                Delivery.Failed("That computer address does not look right"),
                sendToComputer(computerAt(it), "482913"),
            )
        }
    }

    @Test
    fun `nothing is sent to a name that leads outside the tailnet`() {
        val port = computerThatReplies(200, "copied").endpoint()?.port
        val printer = Computer("printer:$port") { listOf(InetAddress.getLoopbackAddress()) }

        val delivery = sendToComputer(printer, "482913")

        assertEquals(Delivery.Failed("That computer is not on your tailnet. Is Tailscale on?"), delivery)
        assertEquals(0, received.size)
    }

    @Test
    fun `what is sent does not pass through a web proxy`() {
        val computer = computerThatReplies(200, "copied")
        val proxy = mapOf("http.proxyHost" to "127.0.0.1", "http.proxyPort" to "1", "http.nonProxyHosts" to "")
        proxy.forEach { (name, value) -> System.setProperty(name, value) }

        try {
            assertEquals(Delivery.Copied, sendToComputer(computer, "482913"))
        } finally {
            proxy.keys.forEach(System::clearProperty)
        }
    }

    @Test
    fun `a computer can be given as a name, an address, or a full link`() {
        val address = InetAddress.getByName("100.64.0.10")
        val names = listOf("macbook-pro", "mac.tail1234.ts.net")
        val whereItSends = mapOf(
            "100.64.0.10" to 7777,
            " macbook-pro " to 7777,
            "100.64.0.10:8123" to 8123,
            "http://100.64.0.10:7777/send" to 7777,
            "mac.tail1234.ts.net" to 7777,
        )

        whereItSends.forEach { (entered, port) ->
            val computer = Computer(entered) { name -> if (name in names) listOf(address) else emptyList() }
            assertEquals(entered, InetSocketAddress(address, port), computer.endpoint())
        }
    }

    @Test
    fun `each delivery has one line to show the sender`() {
        assertEquals("Opened on your computer", Delivery.Opened.message)
        assertEquals("Copied to your computer", Delivery.Copied.message)
        assertEquals("Nothing to send", Delivery.Failed("Nothing to send").message)
    }
}
