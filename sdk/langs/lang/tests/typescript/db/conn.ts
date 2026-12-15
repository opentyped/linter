export class Conn {}

export function open(): Conn {
  return new Conn();
}
