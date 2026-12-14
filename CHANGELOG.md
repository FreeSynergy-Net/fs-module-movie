# Changelog

Version = tag.

## Unreleased

- Slice 2: the credits as rows (`rows@1.0.0`, scope `credits` or `credits:<movie id>`, kind `Credit`: person, roleName, characterName, movie); `ReleaseYear` becomes `ReleaseDate` (ISO 8601 reduced precision: year, month or day, never a made-up 1 January); the people of the samples come from the one table `data/people.toml` with the ids of the sample set of the person directory (0x40..0x57). Written with the help of Claude Sonnet 5.5 (Anthropic).
- First slice: the crate `fs-movie-module` (kinds `Movie` extends `CreativeWork` and `Credit`; roles as data; `MovieTitle` as a text object, `ReleaseYear`; credits hold a `PersonRef`; port `Movies` with `MemoryMovies`; twenty fictional sample movies as TOML data with the source id `movie.sample`; conformance kit behind the feature `conformance`) and the crate `fs-movie-service` (rows and single-record forms with schema.org field names, `movie.list`, `movie.get`, `movie.open`, catalog, texts en and de). Development patch by git rev to the 0.7.0 contracts, the rpc head, the module person and fs-kernel-types main. Written with the help of Claude Sonnet 5.5 (Anthropic).
