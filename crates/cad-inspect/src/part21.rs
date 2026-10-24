//! ISO 10303-21, the exchange structure's syntax: a header of entities
//! without names and a data section of numbered instances, each a simple
//! entity `#12 = NAME(params);` or a complex one `#12 = (A(..) B(..));`. A
//! parameter is an integer, a real, a string, an enumeration (`.T.`), a
//! reference (`#3`), unset (`$`), derived (`*`), a list, or a typed value
//! (`LENGTH_MEASURE(1.E-07)`). Comments (`/* */`) are dropped. What is read
//! here is syntax only: what an entity means is `brep`'s.

use std::collections::BTreeMap;

/// One parameter of an entity.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Param {
    Integer(i64),
    Real(f64),
    Text(String),
    Enum(String),
    Ref(u64),
    Unset,
    Derived,
    List(Vec<Param>),
    Typed(String, Vec<Param>),
}

/// An entity record: its type name and parameters.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Record {
    pub(crate) name: String,
    pub(crate) params: Vec<Param>,
}

/// A data section instance: one record, or several (a complex entity).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Instance {
    Simple(Record),
    Complex(Vec<Record>),
}

impl Instance {
    /// The record of type `name` it is or holds.
    pub(crate) fn part(&self, name: &str) -> Option<&Record> {
        match self {
            Instance::Simple(r) => (r.name == name).then_some(r),
            Instance::Complex(rs) => rs.iter().find(|r| r.name == name),
        }
    }

    /// Its type name: a complex entity's, its parts' joined by `+`.
    pub(crate) fn name(&self) -> String {
        match self {
            Instance::Simple(r) => r.name.clone(),
            Instance::Complex(rs) => rs
                .iter()
                .map(|r| r.name.as_str())
                .collect::<Vec<_>>()
                .join("+"),
        }
    }
}

/// An exchange structure: the header's records and the data section's
/// instances by number, each with the line it starts on.
#[derive(Clone, Debug, Default)]
pub(crate) struct Exchange {
    pub(crate) header: Vec<Record>,
    pub(crate) data: BTreeMap<u64, (Instance, usize)>,
}

/// Why the text is not an exchange structure: what was expected, and the
/// line it was not found on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SyntaxError {
    pub(crate) line: usize,
    pub(crate) why: String,
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Keyword(String),
    Ref(u64),
    Integer(i64),
    Real(f64),
    Text(String),
    Enum(String),
    Dollar,
    Star,
    Open,
    Close,
    Comma,
    Equals,
    Semi,
}

fn describe(t: Option<&(Token, usize)>) -> String {
    match t {
        None => "the end of the text".to_owned(),
        Some((t, _)) => format!("{t:?}"),
    }
}

