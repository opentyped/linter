from ..db import conn
from db.conn import Conn

LIMIT: int = 3


class Wallet:
    total: int

    # Keeps it.
    def save(self, conn: Conn, count: int) -> int:
        if count > 1:
            return 1
        elif count > 0:
            check(count)
        else:
            check(2)
        for step in range_of:
            match step:
                case one:
                    check(3)
                case _:
                    check(4)
        twice = lambda step: check(step)
        twice(5)
        7

    def _hide(self):
        pass


def check(value: int):
    conn.open()
