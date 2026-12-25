package alasdaircooper.tuner

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import java.util.Locale
import kotlin.math.abs
import kotlin.math.roundToInt

private val Background = Color(0xff111917)
private val Board = Color(0xff1a2821)
private val Edge = Color(0xff40574a)
private val Band = Color(0xff365746)
private val Wire = Color(0xff91ad9d)
private val Ink = Color(0xffeff8f3)
private val Muted = Color(0xffb9c8bf)
private val Green = Color(0xffa5ebbf)
private val Amber = Color(0xffffd19b)

@Composable
internal fun TunerScreen(
    view: ViewModel,
    starting: Boolean,
    error: Int?,
    selectInstrument: (Instrument) -> Unit,
    toggleMic: () -> Unit,
    toggleTone: (Int) -> Unit,
) {
    val listening = view.mode == AudioMode.LISTENING
    val playing = view.mode == AudioMode.TONE
    MaterialTheme(colorScheme = darkColorScheme(
        background = Background,
        surface = Board,
        onSurface = Ink,
        primary = Green,
        onPrimary = Background,
        secondaryContainer = Band,
        onSecondaryContainer = Ink,
        outline = Wire,
    )) {
        Surface(Modifier.fillMaxSize(), color = Background) {
            Column(
                Modifier.safeDrawingPadding().padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Row(
                    Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    InstrumentPicker(view.instrument, selectInstrument)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        Text(
                            stringResource(R.string.reference_hz, view.referenceHz.roundToInt()),
                            color = Muted,
                            style = MaterialTheme.typography.labelLarge,
                        )
                        val label = stringResource(when {
                            playing -> R.string.stop_tone
                            starting -> R.string.cancel_permission
                            listening -> R.string.stop_listening
                            else -> R.string.start_listening
                        })
                        FilledTonalIconButton(
                            onClick = toggleMic,
                            modifier = Modifier.semantics { contentDescription = label },
                            colors = IconButtonDefaults.filledTonalIconButtonColors(
                                contentColor = when {
                                    playing -> Amber
                                    starting || listening -> Green
                                    else -> Muted
                                },
                            ),
                        ) {
                            AudioIcon(playing)
                        }
                    }
                }
                if (error != null) {
                    Text(
                        stringResource(error),
                        modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
                        style = MaterialTheme.typography.bodySmall,
                        color = Amber,
                    )
                }
                val shape = RoundedCornerShape(16.dp)
                Column(
                    Modifier.weight(1f).fillMaxWidth().clip(shape).background(Board).border(1.dp, Edge, shape),
                ) {
                    Meter(Modifier.weight(1f).fillMaxWidth(), view.strings, listening)
                    HorizontalDivider(color = Edge)
                    Row(Modifier.fillMaxWidth().height(58.dp)) {
                        view.strings.forEachIndexed { index, string ->
                            Note(Modifier.weight(1f).fillMaxHeight(), string, listening) { toggleTone(index) }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun InstrumentPicker(instrument: Instrument, select: (Instrument) -> Unit) {
    var expanded by remember { mutableStateOf(false) }
    Box {
        OutlinedButton(onClick = { expanded = true }) { Text(instrument.label()) }
        DropdownMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
            Instrument.entries.forEach {
                DropdownMenuItem(text = { Text(it.label()) }, onClick = {
                    expanded = false
                    select(it)
                })
            }
        }
    }
}

private fun Instrument.label() = name.lowercase(Locale.ROOT).replaceFirstChar { it.uppercaseChar() }

@Composable
private fun Meter(modifier: Modifier, strings: List<StringView>, listening: Boolean) {
    Canvas(modifier) {
        val radius = 9.dp.toPx().coerceAtMost(size.height / 4f)
        drawRect(Band, Offset(0f, size.height * .45f), Size(size.width, size.height * .10f))
        val dashed = PathEffect.dashPathEffect(floatArrayOf(4.dp.toPx(), 5.dp.toPx()))
        strings.forEachIndexed { index, string ->
            val x = size.width * (index + .5f) / strings.size
            val pitch = string.pitch
            drawLine(
                if (string.playing) Amber else Wire,
                Offset(x, 0f),
                Offset(x, size.height),
                strokeWidth = (if (index == 0) 2.dp else 1.dp).toPx(),
                pathEffect = if (listening && pitch !is Pitch.Live) dashed else null,
            )
            when (pitch) {
                is Pitch.Live -> {
                    val point = Offset(x, (size.height * pitch.position).coerceIn(radius, size.height - radius))
                    drawCircle(Board, radius + 2.dp.toPx(), point)
                    drawCircle(if (pitch.inTune) Green else Amber, radius, point)
                }
                is Pitch.Ghost -> {
                    val point = Offset(x, (size.height * pitch.position).coerceIn(radius, size.height - radius))
                    drawCircle(Board.copy(alpha = pitch.opacity), radius, point)
                    drawCircle(Muted.copy(alpha = pitch.opacity), radius - 1.dp.toPx().coerceAtMost(radius), point, style = Stroke(2.dp.toPx()))
                }
                null -> Unit
            }
        }
    }
}

@Composable
private fun Note(modifier: Modifier, string: StringView, listening: Boolean, toggle: () -> Unit) {
    val pitch = string.pitch
    val description = when {
        string.playing -> stringResource(R.string.playing)
        !listening -> null
        pitch is Pitch.Ghost -> stringResource(
            R.string.last_pitch,
            describeCents(pitch.cents, R.string.last_pitch_near_center),
        )
        pitch is Pitch.Live -> if (pitch.inTune) stringResource(R.string.in_tune)
            else describeCents(pitch.cents, R.string.near_center)
        else -> stringResource(R.string.not_heard)
    }
    val action = stringResource(if (string.playing) R.string.stop_tone else R.string.play_tone)
    Row(
        modifier
            .background(if (string.playing) Band else Board)
            .clickable(role = Role.Button, onClickLabel = action, onClick = toggle)
            .semantics { if (description != null) stateDescription = description },
        horizontalArrangement = Arrangement.spacedBy(3.dp, Alignment.CenterHorizontally),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            string.note,
            color = if (string.playing) Amber else Ink,
            fontWeight = FontWeight.SemiBold,
            style = MaterialTheme.typography.headlineSmall,
        )
        if (listening && pitch !is Pitch.Live) {
            Canvas(Modifier.size(13.dp)) {
                val dash = PathEffect.dashPathEffect(floatArrayOf(2.dp.toPx(), 2.dp.toPx()))
                drawCircle(Muted, size.minDimension * .4f, style = Stroke(1.dp.toPx(), pathEffect = dash))
                drawLine(Muted, center.copy(x = size.width * .3f), center.copy(x = size.width * .7f), 1.dp.toPx())
            }
        }
    }
}

@Composable
private fun describeCents(value: Float, centerLabel: Int): String {
    val cents = abs(value).roundToInt()
    return if (cents == 0) stringResource(centerLabel) else pluralStringResource(
        if (value < 0) R.plurals.cents_flat else R.plurals.cents_sharp,
        cents,
        cents,
    )
}

@Composable
private fun AudioIcon(speaker: Boolean) {
    val color = androidx.compose.material3.LocalContentColor.current
    Canvas(Modifier.size(24.dp)) {
        val u = size.width / 24
        val stroke = Stroke(1.8f * u, cap = StrokeCap.Round)
        if (speaker) {
            val body = Path().apply {
                moveTo(3 * u, 9 * u)
                lineTo(7 * u, 9 * u)
                lineTo(12 * u, 5 * u)
                lineTo(12 * u, 19 * u)
                lineTo(7 * u, 15 * u)
                lineTo(3 * u, 15 * u)
                close()
            }
            drawPath(body, color, style = stroke)
            drawArc(color, -42f, 84f, false, Offset(11 * u, 8 * u), Size(8 * u, 8 * u), style = stroke)
            drawArc(color, -42f, 84f, false, Offset(8 * u, 4 * u), Size(16 * u, 16 * u), style = stroke)
        } else {
            drawRoundRect(color, Offset(9 * u, 3 * u), Size(6 * u, 12 * u), CornerRadius(3 * u), style = stroke)
            drawArc(color, 0f, 180f, false, Offset(6 * u, 6 * u), Size(12 * u, 12 * u), style = stroke)
            drawLine(color, Offset(12 * u, 18 * u), Offset(12 * u, 21 * u), 1.8f * u, StrokeCap.Round)
            drawLine(color, Offset(9 * u, 21 * u), Offset(15 * u, 21 * u), 1.8f * u, StrokeCap.Round)
        }
    }
}
