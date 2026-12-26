// Written by the tests of `linter`, from its Rust types.

export type Finding = { 
/**
 * Where: a file or directory, from the root.
 */
path: string, 
/**
 * The line, when it is about one.
 */
line: number | null, 
/**
 * The rule that says so.
 */
rule: string, 
/**
 * What is wrong.
 */
message: string, 
/**
 * How to fix it.
 */
hint: string | null, 
/**
 * The line of `arch.spec` that asks for it.
 */
spec: number, 
/**
 * Whether nothing lets it off: no `linter:allow` comment, no `except`, and nothing accepted.
 */
firm: boolean, };

export type Report = { 
/**
 * What has to be fixed.
 */
findings: Array<Finding>, 
/**
 * What is wrong, and was accepted: see `arch.accepted`.
 */
known: Array<Finding>, 
/**
 * What the spec or a comment lets stand.
 */
excepted: Array<Finding>, 
/**
 * The rules that were not asked, as they run programs: whatever they find is not here.
 */
unasked: Array<string>, };
