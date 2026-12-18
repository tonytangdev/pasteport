package io.github.tonytangdev.phonepaste

import java.security.MessageDigest

/** What a [computer] and a [phone] that pair can both work out: see `protocol/pairing.md`. */
class Transcript(private val computer: Fingerprint, private val phone: Fingerprint) {
    fun commitmentTo(computersHalf: ByteArray): ByteArray = sha256("phonepaste commitment 1", computersHalf)

    /** Six digits, the same on both screens unless someone is in between. */
    fun codeFrom(computersHalf: ByteArray, phonesHalf: ByteArray): String {
        val number = sha256("phonepaste code 1", computersHalf + phonesHalf)
            .take(BYTES_IN_CODE)
            .fold(0uL) { sum, byte -> sum * VALUES_PER_BYTE + byte.toUByte() }
        return (number % CODES).toString().padStart(length = 6, padChar = '0')
    }

    private fun sha256(label: String, secrets: ByteArray): ByteArray = MessageDigest.getInstance("SHA-256")
        .digest(label.toByteArray(Charsets.US_ASCII) + computer.bytes + phone.bytes + secrets)

    private companion object {
        const val BYTES_IN_CODE = 8
        const val VALUES_PER_BYTE = 256uL
        const val CODES = 1_000_000uL
    }
}
