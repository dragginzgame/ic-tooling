# Text presentation

`ic-host-text` provides terminal-safe escaping, table layout and byte-size
formatting. Callers own report selection, raw evidence, JSON and input budgets.

- `escape` uses Rust scalar escapes for Unicode controls, bidirectional marks,
  overrides and isolates, and line separators. Printable Unicode and literal
  backslashes stay unchanged. Escape output before measuring it. Display width
  adds individual Unicode-scalar column widths, including scalars in joined emoji.
- `bordered_table` accepts dynamic headers and rows. Missing cells are empty
  and extra cells add columns. Zero columns produces empty output. Header-only
  output retains its borders, and the result has no final newline.
- `plain_table` uses fixed-size header, row and alignment arrays, a dashed
  header rule and two spaces between columns. Callers select each column's
  alignment. Lines omit trailing whitespace.
- `byte_size` formats a byte count in IEC units with exact half-up rounding
  to two decimal places, trimmed trailing zeroes and promotion across unit
  boundaries. Keep exact bytes and artifact identity in structured output.

Use `make test-text` for the library contracts. `make test-query-text` and
`make test-canic-text` capture read-only sibling source and select the local
crate through Cargo. Query and Canic own their presentation tests.
[Query qualification](../qualification/query/README.md) ·
[Canic qualification](../qualification/canic/README.md#current-build-metadata-and-presentation-checks)

The [historical Text record](https://github.com/dragginzgame/ic-tooling/blob/ac237229817aca2bf7cde0a04e79bf3088e4c782/docs/text-presentation.md)
preserves the earlier comparisons. The
[pinned predecessor source](https://github.com/dragginzgame/ic-tooling-legacy/blob/a00369fc29fa837c6deb022cceb7e09aa447292c/crates/ic-host-text/src/lib.rs)
is available for read-only research.
