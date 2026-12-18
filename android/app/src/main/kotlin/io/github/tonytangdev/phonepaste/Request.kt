package io.github.tonytangdev.phonepaste

import java.io.IOException
import java.net.Socket

/** [tailscale] is what the other side says of its address there, as it came. */
class Reply(val status: Int, val body: String, val tailscale: String? = null) {
    /** A line of the body, empty when the other side sent fewer. */
    fun line(index: Int): String = body.lines().getOrElse(index) { "" }.trim()
}

private const val LONGEST_REPLY_BYTES = 8192

/** Posts [content] on a connection meant for this one request, saying that this phone is at [tailscale]. */
@Throws(IOException::class)
fun Socket.post(path: String, content: String, tailscale: String? = null): Reply {
    val body = content.toByteArray(Charsets.UTF_8)
    val head = "POST $path HTTP/1.1\r\n" +
        "Host: phonepaste\r\n" +
        "Content-Type: text/plain; charset=utf-8\r\n" +
        tailscaleLine(tailscale) +
        "Content-Length: ${body.size}\r\n" +
        "Connection: close\r\n\r\n"
    getOutputStream().run {
        write(head.toByteArray(Charsets.ISO_8859_1) + body)
        flush()
    }
    val reply = readAtMost(LONGEST_REPLY_BYTES)
    val status = reply.substringBefore("\r\n").split(' ').getOrNull(1)?.toIntOrNull()
        ?: throw IOException("not a reply")
    val told = reply.substringBefore("\r\n\r\n").lines()
        .firstOrNull { it.substringBefore(':').equals(TAILSCALE_HEADER, ignoreCase = true) }
        ?.substringAfter(':')?.trim()
    return Reply(status, reply.substringAfter("\r\n\r\n", ""), told)
}

/** The header that tells [address], or nothing when there is none. */
fun tailscaleLine(address: String?): String = address?.let { "$TAILSCALE_HEADER: $it\r\n" }.orEmpty()

private fun Socket.readAtMost(limit: Int): String {
    val bytes = ByteArray(limit)
    var filled = 0
    while (filled < limit) {
        val read = getInputStream().read(bytes, filled, limit - filled)
        if (read == -1) break
        filled += read
    }
    return bytes.decodeToString(0, filled)
}
