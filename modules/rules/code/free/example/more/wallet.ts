export class Wallet {}

export function maybe(wallet?: Wallet) {}

export function other(wallet: Wallet = new Wallet()) {}

export const active = (wallet: Wallet) => wallet;
