package io.github.tonytangdev.pasteport

import android.content.Context
import android.os.Build
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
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
    private val preferences = context.getSharedPreferences("pasteport", Context.MODE_PRIVATE)

    var computer: PairedComputer?
        get() {
            val fingerprint = preferences.getString(FINGERPRINT, null) ?: return null
            val identifier = preferences.getString(IDENTIFIER, null) ?: return null
            return PairedComputer(Fingerprint(fingerprint), preferences.getString(NAME, null).orEmpty(), identifier)
        }
        set(value) = preferences.edit()
            .putString(FINGERPRINT, value?.fingerprint?.hex)
            .putString(IDENTIFIER, value?.identifier)
            .putString(NAME, value?.name)
            .apply()

    var lastAddress: InetSocketAddress?
        get() = preferences.getString(LAST_HOST, null)?.let {
            InetSocketAddress(InetAddress.getByName(it), preferences.getInt(LAST_PORT, DEVICE_PORT))
        }
        set(value) = preferences.edit()
            .putString(LAST_HOST, value?.address?.hostAddress)
            .putInt(LAST_PORT, value?.port ?: DEVICE_PORT)
            .apply()

    val encryption: Encryption
        get() = synchronized(KEY) {
            val keys = KeyStore.getInstance(KEYSTORE).apply { load(null) }
            if (!keys.containsAlias(KEY)) makeKey()
            Encryption(keys.getKey(KEY, null) as PrivateKey, keys.getCertificate(KEY) as X509Certificate)
        }

    /** This phone, as a computer gets to know it. */
    fun me(encryption: Encryption) = Me(
        android.provider.Settings.Global.getString(context.contentResolver, "device_name") ?: Build.MODEL,
        encryption.fingerprint.hex.take(IDENTIFIER_LENGTH),
    )

    /** In hardware where the phone has it; the key cannot be copied out. */
    private fun makeKey() {
        val purpose = KeyGenParameterSpec.Builder(KEY, KeyProperties.PURPOSE_SIGN)
            .setAlgorithmParameterSpec(ECGenParameterSpec("secp256r1"))
            // TLS hashes some of what it signs itself, and hands that over as it is.
            .setDigests(KeyProperties.DIGEST_SHA256, KeyProperties.DIGEST_NONE)
            .setCertificateSubject(X500Principal("CN=pasteport"))
            .build()
        KeyPairGenerator.getInstance(KeyProperties.KEY_ALGORITHM_EC, KEYSTORE).run {
            initialize(purpose)
            generateKeyPair()
        }
    }

    private companion object {
        const val KEYSTORE = "AndroidKeyStore"
        const val KEY = "pasteport"
        const val IDENTIFIER_LENGTH = 16
        const val FINGERPRINT = "computer_fingerprint"
        const val IDENTIFIER = "computer_identifier"
        const val NAME = "computer_name"
        const val LAST_HOST = "computer_last_host"
        const val LAST_PORT = "computer_last_port"
    }
}
