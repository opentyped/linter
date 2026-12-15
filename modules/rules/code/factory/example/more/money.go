package more

type Money struct{ n int }

type Wallet struct{ n int }

func Total(wallets []Wallet) Money { return Money{} }

func Sum(wallets ...Wallet) Money { return Money{} }

func ByName(wallets map[string]Wallet) (*Money, error) { return nil, nil }

func Parse(text string) (*Money, error) { return nil, nil }
