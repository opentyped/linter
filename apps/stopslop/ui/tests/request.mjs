// Pass a getter for a page that can navigate. Register the returned reset with after().
export function installRequest(base = () => 'http://localhost') {
  const original = globalThis.Request;
  globalThis.Request = class extends original {
    constructor(input, options) {
      super(typeof input === 'string' ? new URL(input, base()) : input, options);
    }
  };
  return () => {
    globalThis.Request = original;
  };
}
