export { spawn as start } from "node:child_process";
export * from "node:child_process";

export const own = 1;

import { spawn } from "node:child_process";
export { spawn as run };

function local() {}
export { local as renamed };

export default { spawn: () => 1 };
