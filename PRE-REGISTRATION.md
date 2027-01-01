# PRE-REGISTRATION — gcode-diff 0.1.0, corrected freeze

This is a corrected specification. It is not a retune of a crate defect.

The prior freeze is preserved byte-for-byte as `PRE-REGISTRATION-v1.md`,
sha256 `ee1724e16f4e605720519879e0f69e75f5d331fd50011390742d0ad811db26d3`,
frozen 2027-01-01T05:06:55Z. That freeze required K2 to emit exactly one
diff record for a line-4 `Y5.25` to `Y5.50` edit. The crate emitted two
`Changed` records: line 4 endpoint Y, and line 5 arc centre Y. The crate
was not retuned. The lane reported NOT-READY. That negative stands.

The prior K2 row failed to model centre propagation. Under the frozen
rule already written in v1, G2/G3 centre is start plus I/J. Editing the
line-4 endpoint moves the line-5 arc start, so the absolute centre moves
even though the line-5 text is unchanged. A re-derivable diff must name
every real geometric change. Hiding the line-5 centre change would make
the old kill pass by dropping a true difference. This corrected freeze
keeps the crate's propagation behavior and changes the expected K2 row.

Consulted before this corrected freeze, 2027-01-01:

- Claude Haiku 4.5: centre propagation is the correct semantics; the diff
  must name both the line-4 endpoint change and the line-5 centre change;
  the crate must not hide the line-5 change. FREEZE: REVISE, referring to
  the prior one-record row.
- Gemini 3.5 Flash: same answers. FREEZE: REVISE, referring to the prior
  one-record row.

Both models were also asked about the proposed kill "a pure I/J-offset
edit with unchanged start does NOT move the centre." Under centre =
start + I/J, a numeric I or J change with an unchanged start MOVES the
absolute centre. Gemini answered MOVES. Haiku answered that a numeric
I/J edit moves the centre and that only an equivalent rewrite of the
same offset leaves the centre unmoved. This freeze therefore splits that
sentence into two checkable kills: K6, an equivalent I/J rewrite does
not move the centre; K7, a numeric I/J edit with unchanged start does
move the centre. Freezing the numeric reading as "does not move" would
repeat the modeling error.

Crate name `gcode-diff` on crates.io: HTTP 404 [verified-by-fetch,
2027-01-01T05:24:32Z].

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

Crate source at this corrected freeze is the source that already
produced the recorded K2 negative. Propagation lives in parse: arc
centre is start plus I/J. This freeze does not authorize a source change
that hides that centre.

## Scope

Named subset: motion G0/G1/G2/G3, modal G90/G91, units G20/G21, plane
G17. Decimal coordinates are lifted by `continued_fractions::Rational`.
No `f64` enters the diff. G20 inches convert to millimetres by the exact
factor `127/5`. Modal state is resolved to absolute millimetre endpoints
before comparison. Comments, whitespace, and `N` words do not change
semantic equality. Diff records still name 1-based source lines.

G2/G3 equality uses direction (G2 versus G3), absolute endpoint, and
absolute centre. Centre is start plus I/J after unit conversion, in the
G17 plane. I and J are incremental offsets from the arc start, including
in G90. A change of the arc start therefore changes the absolute centre
when I/J stay fixed. Full arc interpolation, sweep angle, and chord
error are out of scope.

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

K6 left: the K1 text. K6 right rewrites only the line-5 I word from
`I5.0` to `I5.00`. The numeric offset is unchanged. The arc start is
unchanged:

```
G21 G90 G17
G0 X0 Y0 Z5
G1 X10.0 Y0 Z5 F100
G1 X10.0 Y5.25 Z5
G2 X15.0 Y10.25 I5.00 J0
G1 X0 Y0 Z0
```

K7 left: the K1 text. K7 right changes only the line-5 I word from
`I5.0` to `I6.0`. The arc start stays X10 Y5.25. The numeric offset
changes, so the absolute centre X moves from 15 to 16:

```
G21 G90 G17
G0 X0 Y0 Z5
G1 X10.0 Y0 Z5 F100
G1 X10.0 Y5.25 Z5
G2 X15.0 Y10.25 I6.0 J0
G1 X0 Y0 Z0
```

K1 start position is the origin in millimetres before the first move.
K5, K6, and K7 depend on that same start.

## Kills

A kill holds only when the observed comparison matches the expected
row. A mismatch is not repaired by relaxing equality, changing a
fixture, dropping a record, or changing the crate so that a moved
centre is omitted.

| ID | Procedure | Expected |
| --- | --- | --- |
| K1 | Diff the K1 text against itself. | `changed+added+removed = 0/5` motion records. Empty diff. |
| K2 | Diff the K2 pair. | Exactly two records, both `Changed`. One names left line 4 and right line 4: linear Y `21/4` to `11/2`. One names left line 5 and right line 5: arc endpoint unchanged `x=15/1 y=41/4`, centre `cx=15/1` unchanged, centre Y `21/4` to `11/2`. Print `records=2/2`, `named_line4=1/1`, `named_line5=1/1`. |
| K3 | Run the K2 diff twice. | Canonical bytes identical, `2/2`. SHA-256 digests identical, `2/2`. |
| K4 | Parse the K4 text. | Refusal names line 4. Print `refused_at_line=4/4`. |
| K5 | Diff the K5 pair. | `changed+added+removed = 0/5`. Print `0/5`. |
| K6 | Diff the K6 pair. | Equivalent I/J rewrite, start unchanged: absolute centre does not move. `changed+added+removed = 0/5`. Print `0/5`. |
| K7 | Diff the K7 pair. | Numeric I edit, start unchanged: exactly one `Changed` record naming left line 5 and right line 5. Arc start stays the line-4 endpoint. Centre X `15/1` to `16/1`. Centre Y stays `21/4`. Print `records=1/1`, `named_line5=1/1`. |

ANY failure of K1, K2, K3, K4, K5, K6, or K7 stops the release.

## Gates (after the freeze)

- `cargo test --locked` on stable
- `cargo +1.70.0 test --locked`
- `cargo +1.101.0 clippy --all-targets -- -D warnings`
- `cargo fmt --check`

If a version-4 lock appears, move it aside, resolve with MSRV cargo, and
keep version 3.

This corrected freeze is hashed before the corrected battery is run.
The v1 freeze file is not edited.
