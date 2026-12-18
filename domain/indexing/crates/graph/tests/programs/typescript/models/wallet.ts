import * as conn from "../db/conn";
import { Conn } from "../db/conn";

export const LIMIT: number = 3;

export class Wallet {
  total: number;

  // Keeps it.
  save(conn: Conn, count: number): number {
    if (count > 1) {
      return 1;
    } else if (count > 0) {
      check(count);
    } else {
      check(2);
    }
    for (const step of [count]) {
      switch (step) {
        case 1:
          check(3);
          break;
        default:
          check(4);
      }
    }
    const twice = [(step: number) => check(step)];
    twice.at(5);
    7;
  }

  private hide() {}
}

function check(value: number) {
  conn.open();
}
