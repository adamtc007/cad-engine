//! A brief's boxes drawn (T8.8, cad-core-051; the owner's ruling of
//! 2026-12-02, "the app": a table of coordinates is not something a
//! designer can judge). From the brief alone, with no kernel: one SVG sheet
//! for each state with each combination of the alternatives taken, as the
//! report arranges them.
//!
//! Each sheet holds three views in third-angle projection, as a drawing
//! office lays them out: from above (x across the sheet, y up it, so the
//! front is nearest the view below), from the side (the front: x across, z
//! up) under it, and from the end (the right: y across, z up) beside that.
//! Every box is outlined in each view and carries its item number; the parts
//! list under the views names each one. A connection's own box, where it
//! says its size (cad-core-060), is drawn as a box and marked as a
//! connection; a box lying inside another is drawn dashed and marked so
//! (cad-core-097). The external envelope is outlined
//! dashed in each view, with its length, width and height dimensioned; a
//! limit on one of those sizes is marked on its dimension, red where it is
//! not met. A connection that does not close is a red line from where the
//! part should meet the other to where it stands, noted with its gap. Every
//! sheet of one brief is drawn at one scale, from a drawing office's list,
//! in the same frame, so a box that does not move between states stands in
//! the same place on each sheet; the scale is shown.
//!
//! Each view's group carries the scale, so a rectangle's figures are the
//! box's own in mm (up the sheet is the figure negated). Figures are printed
//! to the thousandth of a mm and the order is the report's, so the same
//! brief gives the same bytes.

use super::{Arrangement, Closure, Concept, FromBoxes, Required};
use std::fmt::Write as _;

/// The sheet's width, A3 landscape, in mm; its height is A3's unless the
/// notes need more.
const SHEET: [f64; 2] = [420.0, 297.0];
/// The margin round the sheet's edge, in mm.
const MARGIN: f64 = 20.0;
/// The space between two views, for their dimensions and titles, in mm.
const BETWEEN: f64 = 30.0;
/// How much of the sheet the views may take, across and down, in mm.
const ROOM: [f64; 2] = [350.0, 190.0];
/// The scales a drawing office draws at, as `1:n`.
const SCALES: [f64; 19] = [
    1.0, 2.0, 5.0, 10.0, 20.0, 25.0, 50.0, 100.0, 200.0, 250.0, 500.0, 1000.0, 2000.0, 2500.0,
    5000.0, 10000.0, 20000.0, 50000.0, 100_000.0,
];
/// A line of text in the notes, in mm.
const LINE: f64 = 5.0;
/// The notes' text size, in mm.
const NOTE: f64 = 3.0;
/// A character of the notes taken as this much of the text size wide.
const CHAR: f64 = 0.6;
/// How far a note's lines after its first are set in, in mm.
const INDENT: f64 = 4.0;

/// The sheet's width before the views widen it.
fn pick_w(sheet: [f64; 2]) -> f64 {
    let [w, _] = sheet;
    w
}

/// A note broken into lines that fit `room` mm at the notes' size: at the
/// spaces where it can, a word longer than a line cut where it must.
fn wrapped(note: &str, room: f64) -> Vec<String> {
    let most = (room / (NOTE * CHAR)).floor();
    let most = if most >= 1.0 {
        most.to_string().parse::<usize>().unwrap_or(1)
    } else {
        1
    };
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in note.split(' ') {
        let mut word = word.to_owned();
        loop {
            let len = line.chars().count();
            let wl = word.chars().count();
            if len == 0 && wl <= most {
                line = word;
                break;
            }
            if len > 0 && len.saturating_add(1).saturating_add(wl) <= most {
                line.push(' ');
                line.push_str(&word);
                break;
            }
            if len > 0 {
                lines.push(std::mem::take(&mut line));
                continue;
            }
            // a word longer than a line: cut it
            let head: String = word.chars().take(most).collect();
            word = word.chars().skip(most).collect();
            lines.push(head);
        }
    }
    if !line.is_empty() || lines.is_empty() {
        lines.push(line);
    }
    lines
}

