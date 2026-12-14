# Design

Pattern: Adapter. The module binds the form source (`page`, `invoke`) to the port `Movies`; the movies live behind the port.

- Two crates. `fs-movie-module` holds the logic and no door: the kinds `Movie` and `Credit`, the roles (data), `MovieId`, `MovieTitle`,
  `ReleaseDate`, the port `Movies` with a memory store, the sample loader and the conformance kit (`kit::run`, feature `conformance`).
  `fs-movie-service` holds the door: `MovieCore` (`ModuleRead`, `ModuleCore`), the projection to records, the scope, the catalog and
  the binary. It is the one service of the module; the person "me" of the module person is the owner.
- Kinds. `Movie` EXTENDS `CreativeWork` (name, description, `datePublished`, language, licence come from the base) and adds only
  `duration` and `genre`. `Credit` extends `Object` and holds `person` (a reference), `roleName` and `characterName`. Nothing of a
  base kind is declared again.
- A credit holds a `PersonRef` and nothing else about the person: one person is always exactly one person. A person without an
  account is a written-down contact: a `PersonRef` of the art `Profile`, which the module person matches and attaches when the real
  account comes. The movie module has no name, no address, no copy.
- Roles are data (`data/roles.toml`, one entry per role, with the schema.org property it maps to), made only by the table `Roles`;
  there is no `match` over roles. A new role is a new entry and its words in `texts/`, and its field in the form.

## Vocabulary (schema.org)

| Our name | schema.org | Where |
|---|---|---|
| kind `Movie` | `Movie` (extends `CreativeWork`) | `kind.rs` |
| `name` (title, text object) | `name` | forms, rows |
| `description` (synopsis) | `description` | forms, rows (summary) |
| release date | `datePublished` (ISO 8601 with reduced precision as text: `1974`, `1974-05`, `1974-05-12`; a year stays a year, nothing makes up a 1 January) | forms, rows (column) |
| runtime | `duration` (ISO 8601, e.g. `PT1H52M`) | forms, rows (column) |
| genres | `genre` (one value each) | single-record |
| credit, role `director` | `director` | single-record, one value per credit |
| credit, role `actor` | `actor`; the part played is added as `<reference> as <part>` | single-record |
| credit, role `writer` | `author` | single-record |
| kind `Credit` | `Role` (`roleName`, `characterName`) | `kind.rs` |

A value of `director`, `actor` or `author` is the reference of the person (`urn:uuid:...`), never a name. The module person resolves it.

## Commands and forms

`movie.list` (cursor, limit), `movie.get` (id) and `movie.open` (id) are read only. `movie.open` answers the record
`<id>@credits`; the form `single-record@1.2.0` shows the movie without credits for the scope `<id>` and with them for `<id>@credits`.
The form `rows@1.0.0` lists the movies (scope `all`), and, as its second use chosen by the scope, the credits (the form catalog names a
form after its shape, not after a subject): scope `credits` for the credits of every movie, `credits:<movie id>` for one movie. The rows
are of the kind `Credit`: `person` (the REFERENCE of the person; the display name is the business of the module person and is not asked
yet, a card), `roleName` (the role as data), `characterName` (the part, when there is one) and `movie` (the title); the row id is
`<movie id>#<n>`. A credited person is a person PROFILE (art `Profile`) until it is matched to a real account: one person is always exactly
one person, and the module person does the matching.

## Sample data

ONE set, `data/samples.toml`, with the source id `movie.sample` (`SAMPLE_SOURCE`): 20 fictional movies. The 24 fictional people of their
credits are listed once in `data/people.toml` (slug -> number `n` of the sample entry of the person directory; reference
`urn:uuid:00000000-0000-7000-8000-<n as 12 hex digits>`, n = 0x40..0x57), the ONLY place the movie samples take a person id from. Their
display names stay there only until they move to the sample set of fs-person-directory (a card). Programs point to the source id and ship
no copy; the movies hold only the references. Licence of the samples: written for FreeSynergy, CC0 1.0. No call leaves the machine.

- Not in this slice: create, edit, delete; the store over the object model; posters and trailers; import of foreign data.
- Texts are words in `texts/` (en, de), packed by the packer of fs-tool-release; icons are not in this repo.
