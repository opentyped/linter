export class Store {
  constructor(private db: string) {}
}

export class Reads {
  constructor(readonly db: string) {}
}

export class Nothing {
  constructor(db: string) {}
}

export class Missing extends Error {}