/// The red of a mark: a gap, a limit not met.
const RED: &str = "#c00000";

/// A figure as the sheet prints it: to the thousandth, no negative zero.
fn num(x: f64) -> String {
    format!("{}", (x * 1000.0).round() / 1000.0 + 0.0)
}

fn escaped(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn pick(v: [f64; 3], i: usize) -> f64 {
    let [v0, v1, v2] = v;
    match i {
        0 => v0,
        1 => v1,
        _ => v2,
    }
}

/// One view on the sheet: its title, the two axes of the brief it shows
/// across and up the sheet, and where it stands.
struct View {
    title: &'static str,
    across: usize,
    up: usize,
    /// The sheet's point where the frame's lowest `across` and highest `up`
    /// figures fall: the view's top left corner.
    left: f64,
    top: f64,
}

impl View {
    /// Where a point of the brief, in mm, falls on the sheet.
    fn at(&self, frame: &Frame, p: [f64; 3]) -> [f64; 2] {
        [
            self.left + (pick(p, self.across) - pick(frame.lo, self.across)) / frame.scale,
            self.top + (pick(frame.hi, self.up) - pick(p, self.up)) / frame.scale,
        ]
    }

    /// The group's transform: the brief's mm to the sheet's, up negated.
    fn transform(&self, frame: &Frame) -> String {
        let tx = self.left - pick(frame.lo, self.across) / frame.scale;
        let ty = self.top + pick(frame.hi, self.up) / frame.scale;
        format!(
            "translate({} {}) scale({})",
            num(tx),
            num(ty),
            1.0 / frame.scale
        )
    }

    /// A box as this view sees it, in the brief's mm: x, y (up negated),
    /// width and height.
    fn rect(&self, lo: [f64; 3], hi: [f64; 3]) -> [f64; 4] {
        let (a0, a1) = (pick(lo, self.across), pick(hi, self.across));
        let (u0, u1) = (pick(lo, self.up), pick(hi, self.up));
        [a0, -u1, a1 - a0, u1 - u0]
    }
}

/// What every sheet of one brief shares: the scale (`1:scale`) and the
/// frame, the box round every box of every arrangement.
struct Frame {
    scale: f64,
    lo: [f64; 3],
    hi: [f64; 3],
}

impl Frame {
    fn of(arrangements: &[Arrangement]) -> Frame {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for a in arrangements {
            for (_, l, h) in a.boxes() {
                lo = [0, 1, 2].map(|i| pick(lo, i).min(pick(l, i)));
                hi = [0, 1, 2].map(|i| pick(hi, i).max(pick(h, i)));
            }
        }
        if lo.iter().any(|x| !x.is_finite()) {
            (lo, hi) = ([0.0; 3], [0.0; 3]);
        }
        let [x, y, z] = [0, 1, 2].map(|i| pick(hi, i) - pick(lo, i));
        let [across, down] = ROOM;
        let fits = |d: f64| (x + y) / d <= across && (y + z) / d <= down;
        let scale = SCALES
            .iter()
            .copied()
            .find(|d| fits(*d))
            .unwrap_or(100_000.0);
        Frame { scale, lo, hi }
    }
}

/// A sheet for each arrangement of the concept, in the report's order: its
/// name (the state, then each alternative taken, by its own name, joined by
/// `--`; `every-state` where the brief names no state) and its SVG; none
/// for a domain, which has no boxes (cad-core-079).
pub fn sheets(c: &Concept) -> Vec<(String, String)> {
    // a domain has no boxes, so no sheet (cad-core-079)
    if c.domain {
        return Vec::new();
    }
    let frame = Frame::of(&c.arrangements);
    let product = c
        .nodes
        .iter()
        .find(|n| n.kind == "product")
        .map_or("", |n| n.path.as_str());
    let mut out: Vec<(String, String)> = Vec::new();
    for a in &c.arrangements {
        let mut name = if a.state().is_empty() {
            "every-state".to_owned()
        } else {
            a.state().to_owned()
        };
        for t in a.taking() {
            name.push_str("--");
            name.push_str(t.rsplit('.').next().unwrap_or(t));
        }
        let name: String = name
            .chars()
            .map(|ch| {
                if ch.is_ascii_alphanumeric() || ch == '-' || ch == '.' {
                    ch
                } else {
                    '-'
                }
            })
            .collect();
        let mut unique = name.clone();
        let mut n: u32 = 1;
        while out.iter().any(|(m, _)| *m == unique) {
            n = n.saturating_add(1);
            unique = format!("{name}-{n}");
        }
        out.push((unique, sheet(product, a, &frame)));
    }
    out
}

/// Text on the sheet, at a point of the sheet.
fn text(svg: &mut String, at: [f64; 2], size: f64, attrs: &str, body: &str) {
    let [x, y] = at;
    let _ = writeln!(
        svg,
        "<text x=\"{}\" y=\"{}\" font-size=\"{size}\"{attrs}>{}</text>",
        num(x),
        num(y),
        escaped(body)
    );
}

/// A dimension: a line between two points of the sheet with a tick at each
/// end, and its text beside it (turned to read up the sheet where the line
/// is upright).
fn dimension(
    svg: &mut String,
    from: [f64; 2],
    to: [f64; 2],
    attrs: &str,
    colour: &str,
    body: &str,
) {
    let ([x0, y0], [x1, y1]) = (from, to);
    let _ = writeln!(
        svg,
        "<g stroke=\"{colour}\" stroke-width=\"0.25\"><line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"/><line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"/><line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"/></g>",
        num(x0),
        num(y0),
        num(x1),
        num(y1),
        num(x0 - 1.0),
        num(y0 + 1.0),
        num(x0 + 1.0),
        num(y0 - 1.0),
        num(x1 - 1.0),
        num(y1 + 1.0),
        num(x1 + 1.0),
        num(y1 - 1.0),
    );
    let (mx, my) = (f64::midpoint(x0, x1), f64::midpoint(y0, y1));
    let upright = (x1 - x0).abs() < (y1 - y0).abs();
    let place = if upright {
        format!(
            " text-anchor=\"middle\" fill=\"{colour}\" transform=\"rotate(-90 {} {})\"",
            num(mx - 1.5),
            num(my)
        )
    } else {
        format!(" text-anchor=\"middle\" fill=\"{colour}\"")
    };
    let at = if upright {
        [mx - 1.5, my]
    } else {
        [mx, my - 1.5]
    };
    text(svg, at, 3.0, &format!("{place}{attrs}"), body);
}

fn sheet(product: &str, a: &Arrangement, frame: &Frame) -> String {
    let fw = (pick(frame.hi, 0) - pick(frame.lo, 0)) / frame.scale;
    let fd = (pick(frame.hi, 1) - pick(frame.lo, 1)) / frame.scale;
    let sheet_wide = pick_w(SHEET).max(MARGIN + fw + BETWEEN + fd + 25.0 + MARGIN);
    let fh = (pick(frame.hi, 2) - pick(frame.lo, 2)) / frame.scale;
    let top = MARGIN + 8.0;
    let views = [
        View {
            title: "from above",
            across: 0,
            up: 1,
            left: MARGIN,
            top,
        },
        View {
            title: "from the side",
            across: 0,
            up: 2,
            left: MARGIN,
            top: top + fd + BETWEEN,
        },
        View {
            title: "from the end",
            across: 1,
            up: 2,
            left: MARGIN + fw + BETWEEN,
            top: top + fd + BETWEEN,
        },
    ];
    let boxes = a.boxes();
    let line = 0.35 * frame.scale;
    let mut body = String::new();

    // the envelope, round this arrangement's boxes
    let lo = boxes.iter().fold([f64::INFINITY; 3], |m, (_, l, _)| {
        [0, 1, 2].map(|i| pick(m, i).min(pick(*l, i)))
    });
    let hi = boxes.iter().fold([f64::NEG_INFINITY; 3], |m, (_, _, h)| {
        [0, 1, 2].map(|i| pick(m, i).max(pick(*h, i)))
    });
    let any = !boxes.is_empty();

    for v in &views {
        let [tx, ty] = [v.left, v.top - 3.0];
        text(&mut body, [tx, ty], 3.5, "", v.title);
        let _ = writeln!(
            body,
            "<g data-view=\"{}\" transform=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"{}\">",
            v.title,
            v.transform(frame),
            num(line)
        );
        if any {
            let [x, y, w, h] = v.rect(lo, hi);
            let _ = writeln!(
                body,
                "<rect data-envelope=\"\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" stroke=\"grey\" stroke-dasharray=\"{} {}\"/>",
                num(x),
                num(y),
                num(w),
                num(h),
                num(4.0 * frame.scale),
                num(2.0 * frame.scale)
            );
        }
        for (p, l, h) in &boxes {
            let [x, y, w, hh] = v.rect(*l, *h);
            // a connection's own box is marked as one (cad-core-060), and
            // an interface's (cad-core-070)
            let mut joint = if a.is_joint(p) {
                " data-connection=\"\"".to_owned()
            } else if a.is_side(p) {
                " data-interface=\"\"".to_owned()
            } else {
                String::new()
            };
            // a box inside another, dashed, so it is not taken for an
            // overlap (cad-core-097)
            if a.is_inside(p) {
                let _ = write!(
                    joint,
                    " data-inside=\"\" stroke-dasharray=\"{} {}\"",
                    num(3.0 * frame.scale),
                    num(1.5 * frame.scale)
                );
            }
            let _ = writeln!(
                body,
                "<rect data-box=\"{}\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"{joint}/>",
                escaped(p),
                num(x),
                num(y),
                num(w),
                num(hh)
            );
        }
        for (k, should, is) in a.gaps() {
            let ([x0, y0], [x1, y1]) = (
                [pick(*should, v.across), -pick(*should, v.up)],
                [pick(*is, v.across), -pick(*is, v.up)],
            );
            let _ = writeln!(
                body,
                "<line data-gap=\"{}\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{RED}\" stroke-width=\"{}\"/>",
                escaped(k),
                num(x0),
                num(y0),
                num(x1),
                num(y1),
                num(0.5 * frame.scale)
            );
            for [cx, cy] in [[x0, y0], [x1, y1]] {
                let _ = writeln!(
                    body,
                    "<circle data-gap=\"{}\" cx=\"{}\" cy=\"{}\" r=\"{}\" stroke=\"{RED}\"/>",
                    escaped(k),
                    num(cx),
                    num(cy),
                    num(1.2 * frame.scale)
                );
            }
        }
        body.push_str("</g>\n");

        // item numbers, at each box's middle, moved down clear of one
        // already written there
        let mut written: Vec<[f64; 2]> = Vec::new();
        for (i, (_, l, h)) in boxes.iter().enumerate() {
            let mid = [0, 1, 2].map(|j| f64::midpoint(pick(*l, j), pick(*h, j)));
            let [x, mut y] = v.at(frame, mid);
            y += 1.0;
            let mut tries: u32 = 0;
            while tries < 40
                && written
                    .iter()
                    .any(|[wx, wy]| (wx - x).abs() < 4.0 && (wy - y).abs() < 3.0)
            {
                y += 3.0;
                tries = tries.saturating_add(1);
            }
            written.push([x, y]);
            text(
                &mut body,
                [x, y],
                2.8,
                " text-anchor=\"middle\"",
                &(i.saturating_add(1)).to_string(),
            );
        }
        for (i, (_, should, is)) in a.gaps().iter().enumerate() {
            let [x0, y0] = v.at(frame, *should);
            let [x1, y1] = v.at(frame, *is);
            text(
                &mut body,
                [x0.max(x1) + 2.0, y0.min(y1) - 1.0],
                2.8,
                &format!(" fill=\"{RED}\""),
                &format!("gap {}", i.saturating_add(1)),
            );
        }
    }

    // the envelope's three sizes, each with any limit on it
    let marks = |axis: usize| {
        let mut said = String::new();
        let mut not_met = false;
        let mut met = false;
        for (_, verdict, on) in a.verdicts_on_sizes() {
            if on != Some(axis) {
                continue;
            }
            match verdict {
                FromBoxes::Met(_) => {
                    met = true;
                }
                FromBoxes::NotMet { by, .. } => {
                    not_met = true;
                    let _ = write!(said, ": limit not met, by {} mm", num(*by));
                }
                FromBoxes::NotYetTestable(_) | FromBoxes::SetAside | FromBoxes::MetSoFar { .. } => {
                }
            }
        }
        if not_met {
            (" data-limit=\"not met\"", RED, said)
        } else if met {
            (" data-limit=\"met\"", "black", ": limit met".to_owned())
        } else {
            ("", "black", String::new())
        }
    };
    if any {
        let [_, side, end] = &views;
        for (axis, name, from, to) in [
            (
                0,
                "length",
                side.at(frame, [pick(lo, 0), 0.0, pick(frame.lo, 2)]),
                side.at(frame, [pick(hi, 0), 0.0, pick(frame.lo, 2)]),
            ),
            (
                1,
                "width",
                end.at(frame, [0.0, pick(lo, 1), pick(frame.lo, 2)]),
                end.at(frame, [0.0, pick(hi, 1), pick(frame.lo, 2)]),
            ),
            (
                2,
                "height",
                end.at(frame, [0.0, pick(hi, 1), pick(lo, 2)]),
                end.at(frame, [0.0, pick(hi, 1), pick(hi, 2)]),
            ),
        ] {
            let (attr, colour, said) = marks(axis);
            let ([x0, y0], [x1, y1]) = (from, to);
            // clear of the view: beside it for the height, under it else
            let (start, end_at) = if axis == 2 {
                ([x0 + 10.0, y0], [x1 + 10.0, y1])
            } else {
                ([x0, y0 + 10.0], [x1, y1 + 10.0])
            };
            let size = pick(hi, axis) - pick(lo, axis);
            dimension(
                &mut body,
                start,
                end_at,
                &format!(" data-size=\"{name}\"{attr}"),
                colour,
                &format!("{name} {} mm{said}", num(size)),
            );
        }
    }

    // the title block, the parts list and the notes, under the views
    let mut notes: Vec<(String, &str)> = Vec::new();
    let state = if a.state().is_empty() {
        "every state".to_owned()
    } else {
        a.state().to_owned()
    };
    let taking = if a.taking().is_empty() {
        String::new()
    } else {
        format!(", taking {}", a.taking().join(", "))
    };
    let mut y = top + fd + BETWEEN + fh + 25.0;
    text(
        &mut body,
        [MARGIN, y],
        4.5,
        " font-weight=\"bold\"",
        &format!("{product}: {state}{taking}"),
    );
    y += LINE + 1.0;
    text(
        &mut body,
        [MARGIN, y],
        3.0,
        "",
        &format!(
            "scale 1:{} · third-angle projection · mm · boxes from the brief alone, no kernel",
            num(frame.scale)
        ),
    );
    y += LINE * 1.5;
    // the parts list's columns: item, box, its size as it stands
    let column = |at: f64| num(MARGIN + at);
    let _ = writeln!(
        body,
        "<text x=\"{}\" y=\"{}\" font-size=\"3\" font-weight=\"bold\">item<tspan x=\"{}\">box</tspan><tspan x=\"{}\">x × y × z as it stands, mm</tspan></text>",
        num(MARGIN),
        num(y),
        column(12.0),
        column(100.0)
    );
    for (i, (p, l, h)) in boxes.iter().enumerate() {
        y += LINE;
        let [sx, sy, sz] = [0, 1, 2].map(|j| num(pick(*h, j) - pick(*l, j)));
        let _ = writeln!(
            body,
            "<text x=\"{}\" y=\"{}\" font-size=\"3\">{}<tspan x=\"{}\">{}</tspan><tspan x=\"{}\">{} × {} × {}</tspan></text>",
            num(MARGIN),
            num(y),
            i.saturating_add(1),
            column(12.0),
            escaped(p),
            column(100.0),
            sx,
            sy,
            sz
        );
    }
    let mut g: usize = 0;
    for (k, c) in a.closures() {
        match c {
            Closure::Gap(v) => {
                g = g.saturating_add(1);
                let [v0, v1, v2] = v;
                let apart = (v0 * v0 + v1 * v1 + v2 * v2).sqrt();
                notes.push((
                    format!(
                        "gap {g}  {k} does not close: by {} mm {} mm {} mm, {apart:.1} mm apart",
                        num(v0),
                        num(v1),
                        num(v2)
                    ),
                    RED,
                ));
            }
            Closure::NotPlaced(why) => notes.push((format!("not placed  {k}: {why}"), "black")),
            Closure::Misaligned(why) => notes.push((format!("misaligned  {k}: {why}"), RED)),
            Closure::Released => notes.push((format!("released  {k}"), "black")),
            Closure::Places(_) | Closure::Closes => {}
        }
    }
    for (p, why) in a.unplaced() {
        // the part named once: its reason without its name again
        let quoted = format!("`{p}`");
        let why = why
            .strip_prefix(quoted.as_str())
            .map_or(why.as_str(), |rest| {
                rest.trim_start_matches(':').trim_start()
            });
        notes.push((format!("not drawn  {p}: {why}"), "black"));
    }
    for (p, q) in a.overlaps() {
        notes.push((format!("overlap  {p} and {q}"), RED));
    }
    for (t, v) in a.verdicts() {
        let (said, colour) = match v {
            FromBoxes::Met(x) => (format!("met, {} mm", num(x)), "black"),
            FromBoxes::NotMet { figure, by } => (
                format!("not met, {} mm, by {} mm", num(figure), num(by)),
                RED,
            ),
            FromBoxes::NotYetTestable(why) => (format!("not yet testable: {why}"), "black"),
            FromBoxes::SetAside => ("not met: set aside".to_owned(), RED),
            // what is not yet in is each in its own note above
            FromBoxes::MetSoFar { figure, .. } => {
                (format!("met so far, {} mm", num(figure)), "black")
            }
        };
        notes.push((format!("{t}: {said}"), colour));
    }
    // what the brief requires in this state, as the limits (cad-core-066)
    for (t, v) in a.requirements() {
        let (said, colour) = match v {
            Required::Met(x) => (format!("met, {x}"), "black"),
            Required::NotMet(x) => (format!("not met, {x}"), RED),
            Required::NotYetTestable(why) => (format!("not yet testable: {why}"), "black"),
            Required::EachDesigns(why) => (format!("each design's: {why}"), "black"),
        };
        notes.push((format!("{t}: {said}"), colour));
    }
    if !notes.is_empty() {
        y += LINE * 1.5;
        text(
            &mut body,
            [MARGIN, y],
            3.0,
            " font-weight=\"bold\"",
            "notes",
        );
        // wrapped to the sheet, each line after a note's first set in
        let room = sheet_wide - MARGIN - MARGIN;
        for (n, colour) in &notes {
            let attrs = if *colour == "black" {
                String::new()
            } else {
                format!(" fill=\"{colour}\"")
            };
            for (i, said) in wrapped(n, room - INDENT).iter().enumerate() {
                y += LINE;
                let x = if i == 0 { MARGIN } else { MARGIN + INDENT };
                text(&mut body, [x, y], NOTE, &attrs, said);
            }
        }
    }
    let [_, sheet_h] = SHEET;
    let height = sheet_h.max(y + MARGIN);
    let width = sheet_wide;
    let mut svg = String::new();
    let _ = writeln!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\" font-family=\"sans-serif\">",
        w = num(width),
        h = num(height)
    );
    let _ = writeln!(
        svg,
        "<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" fill=\"white\"/>",
        num(width),
        num(height)
    );
    let _ = writeln!(
        svg,
        "<rect x=\"5\" y=\"5\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"0.5\"/>",
        num(width - 10.0),
        num(height - 10.0)
    );
    svg.push_str(&body);
    svg.push_str("</svg>\n");
    svg
}
