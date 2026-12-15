//! The elements of a sketch, the atoms of the outline (T4.2, identity at the
//! sketch element; V&S Selection, naming rules as ruled 2026-10-23 on receipt
//! cad-core-001): each line, arc and circle a sketch is drawn with, in the
//! order made, with its name in the sketch's scope. An element is named by
//! its place by default (`outline.3`), by `:as` where the author names it
//! (`profile.journal-2`), and by its set and index where a repeat in the
//! sketch made it (`bore.lobe.3`); all three are provenance names, and the
//! faces a feature sweeps from an element inherit its name.

/// What an element is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElementKind {
    Line,
    Arc,
    Circle,
}

impl ElementKind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            ElementKind::Line => "line",
            ElementKind::Arc => "arc",
            ElementKind::Circle => "circle",
        }
    }
}

/// Where an element lies in its sketch's frame, as drawn: a line from `a`
/// to `b`; an arc of the circle about `c` of radius `r` from `a` to `b`, the
/// way `ccw` says; a circle about `c` of radius `r`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ElementGeom {
    Line {
        a: [f64; 2],
        b: [f64; 2],
    },
    Arc {
        c: [f64; 2],
        r: f64,
        a: [f64; 2],
        b: [f64; 2],
        ccw: bool,
    },
    Circle {
        c: [f64; 2],
        r: f64,
    },
}

impl ElementGeom {
    #[cfg(test)]
    pub(crate) fn kind(self) -> ElementKind {
        match self {
            ElementGeom::Line { .. } => ElementKind::Line,
            ElementGeom::Arc { .. } => ElementKind::Arc,
            ElementGeom::Circle { .. } => ElementKind::Circle,
        }
    }
}

/// An element of a sketch: its place among the sketch's elements, counted
/// from one in the order its profiles were made; its name where `:as` gave
/// one, or its set and its index in the set where a repeat made it; the
/// profile it bounds, counted from one; and where it lies, where the numbers
/// say (a circle sized `?` or placed by a face's centre waits on them).
#[derive(Clone, Debug, PartialEq)]
pub struct SketchElement {
    kind: ElementKind,
    place: u32,
    name: Option<String>,
    set: Option<(String, u32)>,
    profile: u32,
    geom: Option<ElementGeom>,
}

impl SketchElement {
    /// The element at `place` bounding `profile`, of `kind`, lying where
    /// `geom` says.
    pub fn new(
        kind: ElementKind,
        place: u32,
        profile: u32,
        geom: Option<ElementGeom>,
    ) -> SketchElement {
        SketchElement {
            kind,
            place,
            name: None,
            set: None,
            profile,
            geom,
        }
    }

    /// Named by the author.
    pub fn named(mut self, name: impl Into<String>) -> SketchElement {
        self.name = Some(name.into());
        self
    }

    /// The `index`th of the set `set` a repeat made.
    pub fn in_set(mut self, set: impl Into<String>, index: u32) -> SketchElement {
        self.set = Some((set.into(), index));
        self
    }

    pub fn kind(&self) -> ElementKind {
        self.kind
    }

    /// Its place among its sketch's elements, from one.
    pub fn place(&self) -> u32 {
        self.place
    }

    /// The name the author gave it.
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The set a repeat made it in, and its index there, from one.
    pub fn set(&self) -> Option<(&str, u32)> {
        self.set.as_ref().map(|(s, i)| (s.as_str(), *i))
    }

    /// The profile it bounds, from one.
    pub(crate) fn profile(&self) -> u32 {
        self.profile
    }

    pub fn geom(&self) -> Option<ElementGeom> {
        self.geom
    }

    /// Its name in its sketch's scope: the author's, `set.index`, or its
    /// place.
    pub fn label(&self) -> String {
        match (&self.name, &self.set) {
            (Some(n), _) => n.clone(),
            (None, Some((s, i))) => format!("{s}.{i}"),
            (None, None) => self.place.to_string(),
        }
    }

    /// Whether `name` (an author's name, a set, or `set.index`) names it, or
    /// the set it is in.
    #[cfg(test)]
    pub(crate) fn answers_to(&self, name: &str) -> bool {
        self.name.as_deref() == Some(name)
            || self
                .set
                .as_ref()
                .is_some_and(|(s, i)| s == name || format!("{s}.{i}") == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_element_is_named_by_its_name_its_set_or_its_place() {
        let line = ElementGeom::Line {
            a: [0.0, 20.0],
            b: [30.0, 20.0],
        };
        let e = SketchElement::new(ElementKind::Line, 3, 1, Some(line));
        assert_eq!(e.label(), "3");
        assert_eq!(e.clone().named("journal-1").label(), "journal-1");
        let lobe = SketchElement::new(ElementKind::Arc, 2, 2, None).in_set("lobe", 3);
        assert_eq!(lobe.label(), "lobe.3");
        assert!(lobe.answers_to("lobe") && lobe.answers_to("lobe.3"));
        assert!(!lobe.answers_to("lobe.2"));
        assert_eq!(line.kind().name(), "line");
    }
}
