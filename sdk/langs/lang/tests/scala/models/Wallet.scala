package app.models

import app.db
import db.{Conn, Pool => pool}

object Rules {
  val LIMIT: Int = 3

  def check(value: Int): Unit = {
    pool.open()
  }
}

class Wallet {
  val total: Int = 0

  // Keeps it.
  def save(conn: Conn, count: Int): Int = {
    if (count > 1) {
      return 1
    } else if (count > 0) {
      Rules.check(count)
    } else {
      Rules.check(2)
    }
    for (step <- range) {
      step match {
        case 1 => Rules.check(3)
        case _ => Rules.check(4)
      }
    }
    val twice = (step: Int) => Rules.check(step)
    twice(5)
    7
  }

  private def hide(): Unit = {}
}
