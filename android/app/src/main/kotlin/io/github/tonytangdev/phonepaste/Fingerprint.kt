package io.github.tonytangdev.phonepaste

import java.security.MessageDigest
import java.security.cert.Certificate

/** Who a device is: the SHA-256 of its certificate, in hexadecimal, and nothing else. */
data class Fingerprint(val hex: String) {
    val bytes: ByteArray
        get() = hex.hexToBytes()

    companion object {
        fun of(certificate: Certificate): Fingerprint =
            Fingerprint(MessageDigest.getInstance("SHA-256").digest(certificate.encoded).toHexText())
    }
}

/** The computer this phone is paired with. [name] is for showing only. */
data class PairedComputer(val fingerprint: Fingerprint, val name: String, val identifier: String)

private const val HEX = 16
private const val DIGITS_PER_BYTE = 2

fun ByteArray.toHexText(): String = joinToString("") { "%02x".format(it) }

/** Throws [NumberFormatException] when this is not hexadecimal. */
fun String.hexToBytes(): ByteArray = chunked(DIGITS_PER_BYTE) { it.toString().toInt(HEX).toByte() }.toByteArray()
