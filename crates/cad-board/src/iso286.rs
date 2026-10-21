//! ISO 286 limits for the classes of the fit table (V&S: Validity is tiered,
//! "Do two interfaces fit": kind match, nominal match, fit class). A class is
//! a fundamental deviation (a letter: capital for a hole, small for a shaft)
//! and an IT grade; its limits at a nominal size are read from the standard's
//! tables, by the size range the nominal falls in ("over" the range's lower
//! bound, "up to and including" its upper). Nominals over 500 mm are outside
//! the tables here: no limits, never a guess.

/// The upper bounds of the main size ranges, in mm.
const RANGES: [f64; 13] = [
    3.0, 6.0, 10.0, 18.0, 30.0, 50.0, 80.0, 120.0, 180.0, 250.0, 315.0, 400.0, 500.0,
];

/// The upper bounds of the intermediate ranges the `c` and `C` deviations
/// are tabled by, in mm.
const FINE: [f64; 23] = [
    3.0, 6.0, 10.0, 18.0, 30.0, 40.0, 50.0, 65.0, 80.0, 100.0, 120.0, 140.0, 160.0, 180.0, 200.0,
    225.0, 250.0, 280.0, 315.0, 355.0, 400.0, 450.0, 500.0,
];

/// The standard tolerance grades IT6 to IT11, in µm, by main range.
const IT: [[u16; 6]; 13] = [
    [6, 10, 14, 25, 40, 60],
    [8, 12, 18, 30, 48, 75],
    [9, 15, 22, 36, 58, 90],
    [11, 18, 27, 43, 70, 110],
    [13, 21, 33, 52, 84, 130],
    [16, 25, 39, 62, 100, 160],
    [19, 30, 46, 74, 120, 190],
    [22, 35, 54, 87, 140, 220],
    [25, 40, 63, 100, 160, 250],
    [29, 46, 72, 115, 185, 290],
    [32, 52, 81, 130, 210, 320],
    [36, 57, 89, 140, 230, 360],
    [40, 63, 97, 155, 250, 400],
];

/// A shaft's upper deviation `es` for `c`, by intermediate range, in −µm.
const C: [u16; 23] = [
    60, 70, 80, 95, 110, 120, 130, 140, 150, 170, 180, 200, 210, 230, 240, 260, 280, 300, 330, 360,
    400, 440, 480,
];

/// A shaft's upper deviation `es` for `d`, `e`, `f` and `g`, by main range, in −µm.
const D: [u16; 13] = [20, 30, 40, 50, 65, 80, 100, 120, 145, 170, 190, 210, 230];
const E: [u16; 13] = [14, 20, 25, 32, 40, 50, 60, 72, 85, 100, 110, 125, 135];
const F: [u16; 13] = [6, 10, 13, 16, 20, 25, 30, 36, 43, 50, 56, 62, 68];
const G: [u16; 13] = [2, 4, 5, 6, 7, 9, 10, 12, 14, 15, 17, 18, 20];

/// A shaft's lower deviation `ei` for `k` (grades 4 to 7), `m`, `n` and `p`,
/// by main range, in µm.
const K: [u16; 13] = [0, 1, 1, 1, 2, 2, 2, 3, 3, 4, 4, 4, 5];
const M: [u16; 13] = [2, 4, 6, 7, 8, 9, 11, 13, 15, 17, 20, 21, 23];
const N: [u16; 13] = [4, 8, 10, 12, 15, 17, 20, 23, 27, 31, 34, 37, 40];
const P: [u16; 13] = [6, 12, 15, 18, 22, 26, 32, 37, 43, 50, 56, 62, 68];

/// Which range of `bounds` a nominal falls in: over the one before, up to
/// and including its own.
fn range(bounds: &[f64], d: f64) -> Option<usize> {
    if !(d.is_finite() && d > 0.0) {
        return None;
    }
    bounds.iter().position(|b| d <= *b)
}

/// The IT grade's value at a main range, in µm.
fn it(r: usize, grade: u32) -> Option<f64> {
    let column = usize::try_from(grade.checked_sub(6)?).ok()?;
    IT.get(r)?.get(column).map(|v| f64::from(*v))
}

fn at(table: &[u16; 13], r: usize) -> Option<f64> {
    table.get(r).map(|v| f64::from(*v))
}

