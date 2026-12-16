export class Conn {}

export function open(): Conn {
  return new Conn();
}

export const { near, deep: far, size = 1, ...rest } = new Conn();
export const [first] = [open];
