# gcode-diff

gcode-diff compares two G-code programs and prints a diff that anyone can
rebuild from the same inputs. Coordinates are exact rationals. The output
is canonical text plus a SHA-256 digest of that text. A malformed line is
refused and the refusal names the line.

The named subset is G0, G1, G2, G3, G90, G91, G20, G21, and G17. Comments,
spacing, and N-numbers do not change the motion comparison. A G2 or G3
centre is the arc start plus I/J, so an edit of the preceding endpoint
also changes that centre, and the diff names both lines. This is not a
full machine simulator, not STEP, and not 5-axis semantics.

```rust
use gcode_diff::diff_programs;

let program = "G21 G90\nG1 X1.0 Y2.0\n";
let diff = diff_programs(program, program).unwrap();
assert!(diff.records.is_empty());
assert!(diff.canonical.starts_with("gcode-diff@0\n"));
assert_eq!(diff.digest_hex.len(), 64);
```

## License

Licensed under either of Apache License, Version 2.0 or MIT license at your
option.
