<?php

namespace App\Db;

class Conn
{
}

function open(): Conn
{
    return new Conn();
}
