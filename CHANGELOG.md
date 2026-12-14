# Changelog

Version = tag.

## Unreleased

- First slice: the crate `fs-movie-module` (kinds `Movie` extends `CreativeWork` and `Credit`; roles as data; `MovieTitle` as a text object, `ReleaseYear`; credits hold a `PersonRef`; port `Movies` with `MemoryMovies`; twenty fictional sample movies as TOML data with the source id `movie.sample`; conformance kit behind the feature `conformance`) and the crate `fs-movie-service` (rows and single-record forms with schema.org field names, `movie.list`, `movie.get`, `movie.open`, catalog, texts en and de). Development patch by git rev to the 0.7.0 contracts, the rpc head, the module person and fs-kernel-types main. Written with the help of Claude Sonnet 5.5 (Anthropic).
