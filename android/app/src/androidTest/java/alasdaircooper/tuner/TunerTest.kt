package alasdaircooper.tuner

import android.Manifest
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.test.platform.app.InstrumentationRegistry
import kotlin.math.PI
import kotlin.math.pow
import kotlin.math.sin
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

class TunerTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun displaysOpenStringsAndChangesInstrument() {
        compose.onNodeWithContentDescription("Start listening").assertIsDisplayed()
        listOf("G3", "D4", "A4", "E5").forEach { compose.onNodeWithText(it).assertIsDisplayed() }
        compose.onNodeWithText("Violin").performClick()
        compose.onNodeWithText("Bass").performClick()
        listOf("E1", "A1", "D2", "G2").forEach { compose.onNodeWithText(it).assertIsDisplayed() }
    }

    @Test
    fun startsListeningAndSwitchesToReferenceTone() {
        InstrumentationRegistry.getInstrumentation().uiAutomation.grantRuntimePermission(
            compose.activity.packageName,
            Manifest.permission.RECORD_AUDIO,
        )
        compose.onNodeWithContentDescription("Start listening").performClick()
        compose.waitUntil(5_000) {
            compose.onAllNodes(androidx.compose.ui.test.hasContentDescription("Stop listening"))
                .fetchSemanticsNodes().isNotEmpty()
        }
        compose.onNodeWithText("A4").performClick()
        compose.onNodeWithContentDescription("Stop reference tone").assertIsDisplayed().performClick()
        compose.onNodeWithContentDescription("Start listening").assertIsDisplayed()
    }

    @Test
    fun simultaneousPitchesCrossTheNativeBridge() {
        val core = CoreFfi()
        try {
            val sampleRate = 48_000
            val blockSize = sampleRate / 25
            val notes = ViewModel.bincodeDeserialize(core.view()).strings
            core.update(Event.Listen.bincodeSerialize())
            repeat(20) { block ->
                val pcm = FloatArray(blockSize) { frame ->
                    val t = (block * blockSize + frame).toDouble() / sampleRate
                    (.1 * sin(2 * PI * notes[0].hz * 2.0.pow(-12.0 / 1200) * t) +
                        .1 * sin(2 * PI * notes[2].hz * t)).toFloat()
                }
                core.audio(sampleRate.toUInt(), pcm)
            }
            val strings = ViewModel.bincodeDeserialize(core.view()).strings
            val low = strings[0].pitch as Pitch.Live
            assertEquals(-12f, low.cents, 1f)
            assertEquals(null, strings[1].pitch)
            assertTrue((strings[2].pitch as Pitch.Live).inTune)
            assertEquals(null, strings[3].pitch)
            repeat(8) { core.audio(sampleRate.toUInt(), FloatArray(blockSize)) }
            val ghost = ViewModel.bincodeDeserialize(core.view()).strings[0].pitch as Pitch.Ghost
            assertEquals(low.position, ghost.position, .001f)
            repeat(14) { core.audio(sampleRate.toUInt(), FloatArray(blockSize)) }
            assertTrue(ViewModel.bincodeDeserialize(core.view()).strings.all { it.pitch == null })
        } finally {
            core.close()
        }
    }
}
