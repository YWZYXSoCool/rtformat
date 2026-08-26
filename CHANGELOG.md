# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `FormatBuilder` is now `Clone`. Because its slots only hold references, a
  clone is a shallow, allocation-free copy — useful when the same arguments
  need to be formatted more than once, since the `build` methods consume the
  builder.
- **Named arguments** `{name}`, via the `rformat!` `name = value` form and a
  new `FormatBuilder::named`. Named and positional placeholder channels are
  independent and may be mixed in one template (`{a} {0}`); a missing name
  yields the new `FormatError::NamedParameterNotFound`.
- **Pointers** `{:p}`, rendering the borrowed value's memory address
  (`0x` + lowercase hex). Output is nondeterministic (ASLR), so it is asserted
  for shape rather than exact value.
- **Hexadecimal debug** `{x?}` / `{X?}` for integers, which collapse onto the
  existing radix path (`{:#x?}` renders `0xff`, `{:010x?}` zero-pads).

### Changed (breaking)

- `FormatParam::visit` now yields `(Option<&str>, &dyn FormatArg)` instead of
  `&dyn FormatArg`: each argument carries an optional name. Tuple impls pass
  `None`; hand-written `FormatParam` impls must be updated. This unifies
  positional and named lookups behind one type-erased boundary.
- `FormatType` gained `Pointer`, `DebugLowerHex`, and `DebugUpperHex`
  variants; exhaustive external matches on it now need new arms. The
  `#[derive(FormatArg)]` impls need no change (unknown types still reject).
- The builder path now collects a small per-call `Args` (a `Vec` of
  trait-object references) to carry the two arg channels through rendering;
  output is unchanged and a single value-payload scratch buffer is still
  reused across all placeholders.
- Bumped the `syn` dependency in `rtformat-derive` from 2.0 to 3.0
  ([#2](https://github.com/YWZYXSoCool/rtformat/pull/2)). Public API and
  generated code are unchanged, so this is a `major` upgrade on the
  dependency itself but not on `rtformat`.
- Updated the CI `actions/checkout` from v4 to v7
  ([#1](https://github.com/YWZYXSoCool/rtformat/pull/1)). CI only; no
  effect on the crate.

## [0.1.4] - 2026-07-30

### Added

- `FormatBuilder::args`, which appends multiple positional arguments from
  any `IntoIterator` in one call — a shortcut for repeated `.arg(...)`
  when the values share one type.

### Changed

- Faster parsing and rendering: padding is written in batched chunks
  instead of one sink call per fill character, the non-numeric render path
  skips a redundant character count when no width is set, and spec parsing
  no longer allocates a `Vec<char>` and a `String` per placeholder. Output
  is unchanged (guarded by the differential tests).
- Added Criterion benchmarks (`cargo bench`) covering the one-shot and
  template-reuse paths, so future changes are checked for regressions.

## [0.1.3] - 2026-07-29

### Added

- Precompiled templates: `Template::parse` parses once and formats many
  times. Literal segments borrow from the template (zero-copy), and
  `arity()` reports the minimum argument count — counting both
  placeholder indices and `n$` width/precision references.
- Formatting into any `core::fmt::Write` sink (appending, not
  overwriting): `Format::try_write_to` / `write_to`,
  `Template::try_write_to` / `write_to`, and
  `FormatBuilder::try_build_to` / `build_to`.
- `FormatError::WriteFailed`, returned when a sink rejects a write.
- GitHub Actions CI: test matrix (Ubuntu/Windows/macOS × MSRV/stable/beta),
  a bare-metal `thumbv6m-none-eabi` build proving `no_std` support, and
  clippy/rustfmt lints.
- `rust-version = "1.88"` (MSRV) declared in both crates.

### Changed

- The rendering layer now writes to a sink and reuses a single scratch
  buffer across all placeholders of one call; padding no longer builds
  intermediate strings.
- All formatting paths (`rformat!`, `Format`, builder) share the
  `Template` parse + render pipeline.
- `FormatError` is now `#[non_exhaustive]`. Exhaustive matches on it
  need a wildcard arm.

## [0.1.2] - 2026-07-29

### Fixed

- Output divergences from `std::fmt`, found and now guarded by
  differential tests against `std::format!`:
  - the `0` flag always sign-aware zero-fills numerics, overriding
    fill/align (`{:<05}` on `42` renders `00042`, not `42···`);
  - integer precision is ignored, matching current std
    (`{:.5}` on `42` renders `42`);
  - `{:#X}` uses the lowercase `0x` prefix (`0xFF`, not `0XFF`);
  - `+` is never attached to NaN (`{:+}` on NaN renders `NaN`).
- `format()` / `build()` panic messages now report the actual
  `FormatError` instead of always saying "Insufficient parameters".

### Added

- `#![no_std]` support (requires `alloc`); `FormatError` implements
  `core::error::Error`.
- `FormatParam` implementations for tuples up to 16 elements (was 13).
- ~200 differential test assertions comparing `rformat!` against
  `std::format!` (`src/std_compat.rs`).

## [0.1.1] - 2026-07-29

Housekeeping release: removed `.vscode` from version control.

## [0.1.0] - 2026-07-29

Initial release: runtime string formatting with `std::fmt`-compatible
placeholder syntax — implicit/explicit positional arguments, format
types (`{:?}` `{:#?}` `{:x}` `{:X}` `{:o}` `{:b}` `{:e}` `{:E}`),
alignment and fill, sign/`#`/zero flags, width and precision including
`n$` references, `{{`/`}}` escapes, `#[derive(FormatArg)]`, fallible
formatting (`try_format`), and a builder API.

[Unreleased]: https://github.com/YWZYXSoCool/rtformat/compare/v0.1.4...HEAD
[0.1.4]: https://github.com/YWZYXSoCool/rtformat/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/YWZYXSoCool/rtformat/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/YWZYXSoCool/rtformat/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/YWZYXSoCool/rtformat/compare/a205b52...v0.1.1
[0.1.0]: https://github.com/YWZYXSoCool/rtformat/tree/143f041
