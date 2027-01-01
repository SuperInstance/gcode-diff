# gcode-diff 0.1.0 results

Date: 2027-01-01. `publish = false`. This lane does not publish.

Readiness: **READY** for root review. The crate source was not changed
to hide centre propagation.

## Recorded negative

The prior freeze `PRE-REGISTRATION-v1.md` sha256
`ee1724e16f4e605720519879e0f69e75f5d331fd50011390742d0ad811db26d3`,
frozen 2027-01-01T05:06:55Z, required K2 to emit exactly one record.
The crate emitted two `Changed` records. That miss was not retuned.
The lane reported NOT-READY at commit
`b5ff932689dc3b9d0e4006d12391c2f88aec78eb`. The negative stands.

The prior K2 row was a freeze modeling error. Centre is start plus I/J,
so the line-4 `Y5.25` to `Y5.50` edit also moves the line-5 arc centre.
The corrected freeze models that propagation. It does not relax a crate
defect.

## Corrected freeze

`PRE-REGISTRATION.md` sha256
`c6cf9b5fe9a672f38f78587ae57c0e0a57a329090cf31081b5b7664876eadabd`,
frozen 2027-01-01T05:26:10Z before the corrected battery. The v1 file
still hashes to `ee1724e16f4e605720519879e0f69e75f5d331fd50011390742d0ad811db26d3`.

Consulted before the corrected freeze: Claude Haiku 4.5 and Gemini 3.5
Flash. Both said centre propagation is the correct diff semantics, both
said the diff must name the line-4 endpoint change and the line-5 centre
change, and both said the crate must not hide that centre change.

## Organs [verified-by-fetch 2027-01-01T05:24:32Z]

- camel-codec 0.1.3, checksum `b4bd90c53fe77f62748065ce1aabef46f1e7dc06f5bb81bc7a310edea1bb25c5`
- continued-fractions 0.1.2, checksum `436311878481ead219168808b9553f9f3669f19e6580735b86eb4946724070fc`
- camel-exact 0.2.0, checksum `1f8e3ff77b21d751b4833a1ae4822b7e8612292c73ae9120989322fff6a9dd93`
- gcode-diff name: crates.io HTTP 404

camel-codec 0.1.3 resolves camel-exact 0.1.2. This crate also depends on
camel-exact 0.2.0. The two `Rat` types do not unify. Endpoints are
converted by numerator and denominator before the camel-codec line
witness. Lockfile version 3 contains both camel-exact versions.

## Kills [measured]

| ID | Verdict | Denominators |
| --- | --- | --- |
| K1 | HELD | `changed+added+removed = 0/5` |
| K2 | HELD | `records=2/2`, `named_line4=1/1`, `named_line5=1/1` |
| K3 | HELD | canonical bytes `2/2`, digest `2/2` |
| K4 | HELD | `refused_at_line = 4/4` |
| K5 | HELD | `changed+added+removed = 0/5` |
| K6 | HELD | equivalent `I5.0` to `I5.00`, start unchanged, `changed+added+removed = 0/5` |
| K7 | HELD | numeric `I5.0` to `I6.0`, start unchanged, `records=1/1`, `named_line5=1/1` |

Corrected K2 canonical diff [measured]:

```
changed left_line=4 right_line=4 linear x=10/1 y=21/4 z=5/1 cx=- cy=- feed=100/1 -> linear x=10/1 y=11/2 z=5/1 cx=- cy=- feed=100/1
changed left_line=5 right_line=5 arc_cw x=15/1 y=41/4 z=5/1 cx=15/1 cy=21/4 feed=100/1 -> arc_cw x=15/1 y=41/4 z=5/1 cx=15/1 cy=11/2 feed=100/1
```

K2 digest `3db689b0c6bde7a48b1eed07fee904addccf5d4e4bd2588ca14d344cf60bef41`.

K6 digest `3e7baca261c0e5993077b060d3f61242ceb2acecc8b2f486e03f440853fc02ee`.
Centre did not move.

K7 canonical record [measured]:

```
changed left_line=5 right_line=5 arc_cw x=15/1 y=41/4 z=5/1 cx=15/1 cy=21/4 feed=100/1 -> arc_cw x=15/1 y=41/4 z=5/1 cx=16/1 cy=21/4 feed=100/1
```

K7 digest `d5a7c80f4237c5b758c8d016590c89d7c4f62eb71e533a9e54d9c5206f72c4f9`.

The requested sentence "a pure I/J-offset edit with unchanged start does
NOT move the centre" is true only for an equivalent rewrite of the same
offset. A numeric I/J change with unchanged start moves the centre.
K6 freezes the rewrite. K7 freezes the numeric edit. Both held.

## Gates [measured]

- stable `cargo test --locked`: kill suite `8/8`, including the SHA-256
  companion. README doctest `1/1`.
- rustc 1.70.0 `cargo test --locked`: kill suite `8/8`. Doctest `1/1`.
- `cargo +1.101.0 clippy --all-targets --locked -- -D warnings`: clean.
- `cargo +1.101.0 fmt --check`: clean.
- Lock stayed version 3.
- Package 19 files, 19_032 compressed bytes. `cargo package --locked`
  verified.

Crate source hashes, unchanged from the recorded-negative commit:

- `src/lib.rs` `dd3cb1eee2b0084d193c467b8b5c4e0a7e99f5db1d904c6b660e3b2f634f6e98`
- `src/parse.rs` `b0003e8eb1c42f2e95f21f0e0442522e375434b6f0bce6e233a929b32e0296a9`
- `src/sha256.rs` `517a0781d448c1c9277590dc8c0c56bd767cdbcefbe22062a8e388e0289209c8`

## Boundary

Named subset only. STEP, 5-axis, cutter compensation, full RS-274, and
M/S/T motion semantics stay [design]. G2/G3 comparison is direction,
absolute endpoint, and absolute centre. Full arc interpolation is not
claimed.

## Blast radius

Same crate. No consumers. Scratch prints stayed under `/home/proart/tmp`.
No estate tree outside this crate was edited. Main checkout stayed on
main.
