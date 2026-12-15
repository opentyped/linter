<?php

class Store {
    public function __construct(private string $db) {}
}

class Nothing {
    public function __construct(string $db) {}
}
