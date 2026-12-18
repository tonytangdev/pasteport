package io.github.tonytangdev.pasteport

import java.io.IOException
import java.net.HttpURLConnection.HTTP_ACCEPTED
import java.net.HttpURLConnection.HTTP_CONFLICT
import java.net.HttpURLConnection.HTTP_OK
import java.net.InetSocketAddress

/** What to show next while pairing. */
sealed interface PairingStep {
    /** Both screens show [code]; the person says whether they are the same. */
    data class Compare(val computer: String, val code: String) : PairingStep

    data class Paired(val computer: PairedComputer) : PairingStep

    /** [reason] is shown to the person as it is. */
    data class Failed(val reason: String) : PairingStep
}

/** This phone, as the computer gets to know it. */
class Me(val name: String, val identifier: String)

/**
 * One attempt to pair with the computer at [address], as
 * `protocol/pairing.md` agrees it. Its functions block; call them off the
 * main thread, [begin] first. [random] gives 32 bytes that nobody can guess.
 */
class Pairing(
    private val encryption: Encryption,
    private val address: InetSocketAddress,
    private val me: Me,
    private val random: () -> ByteArray,
    private val pause: () -> Unit,
) {
    private var computer: Fingerprint? = null
    private var computerName = ""

    fun begin(): PairingStep = attempt {
        val begun = ask("/pair", "${me.name}\n${me.identifier}\n")
        when (begun.status) {
            HTTP_OK -> compare(begun)
            HTTP_CONFLICT -> PairingStep.Failed("Your computer is pairing with another phone. Try again in a moment")
            else -> PairingStep.Failed("Choose “Add a device…” in pasteport’s menu on your computer first")
        }
    }

    private fun compare(begun: Reply): PairingStep {
        computerName = begun.line(1).filterNot { it.isISOControl() }.take(LONGEST_NAME)
        // Chosen only now: the computer is bound to its half before it sees this one.
        val ours = random()
        val revealed = ask("/pair/reveal", ours.toHexText())
        val theirs = bytesOrNull(revealed.line(0))
        val transcript = Transcript(checkNotNull(computer), encryption.fingerprint)
        if (theirs == null || transcript.commitmentTo(theirs).toHexText() != begun.line(0)) {
            return PairingStep.Failed("Something is wrong with that computer, so nothing was paired")
        }
        return PairingStep.Compare(computerName, transcript.codeFrom(theirs, ours))
    }

    /** The person here has confirmed; waits until the one at the computer has too. */
    fun confirm(): PairingStep = attempt {
        repeat(MOST_QUESTIONS) {
            val reply = ask("/pair/confirm", "")
            when (reply.status) {
                HTTP_ACCEPTED -> pause()

                HTTP_OK -> return@attempt PairingStep.Paired(
                    PairedComputer(checkNotNull(computer), computerName, reply.line(0)),
                )

                else -> return@attempt PairingStep.Failed("Pairing was cancelled on your computer")
            }
        }
        PairingStep.Failed("Nobody confirmed on your computer")
    }

    /** Asks the same computer every time, or not at all. */
    private fun ask(path: String, content: String): Reply = encryption.connect(address).use { connection ->
        val expected = computer ?: connection.peer
        if (connection.peer != expected) throw IOException("another computer answered")
        computer = expected
        connection.post(path, content)
    }

    private fun attempt(step: () -> PairingStep): PairingStep = try {
        step()
    } catch (_: IOException) {
        PairingStep.Failed("Lost your computer. Are both on the same Wi-Fi?")
    }

    private fun bytesOrNull(hex: String): ByteArray? = try {
        hex.hexToBytes().takeIf { it.size == SECRET_BYTES }
    } catch (_: NumberFormatException) {
        null
    }

    private companion object {
        const val LONGEST_NAME = 64

        /** One a second: the computer gives up after two minutes as well. */
        const val MOST_QUESTIONS = 120
    }
}

private const val SECRET_BYTES = 32
