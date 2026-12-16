//! The reader: concatenative source to a word stream with source spans.
//!
//! Tokens are whitespace-separated. `\ ...` runs to the end of the line;
//! `( ... -- ... )` is a stack comment; `10 mm`, `5 deg` and `Ø10 mm` are unit
//! literals (a bare number is an error with a span); `"text"` is a line of text,
//! closed on its own line; `(head` hugging its head opens a brief's nested
//! expression and `)` closing a word, a unit or a text closes one (cad-core-103;
//! the design of cad-core-102, answer 4), where `( ` with a blank after it
//! stays the stack comment;
//! `5 mm :or 3 mm` is a choice point, two or three
//! literals of one unit (V&S: Limits on rehearsal); `:at` is a named value
//! key; `:` and `;` open and close a definition. The reader knows no words:
//! which word a token names is the checker's business.

use crate::problem::{Problem, ProblemKind};
use crate::types::{Literal, Loc, Unit};

#[derive(Clone, Debug, PartialEq)]
pub struct StackComment {
    pub(crate) inputs: Vec<String>,
    pub(crate) outputs: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TokenKind {
    Word(String),
    Literal(Literal),
    /// `5 mm :or 3 mm`: the author's alternatives, two or three, of one
    /// unit, in written order.
    Choice(Vec<Literal>),
    /// A number with no unit; a problem was reported at its span.
    BareNumber,
    /// `:at`, without the colon.
    Named(String),
    /// `"text"`, without the quotes: a line of text, no quote inside it.
    Text(String),
    /// `\ text`, without the backslash, trimmed.
    Comment(String),
    Stack(StackComment),
    /// `(head`, the bracket hugging its head, without the bracket: a
    /// brief's nested statement, or a value and its companions
    /// (cad-core-103). `(` with a blank after it is a stack comment.
    Open(String),
    /// `)` after a word, a unit, a text or another `)`: what the last
    /// `Open` opened is closed (cad-core-103).
    Close,
    /// `:` on its own.
    DefStart,
    /// `;`
    DefEnd,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub(crate) kind: TokenKind,
    pub(crate) loc: Loc,
}

impl Token {
    pub fn kind(&self) -> &TokenKind {
        &self.kind
    }

    /// Where the token is written.
    pub fn loc(&self) -> Loc {
        self.loc
    }
}

#[derive(Debug, Default)]
pub struct Read {
    pub(crate) tokens: Vec<Token>,
    pub(crate) problems: Vec<Problem>,
}

impl Read {
    pub fn tokens(&self) -> &[Token] {
        &self.tokens
    }

    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }
}

struct Scan {
    chars: Vec<char>,
    i: usize,
    line: u32,
    col: u32,
}

impl Scan {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.i).copied()
    }

    fn peek_next(&self) -> Option<char> {
        self.chars
            .get(self.i..)
            .and_then(|rest| rest.get(1))
            .copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        // `i` is below the characters' count; a line or column past u32::MAX
        // stays at the last, as a position, never wraps
        self.i = self.i.saturating_add(1);
        if c == '\n' {
            self.line = self.line.saturating_add(1);
            self.col = 1;
        } else {
            self.col = self.col.saturating_add(1);
        }
        Some(c)
    }

    fn pos(&self) -> (u32, u32) {
        (self.line, self.col)
    }

    fn loc_from(&self, start: (u32, u32)) -> Loc {
        Loc {
            line: start.0,
            col: start.1,
            end_line: self.line,
            end_col: self.col,
        }
    }

    /// A run of non-whitespace characters, less the `)`s that close it
    /// (cad-core-103): a `)` with nothing but `)`s after it to the next
    /// blank is left to be read as a `Close`.
    fn run(&mut self) -> String {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c.is_whitespace() || (c == ')' && self.closes()) {
                break;
            }
            s.push(c);
            self.bump();
        }
        s
    }

    /// Whether the characters from here to the next blank are all `)`.
    fn closes(&self) -> bool {
        self.chars
            .get(self.i..)
            .unwrap_or_default()
            .iter()
            .take_while(|c| !c.is_whitespace())
            .all(|c| *c == ')')
    }

    fn skip_blanks(&mut self) {
        while let Some(c) = self.peek() {
            if c == '\n' || !c.is_whitespace() {
                break;
            }
            self.bump();
        }
    }
}

