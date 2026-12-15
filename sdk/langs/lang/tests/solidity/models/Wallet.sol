import * as db from "../db/Conn.sol";
import {Conn} from "../db/Conn.sol";

uint constant LIMIT = 3;

contract Wallet {
    uint public total;

    // Keeps it.
    function save(Conn conn, uint count) public returns (uint) {
        if (count > 1) {
            return 1;
        } else if (count > 0) {
            check(count);
        } else {
            check(2);
        }
        for (uint step = 0; step < count; step++) {
            check(3);
        }
        check(5);
        7;
    }

    function hide() private {}
}

function check(uint value) pure {
    db.open();
}
