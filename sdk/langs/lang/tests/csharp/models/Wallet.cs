using App.Db;

namespace App.Models;

public class Wallet
{
    public const int LIMIT = 3;
    public int Total;

    // Keeps it.
    public int Save(Conn conn, int count)
    {
        if (count > 1)
        {
            return 1;
        }
        else if (count > 0)
        {
            Check(count);
        }
        else
        {
            Check(2);
        }
        foreach (var step in steps)
        {
            switch (step)
            {
                case 1: Check(3); break;
                default: Check(4); break;
            }
        }
        Twice twice = step => Check(step);
        twice(5);
        seven = 7;
    }

    private void Hide() {}

    static void Check(int value)
    {
        Conn.Open();
    }
}
