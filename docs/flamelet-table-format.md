# Flamelet table file format

A steady laminar flamelet table (`FlameletTable` in `crates/rcfd-reactor/src/flamelet.rs`) is stored as a plain UTF-8 text
file. This page is the specification of format version 1. The writer and the reader are in
`crates/rcfd-reactor/src/flamelet_file.rs`; the registration and its checks are in
[ADR 1203](adr/1203-f129-registration-a-documented-flamelet-table-file.md) (F-129).

## Records

A line is a record. Its first token (tokens are separated by spaces or tabs) is the record's keyword, which is also the
field named in an error. Blank lines and lines whose first non-blank character is `#` are skipped. The records come in
this order:

| Record | Values | Rule |
|---|---|---|
| `format` | `rcfd-flamelet-table 1` | the format name and the version 1, nothing else |
| `species` | K names | at least one; no two equal; a name is any token without white space |
| `z` | N numbers | the mixture-fraction grid, at least 2 values, strictly increasing |
| `chi_st` | M numbers | the stoichiometric scalar dissipation rates of the flamelets (1/s), at least one, positive, strictly increasing |
| `extinction` | `none` or one number | the first `chi_st` at which the continuation failed, positive |
| `flamelet` | `i` | the flamelet of the `i`-th `chi_st` value, `i` counted from 1, in order |
| `T` | N numbers | temperature (K) at each `z` |
| `Y` | a name, then N numbers | mass fractions at each `z`; one record per species, in the order of `species` |
| `end` | none | the last record; after it only blank or comment lines |

Each flamelet is a `flamelet` record followed by its `T` record and its K `Y` records; there are M flamelets. Every number
is finite (`NaN` and `inf` are refused) and is any decimal that Rust's `f64` parser reads (`300`, `0.5`, `1.5e-3`).

## Numbers that read back exactly

The writer prints every number in the shortest decimal that parses back to the same `f64` (Rust's `{:e}`, for example
`3e2`, `5e-1`, `1.4999999999999999e-1`), so a table written and read back is bit-identical to the original, and its
lookups and beta-PDF means are bit-identical too.

## Errors

Every error of the reader reads `line L, field F: what`, where `L` counts the lines of the file from 1 and `F` is the
record's keyword (for a species row, `Y` and the name as written, for example `Y CH4`). When the file ends before a record,
`L` is the number of lines plus 1, `F` is the record expected and the text says "end of file". Refused: a wrong format
name or version; a grid that is not strictly increasing; a row whose length is not that of the `z` grid; a non-finite
number or a token that is not a number; an unknown species name, a species given twice or out of order; a file that ends
before `end`; anything after `end`.

## Use from Rust

```rust
use rcfd_reactor::flamelet_file::{read_file, write};

// table: FlameletTable from flamelet::build_table; names: the mechanism's species names, in table order
let text = write(&table, &names)?;
std::fs::write("flamelets.txt", text)?;
let (names, table) = read_file(std::path::Path::new("flamelets.txt"))?;
let (t, y) = table.lookup(0.3, 2.0);
```

`write` refuses a table it could not read back (a non-finite number, a row of the wrong length, a species name that is
empty, holds white space or repeats).

## Example

```text
# two species, three grid points, two flamelets
format rcfd-flamelet-table 1
species A B
z 0 0.5 1
chi_st 1 10
extinction 20
flamelet 1
T 300 2000 300
Y A 0 0.5 1
Y B 1 0.5 0
flamelet 2
T 300 1500 300
Y A 0 0.5 1
Y B 1 0.5 0
end
```

## Values of the example

The example has species `A B`, z `0 0.5 1`, chi_st `1 10` and extinction `20`. Lookups (linear in `z` and in `ln chi_st`,
clamped to the table's range) and beta-PDF means (mean `zm`, variance `v`) of the example give exactly:

| Call | z or zm | v | chi_st | T | Y A | Y B |
|---|---|---|---|---|---|---|
| lookup | 0.5 | - | 1 | 2000 | 0.5 | 0.5 |
| lookup | 0.25 | - | 1 | 1150 | 0.25 | 0.75 |
| lookup | 0.5 | - | 10 | 1500 | 0.5 | 0.5 |
| lookup | 0.75 | - | 10 | 900 | 0.75 | 0.25 |
| lookup | 0.5 | - | 0.1 | 2000 | 0.5 | 0.5 |
| lookup | 0.5 | - | 100 | 1500 | 0.5 | 0.5 |
| mean | 0.25 | 0 | 1 | 1150 | 0.25 | 0.75 |
| mean | 0.5 | 0.25 | 10 | 300 | 0.5 | 0.5 |

The last row is the largest variance at `zm = 0.5`, where the beta PDF becomes the two end points `z = 0` and `z = 1`.
