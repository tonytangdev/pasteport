package io.github.tonytangdev.phonepaste

import android.content.Context
import android.os.Build
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import androidx.core.content.edit
import java.net.InetAddress
import java.net.InetSocketAddress
import java.security.KeyPairGenerator
import java.security.KeyStore
import java.security.PrivateKey
import java.security.cert.X509Certificate
import java.security.spec.ECGenParameterSpec
import javax.security.auth.x500.X500Principal

/** What the phone remembers: who it is, and which computer it is paired with. */
class Settings(private val context: Context) {
    private val preferences = context.getSharedPreferences("phonepaste", Context.MODE_PRIVATE)

    var computer: PairedComputer?
        get() {
            val fingerprint = preferences.getString(FINGERPRINT, null) ?: return null
            val identifier = preferences.getString(IDENTIFIER, null) ?: return null
            return PairedComputer(Fingerprint(fingerprint), preferences.getString(NAME, null).orEmpty(), identifier)
        }
        set(value) = preferences.edit {
            putString(FINGERPRINT, value?.fingerprint?.hex)
            putString(IDENTIFIER, value?.identifier)
            putString(NAME, value?.name)
        }

    /** Where the computer was last on the Wi-Fi. */
    var lastAddress: InetSocketAddress?
        get() = address(LAST_HOST, LAST_PORT)
        set(value) = keep(value, LAST_HOST, LAST_PORT)

    /** Where the computer is when away. */
    var tailscaleAddress: InetSocketAddress?
        get() = address(TAILSCALE_HOST, TAILSCALE_PORT)
        set(value) = keep(value, TAILSCALE_HOST, TAILSCALE_PORT)

    private fun address(host: String, port: String): InetSocketAddress? = preferences.getString(host, null)?.let {
        InetSocketAddress(InetAddress.getByName(it), preferences.getInt(port, DEVICE_PORT))
    }

    private fun keep(address: InetSocketAddress?, host: String, port: String) = preferences.edit {
        putString(host, address?.address?.hostAddress)
        putInt(port, address?.port ?: DEVICE_PORT)
    }

    val encryption: Encryption
        get() = synchronized(KEY) {
            val keys = KeyStore.getInstance(KEYSTORE).apply { load(null) }
            if (!keys.containsAlias(KEY)) makeKey()
            Encryption(keys.getKey(KEY, null) as PrivateKey, keys.getCertificate(KEY) as X509Certificate)
        }

    /** This phone, as a computer gets to know it. */
    fun me(encryption: Encryption, tailnet: Tailnet) = Me(
        android.provider.Settings.Global.getString(context.contentResolver, "device_name") ?: Build.MODEL,
        encryption.fingerprint.hex.take(IDENTIFIER_LENGTH),
        tailnet.ownAddress,
    )

    /** In hardware where the phone has it; the key cannot be copied out. */
    private fun makeKey() {
        val purpose = KeyGenParameterSpec.Builder(KEY, KeyProperties.PURPOSE_SIGN)
            .setAlgorithmParameterSpec(ECGenParameterSpec("secp256r1"))
            // TLS hashes some of what it signs itself, and hands that over as it is.
            .setDigests(KeyProperties.DIGEST_SHA256, KeyProperties.DIGEST_NONE)
            .setCertificateSubject(X500Principal("CN=phonepaste"))
            .build()
        KeyPairGenerator.getInstance(KeyProperties.KEY_ALGORITHM_EC, KEYSTORE).run {
            initialize(purpose)
            generateKeyPair()
        }
    }

    private companion object {
        const val KEYSTORE = "AndroidKeyStore"
        const val KEY = "phonepaste"
        const val IDENTIFIER_LENGTH = 16
        const val FINGERPRINT = "computer_fingerprint"
        const val IDENTIFIER = "computer_identifier"
        const val NAME = "computer_name"
        const val LAST_HOST = "computer_last_host"
        const val LAST_PORT = "computer_last_port"
        const val TAILSCALE_HOST = "computer_tailscale_host"
        const val TAILSCALE_PORT = "computer_tailscale_port"
    }
}
