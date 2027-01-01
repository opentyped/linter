/** Counts by package in first-seen order. */
export class PackageCounts {
  private readonly totals = new Map<string, number>();

  add(home: string, count: number) {
    this.totals.set(home, (this.totals.get(home) ?? 0) + count);
  }

  /** The first package wins a tie, even if its final total arrived last. */
  most() {
    let best: { name: string; count: number } | undefined;
    for (const [name, count] of this.totals) {
      if (!best || count > best.count) best = { name, count };
    }
    return best;
  }
}
