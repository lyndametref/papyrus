---
id: TECH-007
title: "Content Models and Field Schema"
created_date: '2026-11-27T20:35:36Z'
updated_date: '2026-11-28T12:58:40Z'
labels: []
references:
  - REQ-005
  - REQ-005.001
  - REQ-005.008
  - REQ-005.015
  - REQ-007.004
status: verified
---
# TECH-007 Content Models and Field Schema

## Description
Covers the three document models, the identifier shape and field schema of each model, field storage locations, kinds, required and verb rules, sequence order, engine-owned keys, and the single-writer rule. Excludes configuration entry keys and defaults, the Seed, and command dispatch.

## One Model per Type

- Every document type declares exactly one model: `simple-record`, `grouped-record`, or `formatted-record`.
- An omitted model is `simple-record`; an unknown value is rejected.
- Any configured type may declare any of the three models.
- The model fixes the identifier shape, the number of records, the body format, where state is stored, and whether role field sets apply.
- The model adds, removes, renames, and reshapes no status and introduces no per-type lifecycle.

## simple-record

- One record per plain identifier.
- The body is Markdown and consists of the type's field sequence, which may be empty.
- A `simple-record` type that omits `fields` has one optional multiline `content` field stored directly in the body without a heading.
- A record carries the general front matter; `status` is front-matter data.
- The type declares one top-level field sequence and no role block.

## grouped-record

- A group record has a plain identifier; a member record has a dotted identifier that names the owning group's sequence.
- A member belongs to exactly one group, and a group holds only members of its own document type.
- The type declares a `group` role and a `member` role, each with its own field sequence and independent order.
- A top-level field sequence on such a type is rejected.
- A record carries the fields of its own role.
- The owning group is the reserved front-matter key `group`. The engine alone writes and maintains it; it is not a field, no option sets it, and a member's group link cannot change after creation.
- Archiving or deleting a group changes no member's file, status, or identifier.

## formatted-record

- One record per plain identifier, with an HTML body.
- The type declares no field sequence and the record has no YAML front matter.
- Status and references live in an HTML metadata comment; the comment carries exactly these keys: `status`, `references`.
- The record title is the content of the HTML `<title>` element; it is not a metadata-comment key.
- Both keys are engine-owned record data; neither is a field, a CLI field option, or a configuration key.
- The states are exactly `draft` and `approved`; a new record starts `draft`.
- The states are set only by the requirement-defined verbs `approve` (from `draft`) and `draft` (from `approved`); there is no generic `status` verb and no `--status` edit option.
- Archiving is a file move into `archive/`, not a status value: it is allowed from `draft` or `approved` and changes no status.
- Papyrus does not version a record.


## Field Specification

A field declares:

- `key` — stable identifier of the field.
- `heading` — optional body heading. Without one, the field is metadata-only and its field key is its front-matter key, except the default `content` field of a `simple-record` entry that omits `fields`.
- `option` — the CLI option, defaulting to the key in kebab case.
- `name` and `help` — presentation text.
- `kind` — `text`, `multiline`, or `list`.
- `required` — whether the field must be supplied.
- `verbs` — a subset of `create` and `edit`.

A field has no per-field order; sequence position is the only order.

## Storage and Kinds

- A field is stored under exactly one location: a body heading, its key as a front-matter key, or, for the default `content` field only, the record body directly without a heading.
- A body field with a heading occupies one heading section of the record body.
- The default `content` field of a `simple-record` entry that omits `fields` is stored directly in the record body without a heading; it is the only body field without a heading.
- A front-matter field occupies one key of the record's YAML front matter.
- A `multiline` field accepts `-` to read its value from standard input.
- A `list` field holds a list; each command-line occurrence appends one item.

## Required and Verb Rules

- A required field must be supplied on create and may be changed, but not cleared, on edit.
- An optional field may be supplied or cleared.
- A create that omits a required field, and an edit that clears one, is rejected with one validation outcome and writes no file.
- A field contributes an option only on the verbs it declares. A field whose verbs exclude `edit` is never writable after creation; a field whose verbs exclude `create` has no create option.
- Field values are applied by the engine; no field sets `status`.

## Sequence Order

- A field's position in its sequence is its order in the record body, in the command line and help, and in the browser form.
- A `grouped-record` type has two independent orders, one per role.
- Adding or changing a field is a configuration file edit, not a code change.

## Engine-Owned Keys

- `group` — owning-group link of a member record.
- `title` — record title, never a field.
- `status` — lifecycle state, written only by the status paths; archiving changes no status.
- The `formatted-record` metadata keys listed in the formatted-record section.
- General metadata such as labels and references is carried by the record and is not a field.

## Single Writer

- Content changes are computed by the engine as operations: set a front-matter key, set or clear a body section, set the heading title, or change the model-specific group and metadata state.
- One writer applies those operations atomically.
- A patch that changes nothing writes no file.
- No per-type module, table, or code path defines a document type's model, fields, or verbs.
