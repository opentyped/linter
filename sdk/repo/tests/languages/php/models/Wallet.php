<?php

namespace App\Models;

use App\Db\Conn;
use function App\Db\open;

const LIMIT = 3;

class Wallet
{
    public int $total;

    // Keeps it.
    public function save(Conn $conn, int $count): int
    {
        if ($count > 1) {
            return 1;
        } elseif ($count > 0) {
            check($count);
        } else {
            check(2);
        }
        foreach ($steps as $step) {
            switch ($step) {
                case $one:
                    check(3);
                    break;
                default:
                    check(4);
            }
        }
        $twice = fn (int $step) => check($step);
        $twice(5);
        7;
    }

    private function hide() {}
}

function check(int $value)
{
    open();
}
