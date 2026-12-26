/** JSON requests share the server's plain-text error contract. */
export async function request<T>(
  path: string,
  body?: unknown,
  method: "POST" | "DELETE" = "POST",
): Promise<T> {
  const response = await fetch(
    path,
    body === undefined
      ? { cache: "no-store" }
      : {
          method,
          headers: { "content-type": "application/json; charset=utf-8" },
          body: JSON.stringify(body),
        },
  );
  if (!response.ok) throw new Error((await response.text()) || response.statusText);
  return (await response.json()) as T;
}

export type Tool = {
  name: string;
  description: string;
  inputSchema: { properties?: Record<string, unknown>; required?: string[] };
};
