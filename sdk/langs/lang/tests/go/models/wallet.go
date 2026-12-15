package models

import "example.com/app/db"

const LIMIT int = 3

type Wallet struct {
	Total int
}

// Keeps it.
func (w *Wallet) Save(conn *conn.Conn, count int) int {
	if count > 1 {
		return 1
	} else if count > 0 {
		check(count)
	} else {
		check(2)
	}
	for step := range count {
		switch step {
		case 1:
			check(3)
		default:
			check(4)
		}
	}
	twice := func(step int) { check(step) }
	twice(5)
	_ = 7
}

func (w *Wallet) hide() {}

func check(value int) {
	conn.Open()
}
