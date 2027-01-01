//! Strict parser for the named G-code subset.

use camel_exact::Rat;
use continued_fractions::Rational;

use crate::{Move, MoveKind, ParseError, Program};

struct State {
    absolute: bool,
    inches: bool,
    motion: MoveKind,
    x: Rat,
    y: Rat,
    z: Rat,
    feed: Option<Rat>,
}

fn err(line: usize, msg: &str) -> ParseError {
    ParseError {
        line,
        message: msg.to_string(),
    }
}

fn rat_from_rational(r: Rational) -> Result<Rat, ParseError> {
    Rat::new(r.num(), r.den()).map_err(|_| err(0, "rational overflow"))
}

fn inch_factor() -> Rat {
    Rat::new(127, 5).expect("127/5")
}

fn to_mm(value: Rat, inches: bool, line: usize) -> Result<Rat, ParseError> {
    if inches {
        value
            .mul(inch_factor())
            .map_err(|_| err(line, "unit conversion overflow"))
    } else {
        Ok(value)
    }
}

/// Lift a decimal token to an exact rational. No floating point.
pub fn parse_decimal(token: &str, line: usize) -> Result<Rat, ParseError> {
    let bytes = token.as_bytes();
    if bytes.is_empty() {
        return Err(err(line, "empty number"));
    }
    let mut i = 0;
    let mut neg = false;
    if bytes[0] == b'+' || bytes[0] == b'-' {
        neg = bytes[0] == b'-';
        i = 1;
    }
    if i >= bytes.len() {
        return Err(err(line, "malformed number"));
    }
    let mut whole: i128 = 0;
    let mut frac: i128 = 0;
    let mut frac_digits: u32 = 0;
    let mut seen_digit = false;
    let mut seen_dot = false;
    while i < bytes.len() {
        let c = bytes[i];
        if c == b'.' {
            if seen_dot {
                return Err(err(line, "malformed number"));
            }
            seen_dot = true;
        } else if c.is_ascii_digit() {
            seen_digit = true;
            let d = (c - b'0') as i128;
            if seen_dot {
                frac = frac
                    .checked_mul(10)
                    .and_then(|v| v.checked_add(d))
                    .ok_or_else(|| err(line, "number overflow"))?;
                frac_digits += 1;
                if frac_digits > 18 {
                    return Err(err(line, "number overflow"));
                }
            } else {
                whole = whole
                    .checked_mul(10)
                    .and_then(|v| v.checked_add(d))
                    .ok_or_else(|| err(line, "number overflow"))?;
            }
        } else {
            return Err(err(line, "malformed number"));
        }
        i += 1;
    }
    if !seen_digit {
        return Err(err(line, "malformed number"));
    }
    let mut den: i128 = 1;
    for _ in 0..frac_digits {
        den = den
            .checked_mul(10)
            .ok_or_else(|| err(line, "number overflow"))?;
    }
    let num = whole
        .checked_mul(den)
        .and_then(|v| v.checked_add(frac))
        .ok_or_else(|| err(line, "number overflow"))?;
    let signed = if neg {
        num.checked_neg()
            .ok_or_else(|| err(line, "number overflow"))?
    } else {
        num
    };
    let lifted = Rational::new(signed, den).ok_or_else(|| err(line, "malformed number"))?;
    rat_from_rational(lifted).map_err(|_| err(line, "rational overflow"))
}

fn strip_comment(line: &str, line_no: usize) -> Result<String, ParseError> {
    let mut out = String::new();
    let mut depth = 0i32;
    for c in line.chars() {
        if depth == 0 && c == ';' {
            break;
        }
        if c == '(' {
            depth += 1;
            continue;
        }
        if c == ')' {
            if depth == 0 {
                return Err(err(line_no, "unbalanced comment"));
            }
            depth -= 1;
            continue;
        }
        if depth == 0 {
            out.push(c);
        }
    }
    if depth != 0 {
        return Err(err(line_no, "unclosed comment"));
    }
    Ok(out)
}

struct Word {
    letter: char,
    number: String,
}

fn tokenize(text: &str, line: usize) -> Result<Vec<Word>, ParseError> {
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut words = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if !c.is_ascii_alphabetic() {
            return Err(err(line, "malformed word"));
        }
        let letter = c.to_ascii_uppercase();
        i += 1;
        let start = i;
        if i < chars.len() && (chars[i] == '+' || chars[i] == '-') {
            i += 1;
        }
        while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
            i += 1;
        }
        if i == start || (i == start + 1 && (chars[start] == '+' || chars[start] == '-')) {
            return Err(err(line, "missing number"));
        }
        let number: String = chars[start..i].iter().collect();
        words.push(Word { letter, number });
    }
    Ok(words)
}

