export class Money {}

export class Wallet {}

export function total(wallets: Wallet[]): Money {
  return new Money();
}

export const maybe = (wallet: Wallet | null): Money => new Money();

export const parse = (text: string): Money => new Money();
