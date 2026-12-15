package app.models;

import app.db.Conn;

public class Wallet {
    public static final int LIMIT = 3;
    public int total;

    // Keeps it.
    public int save(Conn conn, int count) {
        if (count > 1) {
            return 1;
        } else if (count > 0) {
            check(count);
        } else {
            check(2);
        }
        for (int step : steps) {
            switch (step) {
                case ONE: check(3); break;
                default: check(4);
            }
        }
        Twice twice = step -> check(step);
        twice(5);
        seven = 7;
    }

    private void hide() {}

    static void check(int value) {
        Conn.open();
    }
}
