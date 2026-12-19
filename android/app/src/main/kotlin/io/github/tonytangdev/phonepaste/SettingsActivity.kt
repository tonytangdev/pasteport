package io.github.tonytangdev.phonepaste

import android.Manifest
import android.app.Activity
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.github.tonytangdev.phonepaste.screens.CompareScreen
import io.github.tonytangdev.phonepaste.screens.ConnectingScreen
import io.github.tonytangdev.phonepaste.screens.LookingScreen
import io.github.tonytangdev.phonepaste.screens.SendingScreen
import io.github.tonytangdev.phonepaste.screens.WaitingScreen
import java.net.InetAddress
import java.net.InetSocketAddress
import java.security.SecureRandom
import kotlin.concurrent.thread

/** The app itself: pair with a computer, and send it the clipboard. */
class SettingsActivity : ComponentActivity() {
    private sealed interface Stage {
        data class Looking(val problem: String? = null) : Stage

        data object Connecting : Stage

        data class Comparing(val pairing: Pairing, val step: PairingStep.Compare) : Stage

        data class Waiting(val computer: String) : Stage

        data class Paired(
            val computer: PairedComputer,
            val isSending: Boolean = false,
            val delivery: Delivery? = null,
        ) : Stage
    }

    private var stage by mutableStateOf<Stage>(Stage.Looking())
    private var typed by mutableStateOf<String?>(null)
    private val sightings = mutableStateListOf<Sighting>()
    private var search: AutoCloseable? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        // Receiving from the computer shows notifications, and needs the listener running.
        askToShowNotifications()
        ReceiveService.start(this)
        if (intent.action == ACTION_PAIR) lookForComputers() else goHome()
        setContent { Screen() }
    }

    /** Looking may have ended while its person was setting the computer up. */
    override fun onRestart() {
        super.onRestart()
        (stage as? Stage.Looking)?.let { lookForComputers(it.problem) }
    }

    override fun onDestroy() {
        stopLooking()
        super.onDestroy()
    }

    @Composable
    private fun Screen() = when (val now = stage) {
        is Stage.Looking -> LookingScreen(
            computers = sightings.map { it.name },
            problem = now.problem,
            onPick = { name -> sightings.firstOrNull { it.name == name }?.let { pairWith { it.address } } },
            typed = typed,
            onType = { typed = it },
            onConnect = {
                val name = typed.orEmpty()
                if (name.isNotEmpty()) pairWith { tailnetAddress(name) { InetAddress.getAllByName(it).toList() } }
            },
            onSendLink = ::sendDownloadLink,
            onCancel = if (Settings(this).computer == null) null else ::goHome,
        )

        Stage.Connecting -> ConnectingScreen()

        is Stage.Comparing -> CompareScreen(
            computer = now.step.computer,
            code = now.step.code,
            onSame = {
                stage = Stage.Waiting(now.step.computer)
                thread { follow(now.pairing, now.pairing.confirm()) }
            },
            onDifferent = { lookForComputers(PairingStep.DifferentCodes.reason) },
        )

        is Stage.Waiting -> WaitingScreen(now.computer)

        is Stage.Paired -> SendingScreen(
            computer = now.computer.name,
            isSending = now.isSending,
            delivery = now.delivery,
            onSendClipboard = { send(now.computer, clipboardText()) },
            onTest = { send(now.computer, "Hello from PhonePaste") },
            onReplace = { lookForComputers() },
        )
    }

    private fun goHome() {
        val computer = Settings(this).computer ?: return lookForComputers()
        stopLooking()
        typed = null
        stage = Stage.Paired(computer)
    }

    private fun lookForComputers(problem: String? = null) {
        stopLooking()
        sightings.clear()
        stage = Stage.Looking(problem)
        search = DiscoveryService(this).look { sighting ->
            runOnUiThread {
                if (sighting.isAdding && sightings.none { it.name == sighting.name }) sightings += sighting
            }
        }
    }

    /** [find] may look a name up, so it is called off the main thread. */
    private fun pairWith(find: () -> InetSocketAddress?) {
        stopLooking()
        stage = Stage.Connecting
        thread {
            val address = find()
            if (address == null) {
                runOnUiThread { lookForComputers(getString(R.string.pair_not_found)) }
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
                is PairingStep.Failed -> lookForComputers(step.reason)
                is PairingStep.Paired -> goHome()
                is PairingStep.Compare -> stage = Stage.Comparing(pairing, step)
            }
        }
    }

    private fun send(computer: PairedComputer, content: String) {
        stage = Stage.Paired(computer, isSending = true)
        thread {
            val delivery = sendVisibly {
                sendToComputer(computer, content, Settings(this).encryption, DiscoveryService(this))
            }
            runOnUiThread { stage = Stage.Paired(computer, delivery = delivery) }
        }
    }

    private fun stopLooking() {
        search?.close()
        search = null
    }

    companion object {
        private const val ACTION_PAIR = "io.github.tonytangdev.phonepaste.action.PAIR"
        private const val SECRET_BYTES = 32
        private const val BETWEEN_QUESTIONS_MILLIS = 1000L

        /** Opens the app where it looks for a computer, also when it has one already. */
        fun pairIntent(context: Context): Intent = Intent(context, SettingsActivity::class.java)
            .setAction(ACTION_PAIR)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
    }
}

/** Where to get PhonePaste, for the computer that does not have it yet. */
internal fun Context.sendDownloadLink() {
    val link = Intent(Intent.ACTION_SEND)
        .setType("text/plain")
        .putExtra(Intent.EXTRA_TEXT, "https://${getString(R.string.pair_download)}/")
    val chooser = Intent.createChooser(link, getString(R.string.pair_send_link))
        // This app would send it to the computer that is not there yet.
        .putExtra(Intent.EXTRA_EXCLUDE_COMPONENTS, arrayOf(ComponentName(this, SendActivity::class.java)))
    startActivity(chooser)
}

internal fun Activity.askToShowNotifications() {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
        checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
    ) {
        requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 0)
    }
}
