package io.github.tonytangdev.pasteport

import android.Manifest
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.widget.LinearLayout
import java.net.InetAddress
import java.net.InetSocketAddress
import java.security.SecureRandom
import kotlin.concurrent.thread

/** The only screen: pair with a computer, and try it. */
class SettingsActivity : ColumnActivity() {
    private var search: AutoCloseable? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // Receiving from the computer shows notifications, and needs the listener running.
        askToShowNotifications()
        ReceiveService.start(this)
        val computer = Settings(this).computer
        if (computer == null) showComputers() else showPaired(computer)
    }

    override fun onDestroy() {
        stopLooking()
        super.onDestroy()
    }

    private fun showComputers(problem: String? = null) {
        stopLooking()
        val status = text(problem ?: getString(R.string.pair_looking), BODY_TEXT_SP)
        val found = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        val typed = field(getString(R.string.pair_address))
        show(
            text(getString(R.string.pair_how), BODY_TEXT_SP),
            found,
            status,
            text(getString(R.string.pair_by_address), BODY_TEXT_SP),
            typed,
            button(getString(R.string.pair_connect)) { pairWithTyped(typed.text.toString()) },
        )
        val listed = mutableSetOf<String>()
        search = DiscoveryService(this).look { sighting ->
            runOnUiThread {
                if (sighting.isAdding && listed.add(sighting.name)) {
                    found.addView(button(sighting.name) { pairWith { sighting.address } })
                }
            }
        }
    }

    private fun pairWithTyped(typed: String) = pairWith {
        tailnetAddress(typed) { InetAddress.getAllByName(it).toList() }
    }

    /** [find] may look a name up, so it is called off the main thread. */
    private fun pairWith(find: () -> InetSocketAddress?) {
        stopLooking()
        show(text(getString(R.string.pair_connecting), BODY_TEXT_SP))
        thread {
            val address = find()
            if (address == null) {
                runOnUiThread { showComputers(getString(R.string.pair_not_found)) }
                return@thread
            }
            val encryption = Settings(this).encryption
            val pairing = Pairing(
                encryption,
                address,
                Settings(this).me(encryption, DiscoveryService(this)),
                random = { ByteArray(SECRET_BYTES).also(SecureRandom()::nextBytes) },
                pause = { Thread.sleep(BETWEEN_QUESTIONS_MILLIS) },
            )
            follow(pairing, pairing.begin())
        }
    }

    private fun follow(pairing: Pairing, step: PairingStep) {
        if (step is PairingStep.Paired) {
            Settings(this).run {
                computer = step.computer
                lastAddress = step.lastAddress
                tailscaleAddress = step.tailscale
            }
            // Now that there is a computer, it has to be able to find this phone.
            ReceiveService.start(this)
        }
        runOnUiThread {
            when (step) {
                is PairingStep.Failed -> showComputers(step.reason)

                is PairingStep.Paired -> showPaired(step.computer)

                is PairingStep.Compare -> show(
                    text(getString(R.string.pair_compare, step.computer), BODY_TEXT_SP),
                    text(step.code.chunked(CODE_GROUP).joinToString(" "), CODE_TEXT_SP),
                    button(getString(R.string.pair_same)) {
                        show(text(getString(R.string.pair_waiting), BODY_TEXT_SP))
                        thread { follow(pairing, pairing.confirm()) }
                    },
                    button(getString(R.string.pair_cancel)) { showComputers() },
                )
            }
        }
    }

    private fun showPaired(computer: PairedComputer) {
        val result = text("", BODY_TEXT_SP)
        show(
            text(getString(R.string.paired_with, computer.name), TITLE_TEXT_SP),
            text(getString(R.string.paired_usage), BODY_TEXT_SP),
            button(getString(R.string.paired_test)) {
                result.setText(R.string.sending)
                thread {
                    val encryption = Settings(this).encryption
                    val delivery =
                        sendToComputer(computer, "Hello from pasteport", encryption, DiscoveryService(this))
                    runOnUiThread { result.text = delivery.message }
                }
            },
            result,
            button(getString(R.string.paired_replace)) { showComputers() },
        )
    }

    private fun stopLooking() {
        search?.close()
        search = null
    }

    private fun askToShowNotifications() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 0)
        }
    }

    private companion object {
        const val BODY_TEXT_SP = 16f
        const val TITLE_TEXT_SP = 22f
        const val CODE_TEXT_SP = 44f
        const val CODE_GROUP = 3
        const val SECRET_BYTES = 32
        const val BETWEEN_QUESTIONS_MILLIS = 1000L
    }
}
