mod wallet;

use wallet::{Saves, Wallet};

fn active(wallet: &Wallet) -> bool {
    true
}

fn close(wallet: wallet::Wallet) {}

fn compare(one: &Wallet, other: &Wallet) {}

fn all(wallets: &[Wallet], maybe: Option<Wallet>) {}

fn many(wallets: Vec<Wallet>) {}

fn text(text: &str) {}

fn elsewhere(word: &word::Word) {}

fn anything(saves: &dyn Saves) {}

impl Wallet {
    fn own(&self) {}

    fn join(other: &Wallet) {}
}

fn second(wallet: &Wallet, _: u32) {}
