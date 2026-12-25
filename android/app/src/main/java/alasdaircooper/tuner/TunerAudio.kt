package alasdaircooper.tuner

import android.annotation.SuppressLint
import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioManager
import android.media.AudioRecord
import android.media.AudioTrack
import android.media.MediaRecorder
import kotlin.math.PI
import kotlin.math.sin
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext

internal class TunerAudio(private val manager: AudioManager) {
    // A cancelled blocking read/write may take one batch to unwind and release
    // the device. Don't open the next session until that has happened.
    private val device = Mutex()

    @SuppressLint("MissingPermission") // MainActivity requests RECORD_AUDIO before starting.
    suspend fun listen(ready: () -> Unit, samples: (Int, FloatArray) -> Unit) = device.withLock {
        withContext(Dispatchers.IO) {
            val source = if (manager.getProperty(AudioManager.PROPERTY_SUPPORT_AUDIO_SOURCE_UNPROCESSED) == "true") {
                MediaRecorder.AudioSource.UNPROCESSED
            } else {
                MediaRecorder.AudioSource.VOICE_RECOGNITION
            }
            val recorder = sequenceOf(48000, 44100)
                .firstNotNullOfOrNull { rate -> openRecorder(source, rate) }
                ?: error("No supported recording format")
            try {
                val rate = recorder.sampleRate
                val buffer = ShortArray(rate / 25)
                val pcm = FloatArray(buffer.size)
                recorder.startRecording()
                check(recorder.recordingState == AudioRecord.RECORDSTATE_RECORDING)
                withContext(Dispatchers.Main) { ready() }
                while (true) {
                    currentCoroutineContext().ensureActive()
                    val count = recorder.read(buffer, 0, buffer.size, AudioRecord.READ_BLOCKING)
                    check(count > 0) { "AudioRecord read failed: $count" }
                    for (i in 0 until count) pcm[i] = buffer[i] / 32768f
                    // Backpressure: never queue older samples behind a blocked UI.
                    withContext(Dispatchers.Main) {
                        samples(rate, if (count == pcm.size) pcm else pcm.copyOf(count))
                    }
                }
            } finally {
                try {
                    if (recorder.recordingState == AudioRecord.RECORDSTATE_RECORDING) recorder.stop()
                } finally {
                    recorder.release()
                }
            }
        }
    }

    @SuppressLint("MissingPermission")
    private fun openRecorder(source: Int, rate: Int): AudioRecord? {
        val min = AudioRecord.getMinBufferSize(rate, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT)
        if (min <= 0) return null
        val recorder = try {
            AudioRecord.Builder()
                .setAudioSource(source)
                .setAudioFormat(AudioFormat.Builder()
                    .setSampleRate(rate)
                    .setChannelMask(AudioFormat.CHANNEL_IN_MONO)
                    .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                    .build())
                .setBufferSizeInBytes(maxOf(min, rate / 25 * 4))
                .build()
        } catch (_: UnsupportedOperationException) {
            return null
        }
        if (recorder.state == AudioRecord.STATE_INITIALIZED) return recorder
        recorder.release()
        return null
    }

    suspend fun play(hz: Float) = device.withLock {
        withContext(Dispatchers.IO) {
            val rate = 48000
            val buffer = ShortArray(rate / 50)
            val minimum = AudioTrack.getMinBufferSize(rate, AudioFormat.CHANNEL_OUT_MONO, AudioFormat.ENCODING_PCM_16BIT)
            check(minimum > 0)
            val track = AudioTrack.Builder()
                .setAudioAttributes(AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                    .build())
                .setAudioFormat(AudioFormat.Builder()
                    .setSampleRate(rate)
                    .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                    .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                    .build())
                .setBufferSizeInBytes(maxOf(minimum, buffer.size * 4))
                .setTransferMode(AudioTrack.MODE_STREAM)
                .build()
            try {
                check(track.state == AudioTrack.STATE_INITIALIZED)
                track.play()
                var phase = 0.0
                val cycle = 2 * PI
                val increment = cycle * hz / rate
                var first = true
                while (true) {
                    currentCoroutineContext().ensureActive()
                    for (i in buffer.indices) {
                        val fade = if (first) i.toDouble() / buffer.size else 1.0
                        buffer[i] = (sin(phase) * fade * 5800).toInt().toShort()
                        phase += increment
                        if (phase >= cycle) phase -= cycle
                    }
                    first = false
                    var offset = 0
                    while (offset < buffer.size) {
                        val count = track.write(buffer, offset, buffer.size - offset, AudioTrack.WRITE_BLOCKING)
                        check(count > 0) { "AudioTrack write failed: $count" }
                        offset += count
                    }
                }
            } finally {
                try {
                    if (track.playState == AudioTrack.PLAYSTATE_PLAYING) {
                        track.pause()
                        track.flush()
                    }
                } finally {
                    track.release()
                }
            }
        }
    }
}
