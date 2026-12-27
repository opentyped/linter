import assert from "node:assert/strict";
import { test } from "node:test";
import { runnerImport } from "vite";

test("code navigation posts one tagged query and reads the page directly", async (t) => {
  const original = globalThis.Request;
  globalThis.Request = class extends original {
    constructor(input, options) {
      super(typeof input === "string" ? new URL(input, "http://localhost") : input, options);
    }
  };
  t.after(() => {
    globalThis.Request = original;
  });
  const requests = [];
  const result = {
    files: [
      {
        path: "bank.py",
        items: [{ target: "bank.py:1", label: "charge()", role: "match", line: 1 }],
      },
    ],
    next: 1,
  };
  t.mock.method(globalThis, "fetch", async (request) => {
    requests.push([request.method, new URL(request.url).pathname, await request.json()]);
    return Response.json(result);
  });
  const {
    module: { read, follow },
  } = await runnerImport("./src/api/code.ts");
  const search = { mode: "code_search", query: "charge", within: "src", limit: 1 };
  const page = await read(search);
  assert.deepEqual(page, { query: search, result });
  await read(follow(page.result.files[0].items[0]));
  await read({ mode: "code_outline", targets: ["."], kind: "function", offset: page.result.next });
  await read({ mode: "code_impact", targets: ["bank.py:1"], depth: 2 });
  assert.deepEqual(
    requests,
    [
      { code_search: { query: "charge", within: "src", limit: 1 } },
      { code_expand: { targets: ["bank.py:1"] } },
      { code_outline: { targets: ["."], kind: "function", offset: 1 } },
      { code_impact: { targets: ["bank.py:1"], depth: 2 } },
    ].map((body) => ["POST", "/api/selections", body]),
  );
});