fn is_blank_or_end(c: Option<char>) -> bool {
    c.is_none_or(char::is_whitespace)
}

/// `[+-]?digits[.digits]`, nothing else.
fn parse_number(s: &str) -> Option<f64> {
    let body = s.strip_prefix(['+', '-']).unwrap_or(s);
    let (whole, frac) = match body.split_once('.') {
        Some((w, f)) => (w, Some(f)),
        None => (body, None),
    };
    let digits = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit());
    if !digits(whole) || frac.is_some_and(|f| !digits(f)) {
        return None;
    }
    s.parse().ok()
}

pub fn read(src: &str) -> Read {
    let mut sc = Scan {
        chars: src.chars().collect(),
        i: 0,
        line: 1,
        col: 1,
    };
    let mut out = Read::default();
    loop {
        while sc.peek().is_some_and(char::is_whitespace) {
            sc.bump();
        }
        let Some(c) = sc.peek() else { break };
        let start = sc.pos();
        if c == '\\' && is_blank_or_end(sc.peek_next()) {
            sc.bump();
            let mut text = String::new();
            while let Some(ch) = sc.peek() {
                if ch == '\n' {
                    break;
                }
                text.push(ch);
                sc.bump();
            }
            out.tokens.push(Token {
                kind: TokenKind::Comment(text.trim().to_owned()),
                loc: sc.loc_from(start),
            });
        } else if c == '"' {
            sc.bump();
            let mut text = String::new();
            let mut closed = false;
            while let Some(ch) = sc.peek() {
                if ch == '\n' {
                    break;
                }
                sc.bump();
                if ch == '"' {
                    closed = true;
                    break;
                }
                text.push(ch);
            }
            let loc = sc.loc_from(start);
            if closed {
                out.tokens.push(Token {
                    kind: TokenKind::Text(text),
                    loc,
                });
            } else {
                out.problems.push(Problem::new(
                    ProblemKind::BadText("no closing `\"` on the line".to_owned()),
                    loc,
                ));
            }
        } else if c == ')' {
            sc.bump();
            out.tokens.push(Token {
                kind: TokenKind::Close,
                loc: sc.loc_from(start),
            });
        } else if c == '(' && !is_blank_or_end(sc.peek_next()) {
            sc.bump();
            let head = sc.run();
            let loc = sc.loc_from(start);
            // a head that is no name (`(:at`, `(("`) is a word as before,
            // refused where it is read
            let kind = if head.is_empty() || head.starts_with(['(', ':', '"']) {
                TokenKind::Word(format!("({head}"))
            } else {
                TokenKind::Open(head)
            };
            out.tokens.push(Token { kind, loc });
        } else if c == '(' && is_blank_or_end(sc.peek_next()) {
            sc.bump();
            let mut text = String::new();
            let mut closed = false;
            while let Some(ch) = sc.bump() {
                if ch == ')' {
                    closed = true;
                    break;
                }
                text.push(ch);
            }
            let loc = sc.loc_from(start);
            if !closed {
                out.problems.push(Problem::new(
                    ProblemKind::BadStackComment("no closing `)`".to_owned()),
                    loc,
                ));
            } else {
                match split_effect(&text) {
                    Ok(sc_) => out.tokens.push(Token {
                        kind: TokenKind::Stack(sc_),
                        loc,
                    }),
                    Err(why) => out
                        .problems
                        .push(Problem::new(ProblemKind::BadStackComment(why), loc)),
                }
            }
        } else {
            let text = sc.run();
            let loc = sc.loc_from(start);
            if text == ":" {
                out.tokens.push(Token {
                    kind: TokenKind::DefStart,
                    loc,
                });
            } else if text == ";" {
                out.tokens.push(Token {
                    kind: TokenKind::DefEnd,
                    loc,
                });
            } else if let Some(ratio) = scale(&text) {
                // `1:2`: a drawing scale, drawn size to true size
                out.tokens.push(Token {
                    kind: TokenKind::Literal(Literal {
                        value: Some(ratio),
                        unit: Unit::Ratio,
                        diameter: false,
                    }),
                    loc,
                });
            } else if let Some(key) = text.strip_prefix(':') {
                out.tokens.push(Token {
                    kind: TokenKind::Named(key.to_owned()),
                    loc,
                });
            } else {
                let (diameter, body) = match text.strip_prefix('Ø') {
                    Some(rest) => (true, rest),
                    None => (false, text.as_str()),
                };
                // `10mm` and `10 mm` read the same: split a trailing unit off the number.
                let split = body
                    .find(|ch: char| ch.is_ascii_alphabetic())
                    .unwrap_or(body.len());
                let (digits, attached) = body.split_at(split);
                // `?` is a typed unknown of the unit that follows (Law 12)
                let value = if digits == "?" {
                    Some(None)
                } else {
                    parse_number(digits).map(Some)
                };
                match (value, attached) {
                    (Some(value), "") => number(&mut sc, &mut out, value, diameter, start),
                    (Some(value), unit) => match Unit::parse(unit) {
                        Some(unit) => attached_literal(&mut out, value, unit, diameter, loc),
                        None => {
                            out.problems.push(Problem::new(
                                ProblemKind::BadUnit(format!(
                                    "`{unit}` is not a unit; units are mm, deg and kg/m3"
                                )),
                                loc,
                            ));
                            out.tokens.push(Token {
                                kind: TokenKind::BareNumber,
                                loc,
                            });
                        }
                    },
                    (None, _) => out.tokens.push(Token {
                        kind: TokenKind::Word(text),
                        loc,
                    }),
                }
            }
        }
    }
    choices(out)
}

