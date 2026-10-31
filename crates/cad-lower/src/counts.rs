//! The topology counts the kernel reports for a feature: the facts the board's
//! predictions are checked against (V&S laws 6 and 9).

use crate::kernel::Report;

/// Counts of the shape a feature leaves, as the kernel reports them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    pub vertices: u32,
    pub edges: u32,
    pub faces: u32,
    /// All wires of the shape: the loops of its faces.
    pub wires: u32,
    pub shells: u32,
    pub solids: u32,
}

/// What the report says of a feature, if it says all of it.
pub fn counts(report: &Report, feature: &str) -> Option<Counts> {
    let get = |k: &str| report.get(&format!("feature.{feature}.{k}"))?.parse().ok();
    Some(Counts {
        vertices: get("vertices")?,
        edges: get("edges")?,
        faces: get("faces")?,
        wires: get("wires")?,
        shells: get("shells")?,
        solids: get("solids")?,
    })
}

impl Counts {
    /// The genus the counts imply by Euler–Poincaré, V − E + F − (L − F) = 2(S − G):
    /// `None` if they do not balance to a whole number of through holes.
    pub fn genus(self) -> Option<u32> {
        // u32 counts in an i64 cannot overflow here; checked all the same
        let lhs = i64::from(self.vertices)
            .checked_sub(i64::from(self.edges))?
            .checked_add(i64::from(self.faces).checked_mul(2)?)?
            .checked_sub(i64::from(self.wires))?;
        let twice = i64::from(self.shells).checked_mul(2)?.checked_sub(lhs)?;
        if twice < 0 || twice % 2 != 0 {
            return None;
        }
        u32::try_from(twice / 2).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(pairs: &[(&str, &str)]) -> Report {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn counts_are_read_from_the_report() {
        let r = report(&[
            ("feature.Pad.vertices", "8"),
            ("feature.Pad.edges", "12"),
            ("feature.Pad.faces", "6"),
            ("feature.Pad.wires", "6"),
            ("feature.Pad.shells", "1"),
            ("feature.Pad.solids", "1"),
        ]);
        let c = counts(&r, "Pad");
        assert_eq!(
            c,
            Some(Counts {
                vertices: 8,
                edges: 12,
                faces: 6,
                wires: 6,
                shells: 1,
                solids: 1
            })
        );
        assert_eq!(c.and_then(Counts::genus), Some(0));
        assert_eq!(counts(&r, "Hole"), None);
    }

    /// The recorded plate after the Hole: V=10 E=15 F=7 L=9 S=1 is genus 1.
    #[test]
    fn the_recorded_hole_is_genus_one() {
        let c = Counts {
            vertices: 10,
            edges: 15,
            faces: 7,
            wires: 9,
            shells: 1,
            solids: 1,
        };
        assert_eq!(c.genus(), Some(1));
    }

    #[test]
    fn counts_that_do_not_balance_have_no_genus() {
        let c = Counts {
            vertices: 10,
            edges: 14,
            faces: 7,
            wires: 9,
            shells: 1,
            solids: 1,
        };
        assert_eq!(c.genus(), None);
    }
}
