# Mnema desktop

A native desktop application that indexes folders of documents on your own machine and answers
questions over them with cited sources — without the archive ever being stored anywhere but your
own disk.

Rust core, Tauri shell, Svelte interface. macOS on Apple silicon is the delivery target; Linux
builds and runs the full test suite in CI but is not shipped.

## What it does

- **Watches folders.** You pick folders and masks in Settings; `.gitignore` rules are honoured.
  Changes on disk are picked up and re-read; a file that is gone leaves the index with it.
- **Reads** plain text, Markdown, HTML, PDF, DOCX, EPUB and XLSX. Pages of a PDF without a text
  layer, and pictures with text in them, are read by OCR through Apple Vision.
- **Searches** with two arms — lexical (SQLite FTS5) and vector (`sqlite-vec`) — fused into one
  ranking.
- **Answers** a question from the passages it found, with each claim anchored to a citation that
  opens the exact place in the source file.
- **Models** come either from OpenRouter, with the key kept in the OS credential store, or from a
  local model run on the machine through an MLX sidecar (`sidecar/mnema-mlx`, Apple silicon only).
- **A launcher** on a global shortcut asks the question; a tray icon shows what the indexer is
  doing.
- **Other agents** reach the same library through the `mnema` command: `mnema mcp` serves it as an
  MCP server; `search`, `passage`, `status` and `rescan` speak to the running app from a shell.

## From a question to a source

A keyword search can find an exact name or error message. A vector search can find a passage
that uses different words for the same idea. [Reciprocal rank fusion](crates/mnema-search/src/fuse.rs)
combines the two lists by rank, so their raw scores do not need to share a scale.

The [evaluation suite](crates/mnema-eval) includes [50 questions](crates/mnema-eval/questions.jsonl)
for comparing retrieval strategies. To see how coding agents access the same library, start with
the [MCP server](crates/mnema-cli/src/mcp.rs).

## The crates

| | |
| --- | --- |
| `mnema-core` | Types shared by every other crate, with no I/O of its own. |
| `mnema-index` | The only crate that knows SQL. SQLite with FTS5 and `sqlite-vec`. |
| `mnema-walk` | What is under a watched folder after the rules; the only crate that walks the disk. |
| `mnema-extract` | Document readers, OCR, and the Pdfium binding. |
| `mnema-pool` | The supervised extraction pool: files handed to worker processes. |
| `mnema-chunk` | Turns a page's blocks into the units that get embedded, searched and cited. |
| `mnema-ingest` | One file on disk becoming a citation someone can read. |
| `mnema-provider` | Talking to a model provider. |
| `mnema-embed` | The pass that finds what has no vector and fills it. |
| `mnema-search` | The two arms of search and the rule that fuses them. |
| `mnema-rag` | Turns retrieved passages into a cited answer. |
| `mnema-local` | Supervision of the MLX sidecar. |
| `mnema-secrets` | Provider keys in the OS credential store, never in the database. |
| `mnema-cli` | The `mnema` command and its MCP server. |
| `mnema-eval` | The instrument that judges whether search is useful. |
| `mnema-mock-provider` | A small HTTP server that misbehaves on purpose, for the tests. |

`src-tauri/` is the application shell, `ui/` its interface.

## Building

`docs/BUILD.md` is the full account — what a build machine needs, what the package contains, how
signing works and what it does not yet do.

One step comes before `cargo test`:

```sh
scripts/fetch-pdfium.sh   # vendors a pinned, checksum-verified Pdfium into vendor/
cargo test --workspace
```

The library is not committed: it is reproducible from a pinned release, with a per-platform
checksum in that script. A test in `crates/mnema-extract/tests/pdfium_binding.rs` fails when the
places that write the pinned build number down disagree.

The package is a disk image:

```sh
cargo tauri build              # target/release/bundle/dmg/Mnema_<version>_aarch64.dmg
scripts/verify-bundle.sh       # opens the image and checks what a user would drag out of it
```

The image is signed ad hoc and not notarised, so Gatekeeper refuses its first launch on another
Mac. After copying the application to `/Applications`, clear the quarantine flag:

```sh
xattr -dr com.apple.quarantine /Applications/Mnema.app
```

## A note on the comments

The comments carry more than usual, on purpose: they record what was measured and what a change
would cost, because most defects in this project were found by running rather than by reading.

Two kinds of reference in them point outside this repository. `§N` names a section of the design
document, and `D<n>` an entry in its decision ledger. That document is kept privately; the code
here is meant to stand without it, and a dangling reference is a citation, not a missing piece.

## Status and licence

This is unreleased software under active development. There is no versioned release yet: the
version is `0.0.0`, and the image is built from source.

The source is published to be read. It is **not** open source: see [`LICENSE`](LICENSE). All rights
are reserved, and no permission to use, modify or redistribute is granted by publication here.