/// The alternatives written for one quantity, folded into one token: a
/// literal, then `:or` and a literal, once or twice. What is not one (`:or`
/// with no literal before or after it, alternatives of two units, a `?`, a
/// scale, more than three) is refused at the `:or`, and the first literal
/// stands alone.
fn choices(read: Read) -> Read {
    let Read {
        tokens,
        mut problems,
    } = read;
    let is_or =
        |t: Option<&Token>| matches!(t.map(|t| &t.kind), Some(TokenKind::Named(k)) if k == "or");
    let mut out: Vec<Token> = Vec::with_capacity(tokens.len());
    let mut it = tokens.into_iter().peekable();
    while let Some(t) = it.next() {
        let TokenKind::Literal(first) = t.kind else {
            if is_or(Some(&t)) {
                problems.push(Problem::new(
                    ProblemKind::BadChoice(
                        "`:or` follows the first alternative: `5 mm :or 3 mm`".to_owned(),
                    ),
                    t.loc,
                ));
            } else {
                out.push(t);
            }
            continue;
        };
        let mut alternatives = vec![first];
        let mut loc = t.loc;
        let mut refused = false;
        while is_or(it.peek()) {
            let Some(or) = it.next() else { break };
            let next = match it.peek().map(|n| &n.kind) {
                Some(TokenKind::Literal(l)) => Some(*l),
                Some(_) | None => None,
            };
            let why = match next {
                None => Some("`:or` is followed by another alternative of the same unit"),
                Some(l) if l.unit != first.unit || l.diameter != first.diameter => {
                    Some("the alternatives are of one unit, as the first is")
                }
                Some(_) if alternatives.len() >= 3 => Some("two or three alternatives at most"),
                Some(_) => None,
            };
            if let Some(next) = next.filter(|_| why.is_none()) {
                alternatives.push(next);
                if let Some(n) = it.next() {
                    loc = loc.through(n.loc);
                }
                continue;
            }
            if !refused {
                problems.push(Problem::new(
                    ProblemKind::BadChoice(why.unwrap_or_default().to_owned()),
                    or.loc,
                ));
            }
            refused = true;
            if next.is_some() {
                it.next();
            }
        }
        if alternatives.len() < 2 || refused {
            out.push(Token {
                kind: TokenKind::Literal(first),
                loc: t.loc,
            });
            continue;
        }
        let why = if first.unit == Unit::Ratio {
            Some("a drawing scale is not a choice point")
        } else if alternatives.iter().any(|a| a.value.is_none()) {
            Some("an alternative is a number: `?` is a question, not a choice")
        } else {
            None
        };
        if let Some(why) = why {
            problems.push(Problem::new(ProblemKind::BadChoice(why.to_owned()), loc));
            out.push(Token {
                kind: TokenKind::Literal(first),
                loc: t.loc,
            });
            continue;
        }
        out.push(Token {
            kind: TokenKind::Choice(alternatives),
            loc,
        });
    }
    Read {
        tokens: out,
        problems,
    }
}

