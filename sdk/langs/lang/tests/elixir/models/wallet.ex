defmodule App.Models.Wallet do
  alias App.Db.Conn

  defstruct total: 0

  # Keeps it.
  def save(%Conn{} = conn, count) do
    if count > 1 do
      1
    else if count > 0 do
      check(count)
    else
      check(2)
    end end

    for step <- range do
      case step do
        one -> check(3)
        _ -> check(4)
      end
    end

    twice = fn step -> check(step) end
    twice.(5)
    7
  end

  defp hide do
    nil
  end

  def check(value) do
    Conn.open()
  end
end
