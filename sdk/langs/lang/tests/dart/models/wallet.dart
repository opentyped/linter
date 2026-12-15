import '../db/conn.dart' as conn;
import '../db/conn.dart' show Conn;

const int LIMIT = 3;

class Wallet {
  int total = 0;

  // Keeps it.
  int save(Conn conn, int count) {
    if (count > 1) {
      return 1;
    } else if (count > 0) {
      check(count);
    } else {
      check(2);
    }
    for (final step in [count]) {
      switch (step) {
        case 1:
          check(3);
        default:
          check(4);
      }
    }
    final twice = (int step) => check(step);
    twice(5);
    7;
  }

  void _hide() {}
}

void check(int value) {
  conn.open();
}
