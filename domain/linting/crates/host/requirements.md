# What the host must do

It runs the checks of arch.spec over one repository, each rule a module built apart, gives each rule what it may know and nothing more, and makes one list of what is wrong.

## What it is given

- **The repository, as read**: its root; each file by its path from there, with its language if any, whether it is a test, the line it stops parsing at, and its comments, each with its line, its text and the lines it is about; the declarations, syntax and names of the code, each name with where it leads; the packages, their manifests and workspaces; the files arch.spec ignores; the files Git does not track yet.
- **The spec**: layers (name, paths, layers inside, level, line), languages, rules (name, line, the commands each may run), checks (rule, settings, the layer it is in, `except` globs, line), `ignore` and `tests` globs.
- **Each rule's module**, as the lock has it, and **whether programs may run**: who does not trust the repository yet asks that nothing of it runs.

## What it gives back

1. **Of a module alone**, for `describe`: what it says of itself. It is asked with no repository and can reach nothing; a module that is no rule is refused: "is not a rule".
2. **Of a check**: findings, each with a path (file or directory; `.` is the whole repository), a line when it is about one, the rule, what is wrong, how to fix it, and the line of arch.spec that asked (0 when none did). In lists: those to fix; those let stand, by `except` or comment; the rules not asked because they run programs. The list of accepted findings it leaves empty: who keeps them fills it.
3. **Narrowed to paths**, in every list: a finding stays when its path is one asked, is inside one, or holds one (`web` stays when `web/app.ts` is asked); findings on arch.spec always stay; no paths, `.` or the root keep all.
4. **Where a file is, for layers**: its path, and whether its language makes a file one with the directory of its name, as `wallet.rs` is the module `wallet`, which the layer path `wallet` has.

## What a rule is given

Per check: its settings; its layer, as the names of it and those around it, outermost first (none at the top); the layers beside it, itself among them, and those inside each, as paths (`runtime`, `runtime/host`); the layers inside it (all, at the top); the instances of the layer that hold a file, directories or files its path matched (`""`, the root, at the top); its files; of those, the code, in a language and not tests; of those, what Git does not track.

Then, on asking:

- **Of a path**: whether it is in a language; whether it is there (an ignored file is); the module it is part of, its directory where a directory is one module (`pkg/wallet/a.go` is `pkg/wallet`, a file at the root `.`), else itself; its layers, outermost first, each with instance and level (standard library, external, domain, entrypoint). A path that is no file is placed as written.
- **Of code**: a file's declarations, and a declaration's members: number, parent, name, kind, qualified path, line, length, public or not, parameters with the type each names, return type, the type it makes, what it is of, its owner, what it implements, attributes, the modules around it. A file's syntax pieces: shape, parent, lines, text, declaration. Its names: line, text, where each outer part ends (`std`, `std::io`, `std::io::Read`), whether an import, the names it came through, where it leads, the declaration it reaches when known.
- Whether a file's language tells every declaration of a kind, every field say; a file in no language does, having none. Whether any language here has a kind at all.
- **Of packages**: a file's package, by manifest, and whether each dependency there says the name code calls it by. A manifest's needs: that name, whether renamed, package, version (unsaid, unknown, as written), purpose (use, build, peer, development), optional or not, source (registry, this project, the workspace, a directory, an address, a named workspace, unknown), line. What a manifest or workspace takes instead. What the workspaces a manifest inherits from offer, by name.
- **To run a command** in a directory: exit status, output and errors, as text.

## The rules it keeps

- A rule sees what it is sent and the repository's files, which it reads and cannot change. Its error stream reaches the person; nothing else it writes goes anywhere.
- It runs a command only as arch.spec lets it, word by word: `run "cargo fmt"` lets `cargo fmt --all --check` run, not `cargo clippy`, which is refused: "the spec does not let this rule run `cargo clippy`".
- The directory is inside the repository: `../x` and `/tmp` are refused; `""` is the root. A program with a `/` is a file of the repository, looked for in the directory and each one above it to the root: `node_modules/.bin/eslint` asked in `web/app` is `web/node_modules/.bin/eslint`. One without is what the system runs by that name. Ended by a signal, its status is -1; bytes that are no text are replaced.
- A permission is used once the rule asks for the command, run or not. A rule that ran and never asked for one gets a finding: "lets `eslint` run `npx eslint`, which it does not". One that never ran is not judged so.
- When programs may not run, no rule that may run one runs: each is listed as not asked.
- A check whose layer has no file does not run.
- One check that fails fails all, with where: `arch.spec:12: tree: …`. Of several, the first in the spec is told, every time. Checks may run at once; the result is the same in any order.
- A module built for another version of the linter is refused: `linter upgrade` takes this one's, and a rule of one's own is built again.
- Test code is no rule's: a test in a source file is in none of its declarations, pieces or names, and the pieces left are numbered again. A path that is no file, or a declaration there is not, has nothing.
- A name leads to a file; an outside package, by name; the standard library, by its root (`std`); nothing known; or what several files write together. Of those, the rule gets one file for each innermost layer instance they are in, and one for all in no layer, the same every time.
- What a manifest needs only indirectly is not given: it is there to be named, and nothing is said of it.
- A rule's finding with no path is of `.`; one of arch.spec is at the check's line.
- A finding an `except` of its check matches is let stand. An `except` glob that lets nothing stand gets a finding: "`legacy/**` covers nothing". One that names a code file exactly gets one too: the file can say so itself.
- A `linter:allow` comment is one whose first line starts, after its marks, `linter:allow`, the word ending there (`linter:allowed` is none), then names rules apart by commas or spaces, then `--` and why. It lets off the findings of the rules it names, in its file, in the lines the comment is about; with `-file` all of them, those with no line too. A finding is let off once. A comment that names no rule, names one arch.spec has not, or does not say why gets a finding; so does one that lets a rule off where it finds nothing ("lets `copies` off, which finds nothing here"), unless that rule was not asked.
- A finding its rule says is firm, neither an `except` nor a `linter:allow` comment lets stand: it is one to fix whatever covers it, and what would have covered it covers nothing. It is sent as firm, so that what was accepted does not cover it either.
- A file that stops parsing gets a finding at that line, or on the whole file: "does not parse from here: that part is not checked".
- What in the spec does nothing gets a finding at its line: an `ignore` or `tests` glob that matches no file; a layer path where nothing is; a language with no file and no manifest; a rule no check uses.
- Of two layers beside each other that match a file, the first has it; the later is told at its line, once a pair: "`apps` and `domain` both have apps/x.rs and 3 more".
- The findings to fix are in one order, by path, then line; two that are the same are one.

## What is not required

- Judging what was accepted, or whether arch.spec is in its one form: others do.
- An order of the findings let stand.
- A limit on a rule's time or memory: nobody asks for one.