/// The text's tokens, each with its line.
fn tokens(text: &str) -> Result<Vec<(Token, usize)>, SyntaxError> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut line = 1usize;
    let at = |k: usize| chars.get(k).copied();
    let err = |at_line: usize, why: String| SyntaxError { line: at_line, why };
    while let Some(c) = at(i) {
        let next = i.saturating_add(1);
        match c {
            '\n' => {
                line = line.saturating_add(1);
                i = next;
            }
            c if c.is_whitespace() => i = next,
            '/' if at(next) == Some('*') => {
                let mut k = next.saturating_add(1);
                loop {
                    match at(k) {
                        None => return Err(err(line, "a comment not closed".to_owned())),
                        Some('*') if at(k.saturating_add(1)) == Some('/') => {
                            i = k.saturating_add(2);
                            break;
                        }
                        Some('\n') => line = line.saturating_add(1),
                        Some(_) => {}
                    }
                    k = k.saturating_add(1);
                }
            }
            '\'' => {
                let mut s = String::new();
                let mut k = next;
                loop {
                    match at(k) {
                        None => return Err(err(line, "a string not closed".to_owned())),
                        Some('\'') if at(k.saturating_add(1)) == Some('\'') => {
                            s.push('\'');
                            k = k.saturating_add(2);
                        }
                        Some('\'') => break,
                        Some(ch) => {
                            if ch == '\n' {
                                line = line.saturating_add(1);
                            }
                            s.push(ch);
                            k = k.saturating_add(1);
                        }
                    }
                }
                out.push((Token::Text(s), line));
                i = k.saturating_add(1);
            }
            '#' => {
                let mut k = next;
                while at(k).is_some_and(|d| d.is_ascii_digit()) {
                    k = k.saturating_add(1);
                }
                let digits: String = chars.get(next..k).unwrap_or_default().iter().collect();
                let n = digits
                    .parse()
                    .map_err(|_| err(line, format!("`#{digits}` is not an instance number")))?;
                out.push((Token::Ref(n), line));
                i = k;
            }
            '.' if at(next).is_some_and(|d| d.is_ascii_alphabetic() || d == '_') => {
                let mut k = next;
                while at(k).is_some_and(|d| d.is_ascii_alphanumeric() || d == '_') {
                    k = k.saturating_add(1);
                }
                if at(k) != Some('.') {
                    return Err(err(line, "an enumeration not closed by `.`".to_owned()));
                }
                let word: String = chars.get(next..k).unwrap_or_default().iter().collect();
                out.push((Token::Enum(word), line));
                i = k.saturating_add(1);
            }
            c if c.is_ascii_digit() || c == '-' || c == '+' || c == '.' => {
                let mut k = next;
                while at(k)
                    .is_some_and(|d| d.is_ascii_digit() || matches!(d, '.' | 'E' | 'e' | '-' | '+'))
                {
                    k = k.saturating_add(1);
                }
                let word: String = chars.get(i..k).unwrap_or_default().iter().collect();
                let token = if word.contains(['.', 'E', 'e']) {
                    Token::Real(
                        word.parse()
                            .map_err(|_| err(line, format!("`{word}` is not a real")))?,
                    )
                } else {
                    Token::Integer(
                        word.parse()
                            .map_err(|_| err(line, format!("`{word}` is not an integer")))?,
                    )
                };
                out.push((token, line));
                i = k;
            }
            c if c.is_ascii_alphabetic() || c == '!' || c == '_' => {
                let mut k = next;
                while at(k).is_some_and(|d| d.is_ascii_alphanumeric() || d == '_' || d == '-') {
                    k = k.saturating_add(1);
                }
                let word: String = chars.get(i..k).unwrap_or_default().iter().collect();
                out.push((Token::Keyword(word), line));
                i = k;
            }
            '$' => {
                out.push((Token::Dollar, line));
                i = next;
            }
            '*' => {
                out.push((Token::Star, line));
                i = next;
            }
            '(' => {
                out.push((Token::Open, line));
                i = next;
            }
            ')' => {
                out.push((Token::Close, line));
                i = next;
            }
            ',' => {
                out.push((Token::Comma, line));
                i = next;
            }
            '=' => {
                out.push((Token::Equals, line));
                i = next;
            }
            ';' => {
                out.push((Token::Semi, line));
                i = next;
            }
            other => return Err(err(line, format!("`{other}` is not ISO 10303-21"))),
        }
    }
    Ok(out)
}

struct Parser {
    tokens: Vec<(Token, usize)>,
    at: usize,
}

impl Parser {
    fn peek(&self) -> Option<&(Token, usize)> {
        self.tokens.get(self.at)
    }

    fn line(&self) -> usize {
        self.peek()
            .or_else(|| self.tokens.last())
            .map_or(1, |(_, l)| *l)
    }

    fn next(&mut self) -> Option<(Token, usize)> {
        let t = self.tokens.get(self.at).cloned();
        self.at = self.at.saturating_add(1);
        t
    }

    fn fail<T>(&self, why: String) -> Result<T, SyntaxError> {
        Err(SyntaxError {
            line: self.line(),
            why,
        })
    }

    fn expect(&mut self, want: &Token) -> Result<(), SyntaxError> {
        match self.next() {
            Some((t, _)) if t == *want => Ok(()),
            got => {
                self.at = self.at.saturating_sub(1);
                self.fail(format!(
                    "expected {want:?}, found {}",
                    describe(got.as_ref())
                ))
            }
        }
    }

    fn keyword(&mut self, want: &str) -> Result<(), SyntaxError> {
        self.expect(&Token::Keyword(want.to_owned()))
    }

    /// `( p, p, … )`, the opening parenthesis read already.
    fn list(&mut self) -> Result<Vec<Param>, SyntaxError> {
        let mut out = Vec::new();
        if matches!(self.peek(), Some((Token::Close, _))) {
            self.next();
            return Ok(out);
        }
        loop {
            out.push(self.param()?);
            match self.next() {
                Some((Token::Comma, _)) => {}
                Some((Token::Close, _)) => return Ok(out),
                got => {
                    return self.fail(format!(
                        "expected `,` or `)` in a list, found {}",
                        describe(got.as_ref())
                    ));
                }
            }
        }
    }

