package conn

type Conn struct{}

func Open() Conn {
	return Conn{}
}

func again() {
	Open := Open()
	_ = Open
}

func never() {
	Open := func() Conn { return Conn{} }
	Open()
}
