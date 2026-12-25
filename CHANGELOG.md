# Changelog

Version = tag.

## Unreleased

## 0.1.0

Working version, only lightly tested, may change.

- Removed: the crate `fs-movie-module` (it only carried the sheet text and the data files by `include_str!`): the module is a data package now, `catalog/commands.json` is generated at package time by `fs-blueprint` from `commands.toml` and is not committed (module data mode, stop rule 3). The data files moved from `crates/fs-movie-module/data/` to `data/`. The crate is not published again; nothing else depended on it (checked: the program fs-movies, the tool catalog and the host tests).
- The release caller builds a sheet package (kind module, no binary); the semver workflow is gone with the crate (the sheet compatibility check `fs-blueprint commands --compare` takes its place).
- Changed (behaviour): a credit names a PERSON (`Credit.person` targets Person; a studio credit waits for the host card on sample people). The 20 sample movies sit in `samples.toml` at the package root in the host's shape, English-only with full dates until the CreativeWork basics `name`/`description` are line/prose (the German originals stay in `data/samples.de.toml`).
- Removed: the build files a data package does not use (`.cargo/config.toml`, `.config/nextest.toml`, `.fs-rules.toml`); the repo has no Cargo, no test run and no Rust rules to check (AI-assisted by Claude Sonnet 5.5).
- Fixed: `metainfo.xml` named the provided contract `movie@0.0.1`; it names `movie@0.1.0`, the contract version of the sheet.
- Written with AI help, Claude Sonnet 5.5.

## 0.0.3

Working version, only lightly tested, may change.

- The module is a sheet (`commands.toml`) served by the object host: the kind `Movie` (a CreativeWork, with duration and genres) and its owned part `Credit` (a person by reference, a role from the table `data/roles.toml`, the part played). The service, the port, the memory store and the conformance kit of 0.0.2 are gone: the module has no code of its own.
- Changed (behaviour): `movie.list`, `movie.get` and `movie.open` are gone (the host has no word for them; the forms `rows` and `single-record` are the read way). The write words create, update, delete, restore and purge are new. Credits are written with their movie by `update`.
- Changed (behaviour): the 20 sample movies are not served until the host ships sample records (a card at the host); the data stays in `data/`.
- Written with AI help, Claude Sonnet 5.5.

## 0.0.2

Working version, only lightly tested, may change.

- The empty declaration `catalog/settings.toml` is added: without it the release run of the tag `v0.0.1` failed at packaging, so no program package of 0.0.1 exists. The release caller is in the repo (the 0.0.1 note saying there was none was wrong). No change of behaviour. Written with AI help, Claude Sonnet 5.5.
- The CI and release callers use fs-tool-release `cd628b65`.

## 0.0.1

- `fs-movie-service` is `publish = false` (composition root; it embeds `catalog/` files that lie outside the crate). Only `fs-movie-module` goes to the registry. The module has no release caller yet (only check, semver, windows), so this tag publishes the module crate only; the program package comes with the release caller (card for 0.0.2). Written with AI help, Claude Sonnet 5.5.

Working version, only lightly tested, may change.

- Pin only (written with AI help, Claude Sonnet 5.5): fs-rpc, fs-kernel-rights, fs-kernel-service-kit and fs-kernel-service-shell are taken from the registry at 0.7.0 (fs-kernel-interfaces 0.7.0 already was); the git-rev dev patch of the contracts is gone; fs-kernel-types 0.1.13 from the registry (base kinds included); MSRV 1.95. The module person comes from the registry at 0.7.0 too. No change of behaviour.
- Slice 2: the credits as rows (`rows@1.0.0`, scope `credits` or `credits:<movie id>`, kind `Credit`: person, roleName, characterName, movie); `ReleaseYear` becomes `ReleaseDate` (ISO 8601 reduced precision: year, month or day, never a made-up 1 January); the people of the samples come from the one table `data/people.toml` with the ids of the sample set of the person directory (0x40..0x57). Written with the help of Claude Sonnet 5.5 (Anthropic).
- First slice: the crate `fs-movie-module` (kinds `Movie` extends `CreativeWork` and `Credit`; roles as data; `MovieTitle` as a text object, `ReleaseYear`; credits hold a `PersonRef`; port `Movies` with `MemoryMovies`; twenty fictional sample movies as TOML data with the source id `movie.sample`; conformance kit behind the feature `conformance`) and the crate `fs-movie-service` (rows and single-record forms with schema.org field names, `movie.list`, `movie.get`, `movie.open`, catalog, texts en and de). Development patch by git rev to the 0.7.0 contracts, the rpc head, the module person and fs-kernel-types main. Written with the help of Claude Sonnet 5.5 (Anthropic).