/// The limits of a class at a nominal diameter, in µm from the nominal:
/// (lower, upper). `None` for a class not tabled here or a nominal outside
/// the tables.
pub(crate) fn limits(class: &str, d: f64) -> Option<(f64, f64)> {
    let split = class.find(|c: char| c.is_ascii_digit())?;
    let (letter, grade) = class.split_at(split);
    let grade: u32 = grade.parse().ok()?;
    let r = range(&RANGES, d)?;
    let tol = it(r, grade)?;
    // a shaft's fundamental deviation: the upper limit for c to h, the lower
    // for k to p; js is symmetric
    enum Dev {
        Upper(f64),
        Lower(f64),
        Symmetric,
    }
    let shaft = |l: &str| -> Option<Dev> {
        Some(match l {
            "c" => Dev::Upper(-f64::from(*C.get(range(&FINE, d)?)?)),
            "d" => Dev::Upper(-at(&D, r)?),
            "e" => Dev::Upper(-at(&E, r)?),
            "f" => Dev::Upper(-at(&F, r)?),
            "g" => Dev::Upper(-at(&G, r)?),
            "h" => Dev::Upper(0.0),
            "js" => Dev::Symmetric,
            "k" => Dev::Lower(at(&K, r)?),
            "m" => Dev::Lower(at(&M, r)?),
            "n" => Dev::Lower(at(&N, r)?),
            "p" => Dev::Lower(at(&P, r)?),
            _ => return None,
        })
    };
    let lower = letter.to_ascii_lowercase();
    if letter == lower {
        return Some(match shaft(letter)? {
            Dev::Upper(es) => (es - tol, es),
            Dev::Lower(ei) => (ei, ei + tol),
            Dev::Symmetric => (-tol / 2.0, tol / 2.0),
        });
    }
    // a hole's: the lower limit for C to H, the shaft's mirrored; the upper
    // for K to P, the shaft's mirrored and raised by Δ = IT(n) − IT(n − 1),
    // except at 3 mm and under
    Some(match shaft(&lower)? {
        Dev::Upper(es) => (-es, -es + tol),
        Dev::Lower(ei) => {
            let delta = if r == 0 {
                0.0
            } else {
                tol - it(r, grade.checked_sub(1)?)?
            };
            let upper = -ei + delta;
            (upper - tol, upper)
        }
        Dev::Symmetric => (-tol / 2.0, tol / 2.0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The standard's own values at Ø40 (30 to 50 mm), µm.
    #[test]
    fn the_limits_at_forty_are_the_standards() {
        for (class, lo, hi) in [
            ("H7", 0.0, 25.0),
            ("H6", 0.0, 16.0),
            ("H8", 0.0, 39.0),
            ("H11", 0.0, 160.0),
            ("G7", 9.0, 34.0),
            ("F8", 25.0, 64.0),
            ("E9", 50.0, 112.0),
            ("D10", 80.0, 180.0),
            ("C11", 120.0, 280.0),
            ("JS7", -12.5, 12.5),
            ("K7", -18.0, 7.0),
            ("M7", -25.0, 0.0),
            ("N7", -33.0, -8.0),
            ("P7", -42.0, -17.0),
            ("g6", -25.0, -9.0),
            ("h6", -16.0, 0.0),
            ("f7", -50.0, -25.0),
            ("e8", -89.0, -50.0),
            ("d9", -142.0, -80.0),
            ("c11", -280.0, -120.0),
            ("js6", -8.0, 8.0),
            ("k6", 2.0, 18.0),
            ("m6", 9.0, 25.0),
            ("n6", 17.0, 33.0),
            ("p6", 26.0, 42.0),
        ] {
            assert_eq!(limits(class, 40.0), Some((lo, hi)), "{class}");
        }
    }

    /// A range is over its lower bound, up to and including its upper; at
    /// 3 mm and under K to P take no Δ; nothing past 500 mm.
    #[test]
    fn ranges_include_their_upper_bound() {
        assert_eq!(limits("H7", 30.0), Some((0.0, 21.0)));
        assert_eq!(limits("H7", 30.001), Some((0.0, 25.0)));
        assert_eq!(limits("K7", 3.0), Some((-10.0, 0.0)));
        assert_eq!(limits("K7", 4.0), Some((-9.0, 3.0)));
        assert_eq!(limits("c11", 45.0), Some((-290.0, -130.0)));
        assert_eq!(limits("H7", 500.0), Some((0.0, 63.0)));
        assert_eq!(limits("H7", 501.0), None);
        assert_eq!(limits("H7", 0.0), None);
        assert_eq!(limits("H5", 40.0), None);
        assert_eq!(limits("q6", 40.0), None);
    }

    /// Every class of the fit table has limits at every tabled size.
    #[test]
    fn every_class_of_the_table_is_tabled() {
        for class in crate::interface::FIT_CLASSES {
            for d in [1.0, 5.0, 40.0, 120.0, 499.0] {
                let (lo, hi) = limits(class, d).unwrap_or_else(|| panic!("{class} Ø{d}"));
                assert!(lo < hi, "{class} Ø{d}");
            }
        }
    }
}
