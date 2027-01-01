#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![doc = include_str!("../README.md")]

//! Re-derivable exact diff of a named G-code subset.

mod parse;
mod sha256;

use camel_codec::{expand, Encoded, Token};
use camel_exact::Rat;

pub use parse::{parse_decimal, parse_program};

/// A motion kind in the named subset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveKind {
    /// G0 rapid.
    Rapid,
    /// G1 linear feed.
    Linear,
    /// G2 clockwise arc.
    ArcCw,
    /// G3 counter-clockwise arc.
    ArcCcw,
}

/// One canonical motion record. Coordinates are absolute millimetres.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    /// 1-based source line.
    pub line: usize,
    /// Motion kind.
    pub kind: MoveKind,
    /// Absolute X in millimetres.
    pub x: Rat,
    /// Absolute Y in millimetres.
    pub y: Rat,
    /// Absolute Z in millimetres.
    pub z: Rat,
    /// Absolute arc centre X, present only for G2/G3.
    pub cx: Option<Rat>,
    /// Absolute arc centre Y, present only for G2/G3.
    pub cy: Option<Rat>,
    /// Modal feed in millimetres, if one has been set.
    pub feed: Option<Rat>,
}

impl Move {
    fn same_motion(&self, other: &Move) -> bool {
        self.kind == other.kind
            && self.x == other.x
            && self.y == other.y
            && self.z == other.z
            && self.cx == other.cx
            && self.cy == other.cy
            && self.feed == other.feed
    }
}

/// A parsed program: canonical moves in source order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    /// Motion records.
    pub moves: Vec<Move>,
}

/// A parse refusal. `line` is 1-based.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    /// 1-based source line that was refused.
    pub line: usize,
    /// Short refusal reason.
    pub message: String,
}

impl core::fmt::Display for ParseError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ParseError {}

/// One diff record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Record {
    /// Both sides have a move here and the canonical motions differ.
    Changed {
        /// Left source line.
        left_line: usize,
        /// Right source line.
        right_line: usize,
        /// Left move.
        left: Box<Move>,
        /// Right move.
        right: Box<Move>,
    },
    /// A move present only on the right.
    Added {
        /// Right source line.
        right_line: usize,
        /// Right move.
        mv: Box<Move>,
    },
    /// A move present only on the left.
    Removed {
        /// Left source line.
        left_line: usize,
        /// Left move.
        mv: Box<Move>,
    },
}

/// A re-derivable diff.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diff {
    /// Alignment records, left to right.
    pub records: Vec<Record>,
    /// Canonical text, including the digest line.
    pub canonical: String,
    /// Lowercase SHA-256 of the canonical text without the digest line.
    pub digest_hex: String,
}

fn kind_name(kind: MoveKind) -> &'static str {
    match kind {
        MoveKind::Rapid => "rapid",
        MoveKind::Linear => "linear",
        MoveKind::ArcCw => "arc_cw",
        MoveKind::ArcCcw => "arc_ccw",
    }
}

fn push_opt_rat(out: &mut String, v: Option<Rat>) {
    match v {
        Some(r) => out.push_str(&r.to_canonical_string()),
        None => out.push('-'),
    }
}

fn render_move(out: &mut String, mv: &Move) {
    out.push_str(kind_name(mv.kind));
    out.push_str(" x=");
    out.push_str(&mv.x.to_canonical_string());
    out.push_str(" y=");
    out.push_str(&mv.y.to_canonical_string());
    out.push_str(" z=");
    out.push_str(&mv.z.to_canonical_string());
    out.push_str(" cx=");
    push_opt_rat(out, mv.cx);
    out.push_str(" cy=");
    push_opt_rat(out, mv.cy);
    out.push_str(" feed=");
    push_opt_rat(out, mv.feed);
}

fn codec_rat(r: Rat) -> Result<camel_codec::Rat, ParseError> {
    camel_codec::Rat::new(r.num(), r.den()).map_err(|_| ParseError {
        line: 0,
        message: "codec rational conversion failed".to_string(),
    })
}