/// `1:2` as the ratio it writes, drawn size over true size: two whole numbers,
/// neither zero.
fn scale(text: &str) -> Option<f64> {
    let (drawn, true_size) = text.split_once(':')?;
    let whole = |s: &str| {
        (!s.is_empty() && s.chars().all(|c| c.is_ascii_digit()))
            .then(|| s.parse::<u32>().ok())
            .flatten()
            .filter(|n| *n > 0)
    };
    Some(f64::from(whole(drawn)?) / f64::from(whole(true_size)?))
}

/// A literal whose unit was written against the number (`10mm`, `Ø20mm`, `?mm`).
fn attached_literal(out: &mut Read, value: Option<f64>, unit: Unit, diameter: bool, loc: Loc) {
    if diameter && unit != Unit::Mm {
        out.problems.push(Problem::new(
            ProblemKind::BadUnit("a diameter `Ø` is a length in mm, not an angle".to_owned()),
            loc,
        ));
        out.tokens.push(Token {
            kind: TokenKind::BareNumber,
            loc,
        });
    } else {
        out.tokens.push(Token {
            kind: TokenKind::Literal(Literal {
                value,
                unit,
                diameter,
            }),
            loc,
        });
    }
}

/// A number (or `?`) was read: it is a literal only if a unit follows on the same line.
fn number(sc: &mut Scan, out: &mut Read, value: Option<f64>, diameter: bool, start: (u32, u32)) {
    let num_loc = sc.loc_from(start);
    let save = (sc.i, sc.line, sc.col);
    sc.skip_blanks();
    let unit = match sc.peek() {
        Some('\n') | None => None,
        Some(_) => Unit::parse(&sc.run()),
    };
    match unit {
        Some(Unit::Deg | Unit::Off | Unit::Density) if diameter => {
            out.problems.push(Problem::new(
                ProblemKind::BadUnit("a diameter `Ø` is a length in mm, not an angle".to_owned()),
                sc.loc_from(start),
            ));
            out.tokens.push(Token {
                kind: TokenKind::BareNumber,
                loc: num_loc,
            });
        }
        Some(unit) => {
            out.tokens.push(Token {
                kind: TokenKind::Literal(Literal {
                    value,
                    unit,
                    diameter,
                }),
                loc: sc.loc_from(start),
            });
        }
        None => {
            (sc.i, sc.line, sc.col) = save;
            out.problems
                .push(Problem::new(ProblemKind::BareNumber, num_loc));
            out.tokens.push(Token {
                kind: TokenKind::BareNumber,
                loc: num_loc,
            });
        }
    }
}

