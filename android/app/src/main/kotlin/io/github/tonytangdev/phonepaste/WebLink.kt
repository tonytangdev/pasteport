package io.github.tonytangdev.phonepaste

import java.net.IDN

/** A web link to offer, and the [site] it leads to, the only part that may be shown. */
class WebLink private constructor(val address: String, val site: String) {
    companion object {
        private const val LARGEST_PORT = 65_535

        // Java's own parser refuses links that browsers open, such as https://example.com/a|b.
        // This reads only what decides where a link leads: anything up to an @ is a user name,
        // and browsers take a backslash for a slash.
        private val SHAPE = Regex(
            """https?://(?:[^/?#\\]*@)?([^/?#\\@:\[\]<>^|%]+|\[[0-9a-f:.]+\])(?::(\d*))?(?:[/?#\\].*)?""",
            RegexOption.IGNORE_CASE,
        )

        /**
         * The whole of [content] as a single web link, or null if it is not one.
         * The computer has its own version of this rule: `protocol/sends.txt`
         * holds both to the same answers.
         */
        fun from(content: String): WebLink? {
            val address = content.trim { it.isISOControl() }
            if (address.any { it.isWhitespace() || it.isISOControl() }) return null
            val (host, port) = SHAPE.matchEntire(address)?.destructured ?: return null
            if (port.isNotEmpty() && (port.toIntOrNull() ?: return null) > LARGEST_PORT) return null
            return try {
                // Letters of other alphabets can pass for another site; browsers spell them out too.
                WebLink(address, IDN.toASCII(host).lowercase())
            } catch (_: IllegalArgumentException) {
                null
            }
        }
    }
}
