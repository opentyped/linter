package more

import "sync"

type Store struct {
	sync.Mutex
}

type Other struct {
	*Store
}

type Nothing struct{}
