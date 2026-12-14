# fs-module-movie

The movie module: a movie is a kind of the base kind CreativeWork, and a credit (who did what in a movie) points to a person profile (a profile until it is matched to a real account) by reference, never to a record of its own. Programs reuse this module; it holds the movie data and its rules.

## Status

First slice (read only): the kinds `Movie` (extends `CreativeWork`; duration and genres on top) and `Credit` (a role entry that holds a reference to a person), the roles as data (director, actor, writer), the port `Movies` with a memory store and its conformance kit, twenty fictional sample movies as TOML data (source id `movie.sample`), and the service `fs-movie-service` (forms `rows@1.0.0` for movies and, by scope, for credits, and `single-record@1.2.0`; the release date keeps its precision; commands `movie.list`, `movie.get`, `movie.open`). Working version, only lightly tested, may change. Open items: CHECKLIST.md. Design and the schema.org mapping: DESIGN.md.

| crate | what |
|---|---|
| `fs-movie-module` | kinds, roles, values, port, memory store, samples (`data/`), conformance kit |
| `fs-movie-service` | `ModuleCore` adapter, forms, catalog, texts, composition root |

## Part of FreeSynergy

FreeSynergy is a family of programs that are free for everyone and keep your data yours. The documentation, the manifesto and the overall plan live in [fs-documentation](https://github.com/FreeSynergy-Net/fs-documentation).

## AI participation

This repo was prepared with the help of an AI assistant (Claude, by Anthropic). Texts and plans written by it are marked as such, and a person reviews what is published.
