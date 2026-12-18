package io.github.tonytangdev.phonepaste

import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.UnknownHostException
import java.security.MessageDigest

/** Pairing with a computer, with a stand-in computer on the other end. */
class PairingTest {
    private val started = mutableListOf<StandInComputer>()
    private val theirs = ByteArray(32) { 7 }
    private val ours = ByteArray(32) { 9 }

    private fun sha256(label: String, vararg parts: ByteArray): ByteArray = MessageDigest.getInstance("SHA-256").apply {
        update(label.toByteArray())
        parts.forEach(::update)
    }.digest()

    private fun commitment() = sha256(
        "phonepaste commitment 1",
        TestDevices.macbook.fingerprint.bytes,
        TestDevices.phone.fingerprint.bytes,
        theirs,
    ).toHexText()

    private fun computerThat(confirms: List<Int>, commitment: String = commitment()): StandInComputer {
        val answers = confirms.iterator()
        return StandInComputer(TestDevices.macbook, tailscale = "100.64.0.10") { path, _ ->
            when (path) {
                "/pair" -> 200 to "$commitment\nmacbook-pro\n"
                "/pair/reveal" -> 200 to "${theirs.toHexText()}\n"
                else -> answers.next() to "c0ffee\n"
            }
        }.also { started += it }
    }

    private fun pairingWith(computer: StandInComputer) =
        Pairing(TestDevices.phone, computer.address, Me("my-phone", "abc123", "100.64.0.20"), random = {
            ours
        }, pause = {})

    @After
    fun stopComputers() = started.forEach { it.close() }

    @Test
    fun `a phone confirmed on both screens remembers the computer`() {
        val computer = computerThat(confirms = listOf(202, 202, 200))
        val pairing = pairingWith(computer)

        val shown = pairing.begin() as PairingStep.Compare
        val outcome = pairing.confirm()

        assertEquals("macbook-pro", shown.computer)
        val paired = PairedComputer(TestDevices.macbook.fingerprint, "macbook-pro", "c0ffee")
        val away = InetSocketAddress("100.64.0.10", DEVICE_PORT)
        assertEquals(PairingStep.Paired(paired, computer.address, away), outcome)
        assertEquals("100.64.0.20", computer.heard.last().tailscale)
        assertEquals("my-phone\nabc123\n", computer.heard.first().body)
    }

    @Test
    fun `a computer that breaks its commitment is not paired and no code is shown`() {
        val cheating = computerThat(confirms = listOf(200), commitment = "00".repeat(32))

        val outcome = pairingWith(cheating).begin()

        assertTrue((outcome as PairingStep.Failed).reason.contains("nothing was paired"))
    }

    @Test
    fun `a refusal on the computer is told to the phone`() {
        val pairing = pairingWith(computerThat(confirms = listOf(202, 403)))
        pairing.begin()

        assertEquals(PairingStep.Failed("Pairing was cancelled on your computer"), pairing.confirm())
    }

    @Test
    fun `a computer that is not adding a device says what to do there`() {
        val closed = StandInComputer(TestDevices.macbook) { _, _ -> 403 to "" }.also { started += it }

        assertTrue((pairingWith(closed).begin() as PairingStep.Failed).reason.contains("Add a device"))
    }

    @Test
    fun `a computer is found by its Tailscale name or address and nowhere else`() {
        fun typed(text: String, vararg leadsTo: String) = tailnetAddress(text) { name ->
            leadsTo.map { InetAddress.getByName(it) }.also { assertEquals(text.trim(), name) }
        }
        val computer = InetSocketAddress("100.64.0.10", DEVICE_PORT)

        assertEquals(computer, typed(" 100.64.0.10 ", "100.64.0.10"))
        assertEquals(computer, typed("mac.tail1234.ts.net", "192.168.1.10", "100.64.0.10"))
        assertEquals(null, typed("example.com", "203.0.113.5"))
        assertEquals(null, tailnetAddress("nobody") { throw UnknownHostException() })
        assertEquals(null, typed(""))
    }

    @Test
    fun `every shared example gives the agreed commitment and code`() {
        val examples = checkNotNull(javaClass.getResource("/pairing.txt")).readText().lines()
            .filter { it.isNotEmpty() && !it.startsWith('#') }

        examples.forEach { example ->
            val parts = example.split(' ')
            val (commitment, code) = parts.takeLast(2)
            val (computersHalf, phonesHalf) = parts.subList(2, 4).map { it.hexToBytes() }
            val transcript = Transcript(computer = Fingerprint(parts[0]), phone = Fingerprint(parts[1]))

            assertEquals(example, commitment, transcript.commitmentTo(computersHalf).toHexText())
            assertEquals(example, code, transcript.codeFrom(computersHalf, phonesHalf))
        }
        assertTrue(examples.isNotEmpty())
    }
}
