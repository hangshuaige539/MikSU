package io.milksu.manager.ui.util

// Single-quote a value for safe interpolation in a POSIX shell.
internal fun String.shellQuote(): String = "'" + replace("'", "'\\''") + "'"