fn split_effect(text: &str) -> Result<StackComment, String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut dashes = words.iter().enumerate().filter(|(_, w)| **w == "--");
    let Some((at, _)) = dashes.next() else {
        return Err("no `--` between inputs and outputs".to_owned());
    };
    if dashes.next().is_some() {
        return Err("more than one `--`".to_owned());
    }
    let Some((inputs, [_, outputs @ ..])) = words.split_at_checked(at) else {
        return Err("no `--` between inputs and outputs".to_owned());
    };
    let own = |s: &[&str]| s.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
    Ok(StackComment {
        inputs: own(inputs),
        outputs: own(outputs),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bracket hugging its head opens; a `)` after a word, a unit, a text
    /// or another `)` closes (cad-core-103).
    #[test]
    fn a_bracket_hugging_its_head_opens_and_a_trailing_one_closes() {
        let r = read("(define a :kind part (about length 90 deg))");
        assert!(r.problems.is_empty(), "{:?}", r.problems);
        let k: Vec<TokenKind> = r.tokens.into_iter().map(|t| t.kind).collect();
        assert_eq!(k[0], TokenKind::Open("define".into()));
        assert_eq!(k[1], TokenKind::Word("a".into()));
        assert_eq!(k[4], TokenKind::Open("about".into()));
        assert_eq!(k[5], TokenKind::Word("length".into()));
        assert!(matches!(&k[6], TokenKind::Literal(l) if l.unit == Unit::Deg));
        assert_eq!(k[7..], [TokenKind::Close, TokenKind::Close]);
        // a text, a word, a `?` closed
        let k = kinds("(c :considered \"a b\") (d e) (f :envelope ? ? ?)");
        assert_eq!(k[2], TokenKind::Text("a b".into()));
        assert_eq!(k[3], TokenKind::Close);
        assert_eq!(k[5..7], [TokenKind::Word("e".into()), TokenKind::Close]);
        assert_eq!(k[k.len() - 2..], [TokenKind::BareNumber, TokenKind::Close]);
    }

    /// `( a -- b )`, a blank after the bracket, is the stack comment it was;
    /// a `)` inside a word is the word's.
    #[test]
    fn a_stack_comment_and_a_word_holding_a_bracket_read_as_before() {
        assert!(matches!(
            &kinds("( a -- b )")[..],
            [TokenKind::Stack(sc)] if sc.inputs == ["a"] && sc.outputs == ["b"]
        ));
        assert_eq!(kinds("a)b"), [TokenKind::Word("a)b".into())]);
        assert_eq!(kinds("(:at"), [TokenKind::Word("(:at".into())]);
    }

    #[test]
    fn a_drawing_scale_is_a_literal_of_its_own_unit() {
        let r = read("1:2 1:1 2:1");
        let values: Vec<Option<f64>> = r
            .tokens
            .iter()
            .map(|t| match &t.kind {
                TokenKind::Literal(l) if l.unit == Unit::Ratio => l.value,
                other @ (TokenKind::Literal(_)
                | TokenKind::Choice(_)
                | TokenKind::Word(_)
                | TokenKind::BareNumber
                | TokenKind::Named(_)
                | TokenKind::Comment(_)
                | TokenKind::Text(_)
                | TokenKind::Stack(_)
                | TokenKind::Open(_)
                | TokenKind::Close
                | TokenKind::DefStart
                | TokenKind::DefEnd) => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(values, [Some(0.5), Some(1.0), Some(2.0)]);
        // a ratio with a zero, or not of whole numbers, is no scale
        for not in ["0:1", "1:0", "1.5:2", ":2"] {
            assert!(
                !matches!(read(not).tokens[0].kind, TokenKind::Literal(_)),
                "{not}"
            );
        }
    }

    #[test]
    fn a_quoted_text_is_one_token_and_closes_on_its_line() {
        assert_eq!(
            kinds("sheet :title \"Spindle housing, rev A\" :as d"),
            [
                TokenKind::Word("sheet".to_owned()),
                TokenKind::Named("title".to_owned()),
                TokenKind::Text("Spindle housing, rev A".to_owned()),
                TokenKind::Named("as".to_owned()),
                TokenKind::Word("d".to_owned()),
            ]
        );
        assert_eq!(kinds("\"\""), [TokenKind::Text(String::new())]);
        for open in ["\"no end", "\"no end\nnext \"x\""] {
            let r = read(open);
            assert!(
                matches!(
                    r.problems.first().map(|p| &p.kind),
                    Some(ProblemKind::BadText(_))
                ),
                "{open}: {:?}",
                r.problems
            );
        }
    }

    fn kinds(src: &str) -> Vec<TokenKind> {
        read(src).tokens.into_iter().map(|t| t.kind).collect()
    }

    fn lit(value: f64, unit: Unit, diameter: bool) -> TokenKind {
        TokenKind::Literal(Literal {
            value: Some(value),
            unit,
            diameter,
        })
    }

    /// `?` is a typed unknown of the unit after it (Law 12), written apart or against it.
    #[test]
    fn a_question_mark_is_a_literal_of_its_unit() {
        let unknown = |unit, diameter| {
            TokenKind::Literal(Literal {
                value: None,
                unit,
                diameter,
            })
        };
        assert_eq!(
            kinds("? mm Ø? mm ?deg Ø?mm"),
            [
                unknown(Unit::Mm, false),
                unknown(Unit::Mm, true),
                unknown(Unit::Deg, false),
                unknown(Unit::Mm, true),
            ]
        );
        // with no unit it is a bare number, refused as one
        let r = read("?\n");
        assert_eq!(r.tokens[0].kind, TokenKind::BareNumber);
        assert_eq!(r.problems[0].kind, ProblemKind::BareNumber);
    }

    #[test]
    fn unit_literals() {
        assert_eq!(
            kinds("10 mm 5 deg Ø10 mm 2.5 mm -3 mm"),
            vec![
                lit(10.0, Unit::Mm, false),
                lit(5.0, Unit::Deg, false),
                lit(10.0, Unit::Mm, true),
                lit(2.5, Unit::Mm, false),
                lit(-3.0, Unit::Mm, false),
            ]
        );
    }

    /// Red: a bare number is an error at the number's own span, and the next
    /// token is still read.
    #[test]
    fn bare_numbers_are_errors_with_spans() {
        let r = read("40 20 origin rect");
        let spans: Vec<(ProblemKind, u32, u32, u32)> = r
            .problems
            .iter()
            .map(|p| (p.kind.clone(), p.loc.line, p.loc.col, p.loc.end_col))
            .collect();
        assert_eq!(
            spans,
            vec![
                (ProblemKind::BareNumber, 1, 1, 3),
                (ProblemKind::BareNumber, 1, 4, 6),
            ]
        );
        assert_eq!(
            r.tokens.iter().map(|t| t.kind.clone()).collect::<Vec<_>>(),
            vec![
                TokenKind::BareNumber,
                TokenKind::BareNumber,
                TokenKind::Word("origin".into()),
                TokenKind::Word("rect".into()),
            ]
        );
    }

    /// Ruling 9: an attached unit reads exactly as the spaced one.
    #[test]
    fn attached_units_read_as_spaced() {
        assert_eq!(
            kinds("10mm 5deg Ø20mm 2.5mm -3mm"),
            kinds("10 mm 5 deg Ø20 mm 2.5 mm -3 mm")
        );
        assert_eq!(
            kinds("10mm Ø20mm"),
            vec![lit(10.0, Unit::Mm, false), lit(20.0, Unit::Mm, true)]
        );
        assert!(read("10mm Ø20mm 5deg").problems.is_empty());
    }

    #[test]
    fn attached_units_span_the_whole_token() {
        let r = read("a Ø20mm");
        let locs: Vec<(u32, u32)> = r
            .tokens
            .iter()
            .map(|t| (t.loc.col, t.loc.end_col))
            .collect();
        assert_eq!(locs, vec![(1, 2), (3, 8)]);
    }

    /// Red: `10 in` is not a unit. Spaced, the number is bare; attached, the unit is named.
    #[test]
    fn an_unknown_unit_is_an_error_spaced_or_attached() {
        let spaced = read("10 in");
        assert_eq!(spaced.problems.len(), 1);
        assert_eq!(spaced.problems[0].kind, ProblemKind::BareNumber);
        let attached = read("10in");
        assert_eq!(attached.problems.len(), 1);
        assert!(matches!(attached.problems[0].kind, ProblemKind::BadUnit(_)));
        assert_eq!(attached.problems[0].loc.end_col, 5);
        assert!(matches!(read("10in").tokens[0].kind, TokenKind::BareNumber));
    }

    #[test]
    fn a_bare_number_stays_an_error_beside_attached_ones() {
        let r = read("10mm 20 30mm");
        assert_eq!(r.problems.len(), 1);
        assert_eq!(r.problems[0].kind, ProblemKind::BareNumber);
        assert_eq!((r.problems[0].loc.col, r.problems[0].loc.end_col), (6, 8));
    }

    #[test]
    fn an_attached_diameter_in_degrees_is_refused() {
        let r = read("Ø10deg");
        assert!(matches!(r.problems[0].kind, ProblemKind::BadUnit(_)));
    }

    #[test]
    fn a_word_that_starts_with_digits_and_letters_is_a_unit_error_not_a_word() {
        assert_eq!(read("2d").problems.len(), 1);
    }

    #[test]
    fn a_unit_on_the_next_line_does_not_count() {
        let r = read("40\nmm");
        assert_eq!(r.problems.len(), 1);
        assert_eq!(r.problems[0].loc.line, 1);
    }

    #[test]
    fn an_unknown_unit_leaves_the_number_bare() {
        let r = read("40 kg");
        assert_eq!(r.problems.len(), 1);
        assert_eq!(
            r.tokens.iter().map(|t| t.kind.clone()).collect::<Vec<_>>(),
            vec![TokenKind::BareNumber, TokenKind::Word("kg".into())]
        );
    }

    #[test]
    fn a_diameter_in_degrees_is_refused() {
        let r = read("Ø10 deg");
        assert_eq!(r.problems.len(), 1);
        assert!(matches!(r.problems[0].kind, ProblemKind::BadUnit(_)));
    }

    #[test]
    fn comments_and_stack_comments() {
        assert_eq!(
            kinds("pad \\ raise a solid\n( sketch length -- solid )"),
            vec![
                TokenKind::Word("pad".into()),
                TokenKind::Comment("raise a solid".into()),
                TokenKind::Stack(StackComment {
                    inputs: vec!["sketch".into(), "length".into()],
                    outputs: vec!["solid".into()],
                }),
            ]
        );
        assert_eq!(
            kinds("( -- sketch )"),
            vec![TokenKind::Stack(StackComment {
                inputs: vec![],
                outputs: vec!["sketch".into()],
            })]
        );
    }

    #[test]
    fn malformed_stack_comments_are_errors() {
        for src in ["( a b )", "( a -- b -- c )", "( a -- b"] {
            let r = read(src);
            assert_eq!(r.problems.len(), 1, "{src}");
            assert!(matches!(
                r.problems[0].kind,
                ProblemKind::BadStackComment(_)
            ));
            assert!(r.tokens.is_empty());
        }
    }

    #[test]
    fn named_values_and_definition_marks() {
        assert_eq!(
            kinds(": xy :at 0 mm ;"),
            vec![
                TokenKind::DefStart,
                TokenKind::Word("xy".into()),
                TokenKind::Named("at".into()),
                lit(0.0, Unit::Mm, false),
                TokenKind::DefEnd,
            ]
        );
    }

    /// Spans are line and column, 1-based, counted in characters (`Ø` is one).
    #[test]
    fn spans_count_characters() {
        let r = read("a\n  Ø10 mm pad");
        let locs: Vec<(u32, u32, u32, u32)> = r
            .tokens
            .iter()
            .map(|t| (t.loc.line, t.loc.col, t.loc.end_line, t.loc.end_col))
            .collect();
        assert_eq!(locs, vec![(1, 1, 1, 2), (2, 3, 2, 9), (2, 10, 2, 13)]);
    }

    #[test]
    fn a_backslash_inside_a_token_is_not_a_comment() {
        assert_eq!(kinds("a\\b"), vec![TokenKind::Word("a\\b".into())]);
    }
}
