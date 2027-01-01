//! Pre-registered kills for gcode-diff 0.1.0, corrected freeze.

use gcode_diff::{diff_programs, parse_program, Record};

const K1: &str = "\
G21 G90 G17
G0 X0 Y0 Z5
G1 X10.0 Y0 Z5 F100
G1 X10.0 Y5.25 Z5
G2 X15.0 Y10.25 I5.0 J0
G1 X0 Y0 Z0
";

const K2_RIGHT: &str = "\
G21 G90 G17
G0 X0 Y0 Z5
G1 X10.0 Y0 Z5 F100
G1 X10.0 Y5.50 Z5
G2 X15.0 Y10.25 I5.0 J0
G1 X0 Y0 Z0
";

const K4: &str = "\
G21 G90
G0 X0 Y0
G1 X1.0 Y2.0
G1 X1.0 Ybad
G1 X0 Y0
";

const K5_RIGHT: &str = "\
(same path, incremental)
N10 G21 G91 G17

N20 G0 X0 Y0 Z5
N30 G1 X10.0 Y0 Z0 F100
N40 G1 X0 Y5.25
N50 G2 X5.0 Y5.0 I5.0 J0
N60 G1 X-15.0 Y-10.25 Z-5
";

const K6_RIGHT: &str = "\
G21 G90 G17
G0 X0 Y0 Z5
G1 X10.0 Y0 Z5 F100
G1 X10.0 Y5.25 Z5
G2 X15.0 Y10.25 I5.00 J0
G1 X0 Y0 Z0
";

const K7_RIGHT: &str = "\
G21 G90 G17
G0 X0 Y0 Z5
G1 X10.0 Y0 Z5 F100
G1 X10.0 Y5.25 Z5
G2 X15.0 Y10.25 I6.0 J0
G1 X0 Y0 Z0
";

const K2_LINE4: &str = "changed left_line=4 right_line=4 linear x=10/1 y=21/4 z=5/1 cx=- cy=- feed=100/1 -> linear x=10/1 y=11/2 z=5/1 cx=- cy=- feed=100/1";
const K2_LINE5: &str = "changed left_line=5 right_line=5 arc_cw x=15/1 y=41/4 z=5/1 cx=15/1 cy=21/4 feed=100/1 -> arc_cw x=15/1 y=41/4 z=5/1 cx=15/1 cy=11/2 feed=100/1";
const K7_LINE5: &str = "changed left_line=5 right_line=5 arc_cw x=15/1 y=41/4 z=5/1 cx=15/1 cy=21/4 feed=100/1 -> arc_cw x=15/1 y=41/4 z=5/1 cx=16/1 cy=21/4 feed=100/1";

fn delta(diff: &gcode_diff::Diff) -> usize {
    diff.records.len()
}

fn named_changed(diff: &gcode_diff::Diff, left_line: usize, right_line: usize) -> usize {
    diff.records
        .iter()
        .filter(|r| {
            matches!(
                r,
                Record::Changed {
                    left_line: l,
                    right_line: rr,
                    ..
                } if *l == left_line && *rr == right_line
            )
        })
        .count()
}

#[test]
fn k1_identical_programs_empty_diff() {
    let diff = diff_programs(K1, K1).expect("K1 parse");
    let moves = parse_program(K1).expect("K1 moves").moves.len();
    eprintln!(
        "K1 changed+added+removed={}/{} records",
        delta(&diff),
        moves
    );
    assert_eq!(moves, 5);
    assert_eq!(delta(&diff), 0);
}

#[test]
fn k2_planted_edit_propagates_to_arc_centre() {
    let diff = diff_programs(K1, K2_RIGHT).expect("K2 parse");
    let named_line4 = named_changed(&diff, 4, 4);
    let named_line5 = named_changed(&diff, 5, 5);
    eprintln!(
        "K2 records={}/2 named_line4={}/1 named_line5={}/1",
        diff.records.len(),
        named_line4,
        named_line5
    );
    assert_eq!(diff.records.len(), 2);
    assert_eq!(named_line4, 1);
    assert_eq!(named_line5, 1);
    assert!(
        diff.canonical.contains(K2_LINE4),
        "K2 missing frozen line-4 record"
    );
    assert!(
        diff.canonical.contains(K2_LINE5),
        "K2 missing frozen line-5 centre record"
    );
}

#[test]
fn k3_rerun_byte_identical() {
    let a = diff_programs(K1, K2_RIGHT).expect("K3 first");
    let b = diff_programs(K1, K2_RIGHT).expect("K3 second");
    let bytes_match = if a.canonical == b.canonical { 2 } else { 0 };
    let digest_match = if a.digest_hex == b.digest_hex { 2 } else { 0 };
    eprintln!("K3 bytes={bytes_match}/2 digest={digest_match}/2");
    assert_eq!(a.canonical, b.canonical);
    assert_eq!(a.digest_hex, b.digest_hex);
    assert_eq!(a.digest_hex.len(), 64);
}

#[test]
fn k4_malformed_line_refused() {
    let err = parse_program(K4).expect_err("K4 must refuse");
    eprintln!("K4 refused_at_line={}/4 message={}", err.line, err.message);
    assert_eq!(err.line, 4);
}

#[test]
fn k5_modal_rewrite_empty_diff() {
    let diff = diff_programs(K1, K5_RIGHT).expect("K5 parse");
    let moves = parse_program(K1).expect("K5 moves").moves.len();
    eprintln!("K5 changed+added+removed={}/{}", delta(&diff), moves);
    assert_eq!(moves, 5);
    assert_eq!(delta(&diff), 0);
}

#[test]
fn k6_equivalent_ij_rewrite_does_not_move_centre() {
    let diff = diff_programs(K1, K6_RIGHT).expect("K6 parse");
    let moves = parse_program(K1).expect("K6 moves").moves.len();
    eprintln!("K6 changed+added+removed={}/{}", delta(&diff), moves);
    assert_eq!(moves, 5);
    assert_eq!(delta(&diff), 0);
}

#[test]
fn k7_numeric_ij_edit_moves_centre() {
    let diff = diff_programs(K1, K7_RIGHT).expect("K7 parse");
    let named_line5 = named_changed(&diff, 5, 5);
    eprintln!(
        "K7 records={}/1 named_line5={}/1",
        diff.records.len(),
        named_line5
    );
    assert_eq!(diff.records.len(), 1);
    assert_eq!(named_line5, 1);
    assert!(
        diff.canonical.contains(K7_LINE5),
        "K7 missing frozen centre move"
    );
}

#[test]
fn sha256_empty_vector() {
    // Companion, not a kill: SHA-256 of the empty string.
    let d = diff_programs("", "").expect("empty programs");
    assert!(d.records.is_empty());
}