fn witness_linear_xy(program: &Program) -> Result<(), ParseError> {
    if program.moves.is_empty() {
        return Ok(());
    }
    let start = camel_codec::Pt2::new(codec_rat(Rat::from_int(0))?, codec_rat(Rat::from_int(0))?);
    // camel-codec start is the codec origin witness, not the G-code start.
    // The witness checks that each move endpoint converts and that a line
    // token expands back to that endpoint.
    let mut tokens = Vec::new();
    for mv in &program.moves {
        let end = camel_codec::Pt2::new(codec_rat(mv.x)?, codec_rat(mv.y)?);
        tokens.push(Token::Line(end));
    }
    let enc = Encoded {
        tol_units: 0,
        start,
        tokens,
    };
    let path = expand(&enc).map_err(|_| ParseError {
        line: 0,
        message: "camel-codec expansion failed".to_string(),
    })?;
    if path.pts.len() != program.moves.len() + 1 {
        return Err(ParseError {
            line: 0,
            message: "camel-codec expansion length mismatch".to_string(),
        });
    }
    for (i, mv) in program.moves.iter().enumerate() {
        let p = path.pts[i + 1];
        if p.x.num() != mv.x.num()
            || p.x.den() != mv.x.den()
            || p.y.num() != mv.y.num()
            || p.y.den() != mv.y.den()
        {
            return Err(ParseError {
                line: mv.line,
                message: "camel-codec endpoint mismatch".to_string(),
            });
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Step {
    Match,
    Left(usize),
    Right(usize),
}

fn lcs_align(left: &[Move], right: &[Move]) -> Vec<Step> {
    let n = left.len();
    let m = right.len();
    let mut dp = vec![vec![0usize; m + 1]; n + 1];
    for i in 0..n {
        for j in 0..m {
            dp[i + 1][j + 1] = if left[i].same_motion(&right[j]) {
                dp[i][j] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }
    let mut steps = Vec::new();
    let mut i = n;
    let mut j = m;
    while i > 0 || j > 0 {
        if i > 0 && j > 0 && left[i - 1].same_motion(&right[j - 1]) {
            steps.push(Step::Match);
            i -= 1;
            j -= 1;
        } else if j > 0 && (i == 0 || dp[i][j - 1] >= dp[i - 1][j]) {
            steps.push(Step::Right(j - 1));
            j -= 1;
        } else {
            steps.push(Step::Left(i - 1));
            i -= 1;
        }
    }
    steps.reverse();
    steps
}

fn records_from_steps(left: &[Move], right: &[Move], steps: &[Step]) -> Vec<Record> {
    let mut records = Vec::new();
    let mut gap_l = Vec::new();
    let mut gap_r = Vec::new();
    let flush = |records: &mut Vec<Record>, gap_l: &mut Vec<usize>, gap_r: &mut Vec<usize>| {
        let paired = gap_l.len().min(gap_r.len());
        for k in 0..paired {
            let li = gap_l[k];
            let ri = gap_r[k];
            records.push(Record::Changed {
                left_line: left[li].line,
                right_line: right[ri].line,
                left: Box::new(left[li].clone()),
                right: Box::new(right[ri].clone()),
            });
        }
        for &li in gap_l.iter().skip(paired) {
            records.push(Record::Removed {
                left_line: left[li].line,
                mv: Box::new(left[li].clone()),
            });
        }
        for &ri in gap_r.iter().skip(paired) {
            records.push(Record::Added {
                right_line: right[ri].line,
                mv: Box::new(right[ri].clone()),
            });
        }
        gap_l.clear();
        gap_r.clear();
    };
    for step in steps {
        match *step {
            Step::Match => flush(&mut records, &mut gap_l, &mut gap_r),
            Step::Left(i) => gap_l.push(i),
            Step::Right(j) => gap_r.push(j),
        }
    }
    flush(&mut records, &mut gap_l, &mut gap_r);
    records
}

fn render_diff(left: &Program, right: &Program, records: &[Record]) -> String {
    let mut out = String::from("gcode-diff@0\n");
    out.push_str("left_moves ");
    out.push_str(&left.moves.len().to_string());
    out.push('\n');
    out.push_str("right_moves ");
    out.push_str(&right.moves.len().to_string());
    out.push('\n');
    out.push_str("records ");
    out.push_str(&records.len().to_string());
    out.push('\n');
    for rec in records {
        match rec {
            Record::Changed {
                left_line,
                right_line,
                left,
                right,
            } => {
                out.push_str("changed left_line=");
                out.push_str(&left_line.to_string());
                out.push_str(" right_line=");
                out.push_str(&right_line.to_string());
                out.push(' ');
                render_move(&mut out, left);
                out.push_str(" -> ");
                render_move(&mut out, right);
                out.push('\n');
            }
            Record::Added { right_line, mv } => {
                out.push_str("added right_line=");
                out.push_str(&right_line.to_string());
                out.push(' ');
                render_move(&mut out, mv);
                out.push('\n');
            }
            Record::Removed { left_line, mv } => {
                out.push_str("removed left_line=");
                out.push_str(&left_line.to_string());
                out.push(' ');
                render_move(&mut out, mv);
                out.push('\n');
            }
        }
    }
    out
}

/// Diff two G-code programs. Both sides must parse.
pub fn diff_programs(left_text: &str, right_text: &str) -> Result<Diff, ParseError> {
    let left = parse_program(left_text)?;
    let right = parse_program(right_text)?;
    witness_linear_xy(&left)?;
    witness_linear_xy(&right)?;
    let steps = lcs_align(&left.moves, &right.moves);
    let records = records_from_steps(&left.moves, &right.moves, &steps);
    let body = render_diff(&left, &right, &records);
    let digest_hex = sha256::hex32(&sha256::sha256(body.as_bytes()));
    let mut canonical = body;
    canonical.push_str("sha256 ");
    canonical.push_str(&digest_hex);
    canonical.push('\n');
    Ok(Diff {
        records,
        canonical,
        digest_hex,
    })
}
