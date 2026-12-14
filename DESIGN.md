# Design

Pattern: Adapter. The module binds the form source (`page`, `invoke`) to the port `Movies`; the movies live behind the port.

- Two crates. `fs-movie-module` holds the logic and no door: the kinds `Movie` and `Credit`, the roles (data), `MovieId`, `MovieTitle`,
  `ReleaseYear`, the port `Movies` with a memory store, the sample loader and the conformance kit (`kit::run`, feature `conformance`).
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
| release year | `datePublished` (a year as text) | forms, rows (column) |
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
The form `rows@1.0.0` lists the movies.

## Sample data

ONE set, `data/samples.toml`, with the source id `movie.sample` (`SAMPLE_SOURCE`): 20 fictional movies and the 24 fictional people of
their credits. Programs point to the source id and ship no copy. The names of the people are sample data for the module person; the
movies hold only the references. Licence of the samples: written for FreeSynergy, CC0 1.0. No call leaves the machine.

- Not in this slice: create, edit, delete; the store over the object model; posters and trailers; import of foreign data.
- Texts are words in `texts/` (en, de), packed by the packer of fs-tool-release; icons are not in this repo.
