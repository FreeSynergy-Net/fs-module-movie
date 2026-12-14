# Checklist: fs-module-movie

Idea: module-movie = the kinds Movie and Credit (Movie extends CreativeWork; credits refer to person or group profiles; one person is always one person).

These are the open items for this repo.

- [x] MV-3: kinds Movie and Credit (person/group profile refs), role registry as data - first slice done 2026-12-14 (read only: kinds, roles as data, port `Movies` with memory store and kit, 20 fictional sample movies, service with forms rows + single-record and `movie.list`, `movie.get`, `movie.open`); open items below
- [x] licence files like the sibling repos (2026-12-14)

## Open after the first slice

- [ ] `movie.create`, `movie.edit` and `movie.delete`, and the commands to add and remove a credit (with the expected revision, as in fs-module-document).
- [ ] Store over fs-objects (crate `fs-movie-store`, a second implementation of the port `Movies`, run by the conformance kit); the service runs on the memory store seeded with the samples until then.
- [ ] Credits resolved to display names: the module person gives the name of a profile; today `director`, `actor` and `author` values are references.
- [ ] Group and organisation credits (studio, production company) with their own roles (producer, composer, cinematographer ...): new entries of `data/roles.toml`, no code.
- [ ] The release year as a full `datePublished` date where the day is known; the year stays the default.
- [ ] Reader's language chain from the connection instead of the fixed `en` for titles and synopses; German synopses for the samples.
- [ ] Posters and trailers as media objects (waits for the media variants of fs-kernel-types); import of foreign movie data keeps its source licence.
- [ ] Remove the DEV PATCH block of Cargo.toml and take registry versions once fs-kernel-types 0.1.12 (the base kinds) and the 0.7.0 line are tagged.
- [ ] First CI run on the branch head (fmt, clippy, tests, the windows job).

Prepared with the help of an AI assistant (Claude).
