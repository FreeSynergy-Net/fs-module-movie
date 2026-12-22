# fs-module-movie

The movie module: a movie is a kind of the base kind CreativeWork, and a credit (who did what in a movie) points to a person profile (a profile until it is matched to a real account) by reference, never to a record of its own. Programs reuse this module; it holds the movie data and its rules.

## Status

The module is a sheet (`commands.toml`): the kind `Movie` (extends `CreativeWork`; duration and genres on top) with its owned part `Credit` (a role entry that holds a reference to a person, never a name). The object host serves its write words (create, update, delete, restore, purge) from the generated catalog (`catalog/commands.json`); credits are written with their movie by `update`. The module has no code of its own. The roles are data (`crates/fs-movie-module/data/roles.toml`).

Working version, only lightly tested, may change. The 20 sample movies (`data/samples.toml`, fictional, a read-only set) come back when the host ships sample records. Until then the list is empty. The read commands `movie.list`, `movie.get` and `movie.open` of 0.0.2 are gone: the forms `rows` and `single-record` are the read way.

| crate | what |
|---|---|
| `fs-movie-module` | the catalog, the roles and the samples as data, and the tests that read them |

## Part of FreeSynergy

FreeSynergy is a family of programs that are free for everyone and keep your data yours. The documentation, the manifesto and the overall plan live in [fs-documentation](https://github.com/FreeSynergy-Net/fs-documentation).

## AI participation

This repo was prepared with the help of an AI assistant (Claude, by Anthropic). Texts and plans written by it are marked as such, and a person reviews what is published.
