// Written by the tests of `linter`, from its Rust types.

export type Told = { path: string, lines: number, test: boolean, 
/**
 * Each layer it is in, outermost first, and which of its directories.
 */
places: Array<[string, string]>, cluster: number | null, };

export type Sent = { name: string, 
/**
 * As the spec has them, the most generic first.
 */
layers: Array<string>, files: Array<Told>, 
/**
 * From, to, how often, whether it is that very file: flat, for there are many.
 */
links: Array<number>, };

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
spec: number, };

export type Report = { 
/**
 * What has to be fixed, by path.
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
