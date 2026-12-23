package alasdaircooper.tuner

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val greeting = readGreeting()
        setContent {
            MaterialTheme {
                Surface {
                    Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                        Text(greeting, style = MaterialTheme.typography.headlineMedium)
                    }
                }
            }
        }
    }

    private fun readGreeting(): String {
        val core = CoreFfi()
        try {
            val requests = Requests.bincodeDeserialize(
                core.update(Event.INITIALIZE.bincodeSerialize()),
            )
            check(requests.value.any { it.effect is Effect.Render })
            return ViewModel.bincodeDeserialize(core.view()).greeting
        } finally {
            core.close()
        }
    }
}
