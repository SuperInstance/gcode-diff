# PRE-REGISTRATION — gcode-diff 0.1.0

Frozen before the first `cargo test` of this crate. Kill text and fixtures
below are not retuned after measuring. No `target/` directory existed at
freeze. No crate source existed at freeze beyond this file.

Crate name `gcode-diff` on crates.io: HTTP 404 [verified-by-fetch,
2027-01-01T05:05Z].

Published organs, verified on crates.io the same fetch:

- camel-codec 0.1.3, checksum `b4bd90c53fe77f62748065ce1aabef46f1e7dc06f5bb81bc7a310edea1bb25c5`, rust-version 1.70
- continued-fractions 0.1.2, checksum `436311878481ead219168808b9553f9f3669f19e6580735b86eb4946724070fc`, rust-version 1.70
- camel-exact 0.2.0, checksum `1f8e3ff77b21d751b4833a1ae4822b7e8612292c73ae9120989322fff6a9dd93`, rust-version 1.70

camel-codec 0.1.3 depends on camel-exact `^0.1.0`, whose published lock
resolves camel-exact 0.1.2. camel-exact 0.2.0 does not unify with that
range. This crate depends on camel-exact 0.2.0 directly and converts
numerators and denominators when it calls camel-codec. The split is
disclosed, not hidden.

MSRV is the maximum of the composed organs: 1.70. Lockfile version 3.

Two-number law: every rate printed from this battery carries its
denominator.

## Scope

Named subset: motion G0/G1/G2/G3, modal G90/G91, units G20/G21, plane
G17. Decimal coordinates are lifted by `continued_fractions::Rational`.
No `f64` enters the diff. G20 inches convert to millimetres by the exact
factor `127/5`. Modal state is resolved to absolute millimetre endpoints
before comparison. Comments, whitespace, and `N` words do not change
semantic equality. Diff records still name 1-based source lines.

G2/G3 equality uses direction (G2 versus G3), absolute endpoint, and
absolute centre. Centre is start plus I/J after unit conversion, in the
G17 plane. Full arc interpolation, sweep angle, and chord error are out
of scope.

Out of scope [design]: STEP, 5-axis, cutter compensation, full RS-274,
M/S/T semantic diff. M/S/T words are parsed and ignored for the motion
diff. Feed `F` is part of the canonical move.

Linear XY endpoints are witnessed by expanding a camel-codec line token
stream. That witness does not replace the move diff.

This is a syntactic plus exact-semantic diff of the named subset. It is
not a machine simulation and not a Separation Logic proof.

## Alignment

Canonical motion records are aligned by longest common subsequence on
exact move equality. In a gap, left and right records are paired as
`Changed` up to the shorter side; leftovers are `Removed` or `Added`.
Diff output order is the left-to-right walk of that alignment.
Serialization is deterministic: fixed field order, canonical rationals,
LF line endings, no hash-map iteration.

## Canonical digest

The canonical diff text excludes the digest line. SHA-256 is computed
over those bytes. The digest line is then appended. Re-running the diff
must reproduce the same bytes, including the digest line.

## Fixtures (verbatim)

K1 left and right, identical:

```
G21 G90 G17
G0 X0 Y0 Z5
G1 X10.0 Y0 Z5 F100
G1 X10.0 Y5.25 Z5
G2 X15.0 Y10.25 I5.0 J0
G1 X0 Y0 Z0
```

K2 left: the K1 text. K2 right differs only on line 4, `Y5.25` to
`Y5.50`:

```
G21 G90 G17
G0 X0 Y0 Z5
G1 X10.0 Y0 Z5 F100
G1 X10.0 Y5.50 Z5
G2 X15.0 Y10.25 I5.0 J0
G1 X0 Y0 Z0
```

K3 uses the K2 pair.

K4 malformed program, bad token on line 4:

```
G21 G90
G0 X0 Y0
G1 X1.0 Y2.0
G1 X1.0 Ybad
G1 X0 Y0
```

K5 left: the K1 text. K5 right is the same absolute path in G91, with
comments, blank lines, and N words:

```
(same path, incremental)
N10 G21 G91 G17

N20 G0 X0 Y0 Z5
N30 G1 X10.0 Y0 Z0 F100
N40 G1 X0 Y5.25
N50 G2 X5.0 Y5.0 I5.0 J0
N60 G1 X-15.0 Y-10.25 Z-5
```

K1 start position is the origin in millimetres before the first move.
K5 depends on that same start.

## Kills

A kill holds only when the observed comparison matches the expected
row. A mismatch is not repaired by relaxing equality, changing a
fixture, or dropping a record.

| ID | Procedure | Expected |
| --- | --- | --- |
| K1 | Diff the K1 text against itself. | `changed+added+removed = 0/5` motion records. Empty diff. |
| K2 | Diff the K2 pair. | Exactly one record, `Changed`, naming left line 4 and right line 4. Print `localized=1/1`. |
| K3 | Run the K2 diff twice. | Canonical bytes identical, `2/2`. SHA-256 digests identical, `2/2`. |
| K4 | Parse the K4 text. | Refusal names line 4. Print `refused_at_line=4/4`. |
| K5 | Diff the K5 pair. | `changed+added+removed = 0/5`. Print `0/5`. |

ANY failure of K1, K2, K3, K4, or K5 stops the release.

## Gates (after the freeze)

- `cargo test --locked` on stable
- `cargo +1.70.0 test --locked`
- `cargo +1.101.0 clippy --all-targets -- -D warnings`
- `cargo fmt --check`

If a version-4 lock appears, move it aside, resolve with MSRV cargo, and
keep version 3.
