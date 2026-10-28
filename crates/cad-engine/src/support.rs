//! The support polygon (brief §5.9.2, T7.3): the convex hull, seen from above
//! (x and y, the table's plane), of the faces an assembly is clamped to
//! another by, and how far a centre of gravity stands inside it.

/// The cross product of `a→b` and `a→c`: positive where `c` is left of `a→b`.
fn cross(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    let [ax, ay] = a;
    let [bx, by] = b;
    let [cx, cy] = c;
    (bx - ax) * (cy - ay) - (by - ay) * (cx - ax)
}

/// The convex hull of the points, counter-clockwise, no point repeated
/// (Andrew's monotone chain); fewer than three distinct points are returned
/// as they are.
pub(crate) fn hull(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut pts = points.to_vec();
    pts.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    pts.dedup();
    if pts.len() < 3 {
        return pts;
    }
    let chain = |it: Vec<[f64; 2]>| {
        let mut h: Vec<[f64; 2]> = Vec::new();
        for p in it {
            while let [.., a, b] = h.as_slice()
                && cross(*a, *b, p) <= 0.0
            {
                h.pop();
            }
            h.push(p);
        }
        h.pop();
        h
    };
    let mut lower = chain(pts.clone());
    pts.reverse();
    lower.extend(chain(pts));
    lower
}

/// How far `p` stands inside the polygon (counter-clockwise): the least
/// distance to an edge's line, positive inside, negative outside; `None` for
/// a polygon of fewer than three corners.
pub(crate) fn margin(polygon: &[[f64; 2]], p: [f64; 2]) -> Option<f64> {
    if polygon.len() < 3 {
        return None;
    }
    polygon
        .iter()
        .zip(polygon.iter().cycle().skip(1))
        .map(|(a, b)| {
            let len = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
            cross(*a, *b, p) / len
        })
        .reduce(f64::min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hull_of_a_rectangle_with_a_point_inside_is_its_four_corners() {
        let h = hull(&[
            [0.0, 0.0],
            [80.0, 0.0],
            [40.0, 45.0],
            [80.0, 90.0],
            [0.0, 90.0],
        ]);
        assert_eq!(h.len(), 4);
        assert!(h.contains(&[80.0, 90.0]) && !h.contains(&[40.0, 45.0]));
    }

    #[test]
    fn a_point_is_inside_by_its_distance_to_the_nearest_edge() {
        let h = hull(&[[0.0, 0.0], [80.0, 0.0], [80.0, 90.0], [0.0, 90.0]]);
        assert_eq!(margin(&h, [10.0, 45.0]), Some(10.0));
        assert_eq!(margin(&h, [-25.0, 45.0]), Some(-25.0));
        assert_eq!(margin(&h[..2], [0.0, 0.0]), None);
    }
}
