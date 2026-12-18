// Written by the tests of `linter`, from its Rust types.

export type Place = { 
/**
 * The layer, as the map's `layers` name it.
 */
layer: string, 
/**
 * The instance, from the root: a directory, or the file itself.
 */
instance: string, };

export type File = { path: string, lines: number, test: boolean, 
/**
 * Each layer it is in, outermost first.
 */
places: Array<Place>, cluster: number | null, };

export type Map = { name: string, 
/**
 * As the spec has them, the most generic first.
 */
layers: Array<string>, files: Array<File>, 
/**
 * From, to, how often, whether it is that very file: flat, for there are many.
 */
links: Array<number>, };
