// Match Rust's Unicode White_Space, including U+0085 and excluding the byte order mark.
export function trimWhitespaceEnd(value: string) {
  let end = value.length;
  while (end && /\p{White_Space}/u.test(value.charAt(end - 1))) end--;
  return value.slice(0, end);
}

export function trimWhitespace(value: string) {
  return trimWhitespaceEnd(value).replace(/^\p{White_Space}+/u, '');
}

export function withoutWhitespace(value: string) {
  return value.replace(/\p{White_Space}/gu, '');
}