fn apply_g(state: &mut State, code: Rat, line: usize) -> Result<(), ParseError> {
    if code.den() != 1 {
        return Err(err(line, "non-integer G code"));
    }
    match code.num() {
        0 => state.motion = MoveKind::Rapid,
        1 => state.motion = MoveKind::Linear,
        2 => state.motion = MoveKind::ArcCw,
        3 => state.motion = MoveKind::ArcCcw,
        17 => {}
        18 | 19 => return Err(err(line, "plane outside G17 subset")),
        20 => state.inches = true,
        21 => state.inches = false,
        90 => state.absolute = true,
        91 => state.absolute = false,
        _ => return Err(err(line, "G code outside named subset")),
    }
    Ok(())
}

/// Parse a program in the named subset.
pub fn parse_program(text: &str) -> Result<Program, ParseError> {
    let mut state = State {
        absolute: true,
        inches: false,
        motion: MoveKind::Rapid,
        x: Rat::from_int(0),
        y: Rat::from_int(0),
        z: Rat::from_int(0),
        feed: None,
    };
    let mut moves = Vec::new();
    for (idx, raw) in text.lines().enumerate() {
        let line = idx + 1;
        let stripped = strip_comment(raw, line)?;
        if stripped.trim().is_empty() {
            continue;
        }
        let words = tokenize(&stripped, line)?;
        let mut saw_axis = false;
        let mut saw_arc = false;
        let mut next_x = None;
        let mut next_y = None;
        let mut next_z = None;
        let mut next_i = None;
        let mut next_j = None;
        let mut line_motion = None;
        for w in words {
            match w.letter {
                'N' => {
                    let _ = parse_decimal(&w.number, line)?;
                }
                'G' => {
                    let code = parse_decimal(&w.number, line)?;
                    apply_g(&mut state, code, line)?;
                    if matches!(code.num(), 0..=3) && code.den() == 1 {
                        line_motion = Some(state.motion);
                    }
                }
                'M' | 'S' | 'T' => {
                    let _ = parse_decimal(&w.number, line)?;
                }
                'F' => {
                    let v = parse_decimal(&w.number, line)?;
                    state.feed = Some(to_mm(v, state.inches, line)?);
                }
                'X' => {
                    next_x = Some(to_mm(parse_decimal(&w.number, line)?, state.inches, line)?);
                    saw_axis = true;
                }
                'Y' => {
                    next_y = Some(to_mm(parse_decimal(&w.number, line)?, state.inches, line)?);
                    saw_axis = true;
                }
                'Z' => {
                    next_z = Some(to_mm(parse_decimal(&w.number, line)?, state.inches, line)?);
                    saw_axis = true;
                }
                'I' => {
                    next_i = Some(to_mm(parse_decimal(&w.number, line)?, state.inches, line)?);
                    saw_arc = true;
                }
                'J' => {
                    next_j = Some(to_mm(parse_decimal(&w.number, line)?, state.inches, line)?);
                    saw_arc = true;
                }
                _ => return Err(err(line, "word outside named subset")),
            }
        }
        if !saw_axis && !saw_arc {
            continue;
        }
        let kind = line_motion.unwrap_or(state.motion);
        let start_x = state.x;
        let start_y = state.y;
        let x = match next_x {
            Some(v) if state.absolute => v,
            Some(v) => state
                .x
                .add(v)
                .map_err(|_| err(line, "coordinate overflow"))?,
            None => state.x,
        };
        let y = match next_y {
            Some(v) if state.absolute => v,
            Some(v) => state
                .y
                .add(v)
                .map_err(|_| err(line, "coordinate overflow"))?,
            None => state.y,
        };
        let z = match next_z {
            Some(v) if state.absolute => v,
            Some(v) => state
                .z
                .add(v)
                .map_err(|_| err(line, "coordinate overflow"))?,
            None => state.z,
        };
        let (cx, cy) = if matches!(kind, MoveKind::ArcCw | MoveKind::ArcCcw) {
            let i_off = next_i.unwrap_or_else(|| Rat::from_int(0));
            let j_off = next_j.unwrap_or_else(|| Rat::from_int(0));
            let cx = start_x
                .add(i_off)
                .map_err(|_| err(line, "arc centre overflow"))?;
            let cy = start_y
                .add(j_off)
                .map_err(|_| err(line, "arc centre overflow"))?;
            (Some(cx), Some(cy))
        } else {
            if saw_arc {
                return Err(err(line, "I/J on a non-arc move"));
            }
            (None, None)
        };
        state.x = x;
        state.y = y;
        state.z = z;
        moves.push(Move {
            line,
            kind,
            x,
            y,
            z,
            cx,
            cy,
            feed: state.feed,
        });
    }
    Ok(Program { moves })
}
