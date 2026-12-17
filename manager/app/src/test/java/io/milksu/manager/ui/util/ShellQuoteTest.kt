package io.milksu.manager.ui.util

import org.junit.Assert.assertEquals
import org.junit.Test

class ShellQuoteTest {
    @Test
    fun quotesShellArguments() {
        assertEquals("''", "".shellQuote())
        assertEquals("'a b'", "a b".shellQuote())
        assertEquals("'a'\\''b'", "a'b".shellQuote())
        assertEquals("'a\nb'", "a\nb".shellQuote())
    }
}