    fn param(&mut self) -> Result<Param, SyntaxError> {
        match self.next() {
            Some((Token::Integer(n), _)) => Ok(Param::Integer(n)),
            Some((Token::Real(x), _)) => Ok(Param::Real(x)),
            Some((Token::Text(s), _)) => Ok(Param::Text(s)),
            Some((Token::Enum(s), _)) => Ok(Param::Enum(s)),
            Some((Token::Ref(n), _)) => Ok(Param::Ref(n)),
            Some((Token::Dollar, _)) => Ok(Param::Unset),
            Some((Token::Star, _)) => Ok(Param::Derived),
            Some((Token::Open, _)) => Ok(Param::List(self.list()?)),
            Some((Token::Keyword(k), _)) => {
                self.expect(&Token::Open)?;
                Ok(Param::Typed(k, self.list()?))
            }
            got => self.fail(format!(
                "expected a parameter, found {}",
                describe(got.as_ref())
            )),
        }
    }

    /// `NAME(params)`.
    fn record(&mut self) -> Result<Record, SyntaxError> {
        match self.next() {
            Some((Token::Keyword(name), _)) => {
                self.expect(&Token::Open)?;
                Ok(Record {
                    name,
                    params: self.list()?,
                })
            }
            got => self.fail(format!(
                "expected an entity name, found {}",
                describe(got.as_ref())
            )),
        }
    }
}

/// Parse an exchange structure.
pub(crate) fn parse(text: &str) -> Result<Exchange, SyntaxError> {
    let mut p = Parser {
        tokens: tokens(text)?,
        at: 0,
    };
    p.keyword("ISO-10303-21")?;
    p.expect(&Token::Semi)?;
    p.keyword("HEADER")?;
    p.expect(&Token::Semi)?;
    let mut ex = Exchange::default();
    while !matches!(p.peek(), Some((Token::Keyword(k), _)) if k == "ENDSEC") {
        ex.header.push(p.record()?);
        p.expect(&Token::Semi)?;
    }
    p.keyword("ENDSEC")?;
    p.expect(&Token::Semi)?;
    p.keyword("DATA")?;
    if matches!(p.peek(), Some((Token::Open, _))) {
        // a named data section's parameters
        p.next();
        p.list()?;
    }
    p.expect(&Token::Semi)?;
    loop {
        match p.next() {
            Some((Token::Ref(n), line)) => {
                p.expect(&Token::Equals)?;
                let instance = if matches!(p.peek(), Some((Token::Open, _))) {
                    p.next();
                    let mut parts = Vec::new();
                    while !matches!(p.peek(), Some((Token::Close, _))) {
                        parts.push(p.record()?);
                    }
                    p.next();
                    Instance::Complex(parts)
                } else {
                    Instance::Simple(p.record()?)
                };
                p.expect(&Token::Semi)?;
                if ex.data.insert(n, (instance, line)).is_some() {
                    return Err(SyntaxError {
                        line,
                        why: format!("#{n} is defined twice"),
                    });
                }
            }
            Some((Token::Keyword(k), _)) if k == "ENDSEC" => break,
            got => {
                return p.fail(format!(
                    "expected an instance or ENDSEC, found {}",
                    describe(got.as_ref())
                ));
            }
        }
    }
    p.expect(&Token::Semi)?;
    // further data sections are not read; the end is all that is asked
    Ok(ex)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_and_complex_instances_are_read_with_every_kind_of_parameter() {
        let ex = parse(
            "ISO-10303-21;\nHEADER;\nFILE_SCHEMA(('AP214'));\nENDSEC;\nDATA;\n\
             /* a comment */ #1 = A('it''s',(1,-2.5E-1),.T.,$,*,#2,M(1.E-07));\n\
             #2 = ( B() C(3) );\nENDSEC;\nEND-ISO-10303-21;\n",
        )
        .unwrap();
        assert_eq!(ex.header[0].name, "FILE_SCHEMA");
        let (a, line) = &ex.data[&1];
        assert_eq!(*line, 6);
        let Instance::Simple(r) = a else { panic!() };
        assert_eq!(
            r.params,
            vec![
                Param::Text("it's".to_owned()),
                Param::List(vec![Param::Integer(1), Param::Real(-0.25)]),
                Param::Enum("T".to_owned()),
                Param::Unset,
                Param::Derived,
                Param::Ref(2),
                Param::Typed("M".to_owned(), vec![Param::Real(1e-7)]),
            ]
        );
        assert_eq!(ex.data[&2].0.name(), "B+C");
        assert_eq!(ex.data[&2].0.part("C").unwrap().params, [Param::Integer(3)]);
    }

    #[test]
    fn a_broken_text_is_refused_at_its_line() {
        let e = parse("ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n#1 = A(1,;\n").unwrap_err();
        assert_eq!(e.line, 5);
        let e = parse("ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n#1 = A(1);\n#1 = B(2);\nENDSEC;\n")
            .unwrap_err();
        assert!(e.why.contains("twice"), "{e:?}");
    }
}
