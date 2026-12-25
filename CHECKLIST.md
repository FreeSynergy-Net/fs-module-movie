# Checklist: fs-module-movie

Idea: module-movie = the kinds Movie and Credit (Movie extends CreativeWork; credits refer to person or group profiles; one person is always one person).

These are the open items for this repo.

- [x] MV-3: kinds Movie and Credit (person/group profile refs), role registry as data - first slice done 2026-12-14 (read only: kinds, roles as data, port `Movies` with memory store and kit, 20 fictional sample movies, service with forms rows + single-record and `movie.list`, `movie.get`, `movie.open`); open items below
- [x] licence files like the sibling repos (2026-12-14)

## Open after the first slice

- [x] Before the first tag (T1, T2): the sheet is served by host `>= 0.3` (0.2.0 has no `owned` sheet key); a kit row against the REAL host: `update` with an added and a removed credit writes both, a stale `expect` writes nothing. (22.12.2026: kit on host 0.3.3 green, 38 rows incl. part.update-adds-removes and part.stale-expect-writes-nothing; host line now >= 0.3.3)
- [x] Before the first tag (T3): the 20 sample movies show again through the shipped shelf of the object host (ONE shared card at fs-kernel-object-host, owner C5, with picture, sound and task); the samples stay a read-only set, never seeded into the person's store; no interim seeding code. (22.12.2026: root samples.toml in the host shape, sample start runs on host 0.3.3; English-only, see the next line)
- [ ] Credit.person targets `Person` (a studio credit waits for the host card that names which targets accept sample people, C5); the 20 samples are English-only and use full dates until the CreativeWork basics `name`/`description` become line/prose in the blueprint (then restore the German texts from `data/samples.de.toml`).
- [ ] Credits resolved to display names: the module person gives the name of a profile; today the `person` column of the credits rows and the `director`, `actor` and `author` values are references (slice 2 made the credits rows of their own).
- [ ] Group and organisation credits (studio, production company) with their own roles (producer, composer, cinematographer ...): new entries of `data/roles.toml`, no code.
- [x] The release date keeps its precision: `datePublished` is a year, a month or a day (ISO 8601 reduced precision), a year stays a year (2026-12-14, slice 2).
- [ ] A partial date as a type in fs-kernel-types (year / month / day precision): `ReleaseDate` of this module is the interim; take the shared type when it exists.
- [ ] Reader's language chain from the connection instead of the fixed `en` for titles and synopses; German synopses for the samples.
- [ ] Posters and trailers as media objects (waits for the media variants of fs-kernel-types); import of foreign movie data keeps its source licence.
- [ ] K1 before the tag, BLOCKED on the interfaces owner: the 24 sample people (slug, display name, n = 0x40..0x57, see REPORT-slice2) move to the sample set of fs-person-directory (`sample()`, `sample_ref(n)`, `sample_name`; after the 0.7.0 tag, confirm the id range); then delete the `name` column of `data/people.toml` (the movie samples already point at the ids).
- [ ] Before the first tag (T5): `catalog/forms.json` (the old forms of the read-only service) is decided with C5 and forms: does the host read it, or do the forms come from the sheet.
- [ ] Upstream card for the module conformance kit: a read-command row (a read command changes nothing, answers by the declared kind, and a read of a `rows` scope that the module does not know is refused with `unknown-scope`), so every module is checked the same way.
- [ ] Remove the DEV PATCH block of Cargo.toml and take registry versions once fs-kernel-types 0.1.12 (the base kinds) and the 0.7.0 line are tagged.
- [ ] Before the first tag (T4): the release caller is in library mode (no package) and the semver workflow has no version pin (done 22.12.); metainfo and the package kind for a sheet-only module are still open; a sheet-only module package (no own binary) is built the way the host's package kind says. First CI run on the branch head (fmt, clippy, tests, the windows job).

Prepared with the help of an AI assistant (Claude).
- [x] 15.12. Release caller (Windows build + smoke test, model fs-module-group `release.yml`) for movie: the 0.0.1 tag publishes `fs-movie-module` only; the program package of `fs-movie-service` comes with the caller (0.0.2). Done 2026-12-16 (caller present; `catalog/settings.toml` added in 0.0.2).
- [ ] 21.12. First CI run on the branch head · fmt, clippy, tests and the windows job
- [ ] 21.12. Full release date where the day is known · Year stays the default
- [ ] 21.12. Group and organisation credits with roles · Studio, production company, producer, composer and so on as new data rows, no code
- [ ] 21.12. Movie module cards N1 and N2 · N1 u8 and refused duplicate number; N2 credits scope gathers the whole store
- [ ] 21.12. Movie module recipe item MV-3 · Movie item MV-3 waits for the module trait round
- [ ] 21.12. movie.create, movie.edit, movie.delete and credit add and remove · With the expected revision, as in fs-module-document
- [ ] 21.12. Movies module slice 2 landed, program next · The movies program is the next package; schema.org format marked as unverified (started)
- [ ] 21.12. Posters and trailers as media objects · Waits for the media variants of fs-kernel-types; foreign data keeps its source licence
- [ ] 21.12. Reader's language chain · Titles and synopses use a fixed en; use the connection's language chain; German samples
- [ ] 21.12. Remove the DEV PATCH block · Registry versions once fs-kernel-types 0.1.12 and the 0.7.0 line are tagged
- [ ] 21.12. Show credits as display names · Director, actor and author values are references; the person module gives the name
- [ ] 25.12. Package layout of the sample set (the host repo fs-kernel-object-host, `sample_set`): the host's sample start reads `<module folder>/samples.toml` NEXT TO `catalog/` (bounded trusted-path read, in-memory store of that process only); here `samples.toml` is at the repo root, so the module package must install it at the module folder root (spec side: fs-lib-package-spec), and a package check should fail a sheet module whose package lacks it; the real start never seeds, the empty state stays empty
- [ ] 25.12. `data/samples.de.toml` is a second file; the host has no per-language sample file (test TS-12: text values may be `{ en, de }` per field): merge the German synopses and titles into `samples.toml` as `{ en, de }` values and delete the second file
