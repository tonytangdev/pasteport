package io.github.tonytangdev.phonepaste

import java.io.IOException
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.Socket
import java.security.Principal
import java.security.PrivateKey
import java.security.cert.X509Certificate
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLEngine
import javax.net.ssl.SSLServerSocket
import javax.net.ssl.SSLSocket
import javax.net.ssl.X509ExtendedKeyManager
import javax.net.ssl.X509ExtendedTrustManager

/** The port paired devices connect to, on every device. */
const val DEVICE_PORT = 7778

private const val TLS = "TLSv1.3"
const val PATIENCE_MILLIS = 4000
private const val CALLERS_WAITING = 16

/**
 * TLS between two devices that know each other by [Fingerprint]. It proves
 * that the other side holds its certificate's key; whoever uses a connection
 * has to compare [peer] before trusting it with anything.
 */
class Encryption(key: PrivateKey, certificate: X509Certificate) {
    val fingerprint = Fingerprint.of(certificate)
    val context: SSLContext = SSLContext.getInstance(TLS).apply {
        init(arrayOf(OneCertificate(key, certificate)), arrayOf(AnyCertificate()), null)
    }

    /**
     * Nothing has been sent yet when this returns, so there is time to look at
     * [peer]. [patienceMillis] is for getting there, not for the reply.
     */
    @Throws(IOException::class)
    fun connect(address: InetSocketAddress, patienceMillis: Int = PATIENCE_MILLIS): SSLSocket {
        val plain = Socket()
        try {
            plain.connect(address, patienceMillis)
            plain.soTimeout = patienceMillis
            val host = address.address.hostAddress
            val socket = context.socketFactory.createSocket(plain, host, address.port, true) as SSLSocket
            socket.enabledProtocols = arrayOf(TLS)
            socket.startHandshake()
            plain.soTimeout = PATIENCE_MILLIS
            return socket
        } catch (problem: IOException) {
            plain.close()
            throw problem
        }
    }

    @Throws(IOException::class)
    fun listen(port: Int, address: InetAddress? = null): SSLServerSocket {
        val socket = context.serverSocketFactory.createServerSocket(port, CALLERS_WAITING, address) as SSLServerSocket
        socket.enabledProtocols = arrayOf(TLS)
        socket.needClientAuth = true
        return socket
    }
}

/** The device at the other end, which has proved to hold this certificate. */
val SSLSocket.peer: Fingerprint
    get() = Fingerprint.of(session.peerCertificates.first())

private class OneCertificate(private val key: PrivateKey, private val certificate: X509Certificate) :
    X509ExtendedKeyManager() {
    override fun getClientAliases(type: String?, issuers: Array<out Principal>?): Array<String> = arrayOf(ALIAS)

    override fun getServerAliases(type: String?, issuers: Array<out Principal>?): Array<String> = arrayOf(ALIAS)

    override fun chooseClientAlias(types: Array<out String>?, issuers: Array<out Principal>?, to: Socket?) = ALIAS

    override fun chooseServerAlias(type: String?, issuers: Array<out Principal>?, from: Socket?) = ALIAS

    override fun chooseEngineClientAlias(types: Array<out String>?, issuers: Array<out Principal>?, to: SSLEngine?) =
        ALIAS

    override fun chooseEngineServerAlias(type: String?, issuers: Array<out Principal>?, from: SSLEngine?) = ALIAS

    override fun getCertificateChain(alias: String?): Array<X509Certificate> = arrayOf(certificate)

    override fun getPrivateKey(alias: String?): PrivateKey = key

    private companion object {
        const val ALIAS = "phonepaste"
    }
}

// There is no authority to ask: devices know each other by fingerprint, which is
// compared before anything is sent or done. See protocol/pairing.md.
@Suppress("CustomX509TrustManager", "TrustAllX509TrustManager")
private class AnyCertificate : X509ExtendedTrustManager() {
    override fun checkClientTrusted(chain: Array<out X509Certificate>?, type: String?) = Unit

    override fun checkClientTrusted(chain: Array<out X509Certificate>?, type: String?, socket: Socket?) = Unit

    override fun checkClientTrusted(chain: Array<out X509Certificate>?, type: String?, engine: SSLEngine?) = Unit

    override fun checkServerTrusted(chain: Array<out X509Certificate>?, type: String?) = Unit

    override fun checkServerTrusted(chain: Array<out X509Certificate>?, type: String?, socket: Socket?) = Unit

    override fun checkServerTrusted(chain: Array<out X509Certificate>?, type: String?, engine: SSLEngine?) = Unit

    override fun getAcceptedIssuers(): Array<X509Certificate> = emptyArray()
}
