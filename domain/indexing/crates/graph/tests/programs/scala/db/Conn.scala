package app
package db

class Conn

object Pool {
  def open(): Conn = new Conn()
}
