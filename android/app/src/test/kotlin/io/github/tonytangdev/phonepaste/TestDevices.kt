package io.github.tonytangdev.phonepaste

import com.sun.net.httpserver.HttpsConfigurator
import com.sun.net.httpserver.HttpsExchange
import com.sun.net.httpserver.HttpsParameters
import com.sun.net.httpserver.HttpsServer
import java.io.File
import java.net.InetAddress
import java.net.InetSocketAddress
import java.nio.file.Files
import java.security.KeyStore
import java.security.PrivateKey
import java.security.cert.X509Certificate

private const val PASSWORD = "stand-in"

/** Three devices with certificates of their own, made once by the JDK's own tool. */
object TestDevices {
    val phone = encryptionOf("phone")
    val macbook = encryptionOf("macbook")
    val stranger = encryptionOf("stranger")

    private fun encryptionOf(name: String): Encryption {
        val folder = Files.createTempDirectory("phonepaste").toFile()
        val file = File(folder, name)
        val keytool = File(System.getProperty("java.home"), "bin/keytool").path
        val made = ProcessBuilder(
            listOf(keytool, "-genkeypair", "-alias", name, "-keyalg", "EC", "-groupname", "secp256r1") +
                listOf(
                    "-dname",
                    "CN=phonepaste",
                    "-storetype",
                    "PKCS12",
                    "-storepass",
                    PASSWORD,
                    "-keystore",
                    file.path,
                ),
        ).redirectErrorStream(true).start()
        check(made.waitFor() == 0) { made.inputStream.bufferedReader().readText() }
        val keys = KeyStore.getInstance("PKCS12")
        file.inputStream().use { keys.load(it, PASSWORD.toCharArray()) }
        folder.deleteRecursively()
        return Encryption(
            keys.getKey(name, PASSWORD.toCharArray()) as PrivateKey,
            keys.getCertificate(name) as X509Certificate,
        )
    }
}

/** A computer that answers each request with [answer], and remembers what it heard. */
class StandInComputer(
    identity: Encryption,
    private val tailscale: String? = null,
    private val answer: (path: String, body: String) -> Pair<Int, String>,
) : AutoCloseable {
    class Heard(
        val from: Fingerprint,
        val path: String,
        val contentType: String?,
        val body: String,
        val tailscale: String?,
    )

    val heard = mutableListOf<Heard>()
    private val server = HttpsServer.create(InetSocketAddress(InetAddress.getLoopbackAddress(), 0), 0).apply {
        httpsConfigurator = object : HttpsConfigurator(identity.context) {
            override fun configure(parameters: HttpsParameters) {
                parameters.setSSLParameters(identity.context.defaultSSLParameters.apply { needClientAuth = true })
            }
        }
        createContext("/") { exchange ->
            val body = exchange.requestBody.readBytes().toString(Charsets.UTF_8)
            val path = exchange.requestURI.path
            val caller = Fingerprint.of((exchange as HttpsExchange).sslSession.peerCertificates.first())
            val told = exchange.requestHeaders.getFirst(TAILSCALE_HEADER)
            heard += Heard(caller, path, exchange.requestHeaders.getFirst("Content-Type"), body, told)
            tailscale?.let { exchange.responseHeaders.add(TAILSCALE_HEADER, it) }
            val (status, reply) = answer(path, body)
            val bytes = reply.toByteArray()
            exchange.sendResponseHeaders(status, if (bytes.isEmpty()) -1 else bytes.size.toLong())
            exchange.responseBody.use { it.write(bytes) }
        }
        start()
    }
    val address: InetSocketAddress = server.address

    override fun close() = server.stop(0)
}

/** Remembers one address; [ownAddresses] are the phone's. */
class StandInTailnet(
    override var computersAddress: InetSocketAddress? = null,
    ownAddresses: List<String> = emptyList(),
) : Tailnet {
    override val ownAddresses: List<InetAddress> = ownAddresses.map(InetAddress::getByName)
}
