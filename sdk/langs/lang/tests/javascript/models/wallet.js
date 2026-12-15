import * as conn from "../db/conn.js";
import { Conn } from "../db/conn.js";

export const LIMIT = 3;

export class Wallet {
  total;

  // Keeps it.
  save(conn, count) {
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
    const twice = [(step) => check(step)];
    twice.at(5);
    7;
  }

  #hide() {}
}

function check(value) {
  conn.open(Conn.name);
}
