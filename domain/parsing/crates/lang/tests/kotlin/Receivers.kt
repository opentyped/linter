package app.models

fun note(text: String) {}

fun sure() {
    note("here")
}

fun lambda() {
    buildString { note("whose?") }
}

fun StringBuilder.receiver() {
    note("whose?")
}
