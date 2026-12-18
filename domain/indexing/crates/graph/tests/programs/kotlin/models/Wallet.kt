package app.models

import app.db.Conn

const val LIMIT: Int = 3

class Wallet(private val owner: String) {
    val total: Int = 0

    // Keeps it.
    fun save(conn: Conn, count: Int): Int {
        if (count > 1) {
            return 1
        } else if (count > 0) {
            check(count)
        } else {
            check(2)
        }
        for (step in steps) {
            when (step) {
                1 -> check(3)
                else -> check(4)
            }
        }
        val twice = { step: Int -> check(step) }
        twice(5)
        seven = 7
    }

    private fun hide() {}

    fun check(value: Int) {
        Conn.open()
    }
}
