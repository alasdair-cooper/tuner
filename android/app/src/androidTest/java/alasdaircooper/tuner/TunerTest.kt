package alasdaircooper.tuner

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import org.junit.Rule
import org.junit.Test

class TunerTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun displaysGreetingFromSharedCore() {
        compose.onNodeWithText("Hello, world!").assertIsDisplayed()
    }
}
