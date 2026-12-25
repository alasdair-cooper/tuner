package alasdaircooper.tuner

import android.Manifest
import android.content.pm.PackageManager
import android.os.Bundle
import androidx.activity.SystemBarStyle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.lifecycleScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch

class MainActivity : ComponentActivity() {
    private val core = CoreFfi()
    private val audio by lazy { TunerAudio(getSystemService(android.media.AudioManager::class.java)) }
    private var view by mutableStateOf(ViewModel.bincodeDeserialize(core.view()))
    private var error by mutableStateOf<Int?>(null)
    private var starting by mutableStateOf(false)
    private var job: Job? = null
    private var permissionPending = false

    private val permission = registerForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (permissionPending) {
            permissionPending = false
            if (granted) listen() else {
                starting = false
                error = R.string.microphone_permission
            }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge(
            statusBarStyle = SystemBarStyle.dark(android.graphics.Color.TRANSPARENT),
            navigationBarStyle = SystemBarStyle.dark(android.graphics.Color.TRANSPARENT),
        )
        savedInstanceState?.getString("instrument")?.let {
            update(Event.SelectInstrument(Instrument.valueOf(it)))
        }
        setContent {
            TunerScreen(view, starting, error, ::selectInstrument, ::toggleMic, ::toggleTone)
        }
    }

    override fun onSaveInstanceState(outState: Bundle) {
        outState.putString("instrument", view.instrument.name)
        super.onSaveInstanceState(outState)
    }

    override fun onStop() {
        stop()
        super.onStop()
    }

    override fun onDestroy() {
        job?.cancel()
        core.close()
        super.onDestroy()
    }

    private fun update(event: Event) {
        view = ViewModel.bincodeDeserialize(core.update(event.bincodeSerialize()))
    }

    private fun stop() {
        job?.cancel()
        job = null
        starting = false
        permissionPending = false
        update(Event.Stop)
    }

    private fun selectInstrument(instrument: Instrument) {
        error = null
        if (view.mode == AudioMode.TONE) stop()
        update(Event.SelectInstrument(instrument))
    }

    private fun toggleMic() {
        error = null
        if (starting || view.mode != AudioMode.IDLE) {
            stop()
        } else if (checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED) {
            listen()
        } else {
            starting = true
            permissionPending = true
            permission.launch(Manifest.permission.RECORD_AUDIO)
        }
    }

    private fun listen() {
        starting = true
        job = lifecycleScope.launch {
            runAudio(R.string.microphone_failed) {
                audio.listen(
                    ready = {
                        update(Event.Listen)
                        starting = false
                    },
                    samples = { rate, pcm ->
                        val bytes = core.audio(rate.toUInt(), pcm)
                        if (bytes.isNotEmpty()) view = ViewModel.bincodeDeserialize(bytes)
                    },
                )
            }
        }
    }

    private fun toggleTone(index: Int) {
        val string = view.strings[index]
        error = null
        stop()
        if (string.playing) return
        update(Event.PlayTone(index.toUByte()))
        job = lifecycleScope.launch {
            runAudio(R.string.tone_failed) { audio.play(string.hz) }
        }
    }

    private suspend fun runAudio(message: Int, action: suspend () -> Unit) {
        try {
            action()
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            android.util.Log.w(
                "Tuner",
                "Audio session failed",
                failure,
            )
            stop()
            error = message
        }
    }
}
