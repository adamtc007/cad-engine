//! The datum pack (layer 3): `axis-through`, `plane-at` and `mid-plane`
//! (`datum.dsl`), and what each does: a datum attached to what it is made
//! from, resolved where that is.

use cad_board::api::core::Ops;
use cad_board::api::{
    kinds::DatumKind,
    select::{Datum, DatumId, LostReason, Query, RefId, Resolution},
    shape::{Frame, FrameOrigin},
};

use crate::lexicon::{Entry, Op};
use crate::problem::ProblemKind;
use crate::program::DatumItem;
use crate::types::{Loc, Ty};

use crate::check::*;

impl Machine<'_> {
    /// The datum axis a name is bound to, if it is bound to one.
    /// The datum plane a name gives, as `:through` takes it.
    pub(crate) fn datum_plane(&self, name: &str) -> Option<DatumId> {
        let slot = self.names.get(&self.path(name))?;
        if slot.ty == Ty::Plane {
            slot.value.datum()
        } else {
            None
        }
    }

    pub(crate) fn datum_axis(&self, name: &str) -> Option<DatumId> {
        let slot = self.names.get(&self.path(name))?;
        if slot.ty == Ty::Axis {
            slot.value.datum()
        } else {
            None
        }
    }

    /// Where a datum made from a face lies: the face's frame (from its centre)
    /// lifted by `offset`, once the kernel has shaped the face; Lost with it if
    /// the face is Ambiguous or Lost (a word using it is refused with the face's Why).
    pub(crate) fn face_datum(&self, face: RefId, offset: f64) -> Option<Resolution<Frame>> {
        match self.board.resolution(face)? {
            Resolution::Resolved(_) => match self.frame_of(face, FrameOrigin::Centre) {
                Ok(Some(f)) => Some(Resolution::Resolved(f.lifted(offset))),
                Ok(None) => None,
                Err(_) => Some(Resolution::Lost(LostReason::KindChanged)),
            },
            Resolution::Ambiguous(_) | Resolution::Lost(_) => {
                Some(Resolution::Lost(LostReason::InputNotResolved))
            }
            // the face waits on a value: so does the datum made from it
            Resolution::Pending(q) => Some(Resolution::Pending(q.clone())),
        }
    }

    /// Where the plane midway between two faces lies, once the kernel has
    /// shaped them: the first face's frame lifted half way to the second
    /// along its normal. The faces must be parallel; waiting on either, it
    /// waits; Lost with either.
    pub(crate) fn mid_datum(
        &self,
        a: RefId,
        b: RefId,
    ) -> Result<Option<Resolution<Frame>>, String> {
        match (self.face_datum(a, 0.0), self.face_datum(b, 0.0)) {
            (Some(Resolution::Resolved(fa)), Some(Resolution::Resolved(fb))) => {
                let (n, m) = (fa.n(), fb.n());
                let c = n[0] * m[0] + n[1] * m[1] + n[2] * m[2];
                if (c.abs() - 1.0).abs() > 1e-9 {
                    return Err("the two faces are not parallel".to_owned());
                }
                let (o, p) = (fa.origin(), fb.origin());
                let gap = (p[0] - o[0]) * n[0] + (p[1] - o[1]) * n[1] + (p[2] - o[2]) * n[2];
                Ok(Some(Resolution::Resolved(fa.lifted(gap / 2.0))))
            }
            (Some(Resolution::Pending(q)), _) | (_, Some(Resolution::Pending(q))) => {
                Ok(Some(Resolution::Pending(q)))
            }
            (Some(Resolution::Ambiguous(_) | Resolution::Lost(_)), _)
            | (_, Some(Resolution::Ambiguous(_) | Resolution::Lost(_))) => {
                Ok(Some(Resolution::Lost(LostReason::InputNotResolved)))
            }
            (None | Some(Resolution::Resolved(_)), None | Some(Resolution::Resolved(_))) => {
                Ok(None)
            }
        }
    }

    /// `axis-through` and `plane-at`: a datum on the board, named by `:as` or by
    /// its word, made from a point or a face. An axis through a point drawn
    /// with `at` outside a sketch lies on the XY plane, square to it; inside a
    /// sketch, square to the sketch's plane; through a face's centre, along the
    /// face's normal.
    pub(crate) fn datum(
        &mut self,
        e: &Entry,
        kind: DatumKind,
        args: &[Slot],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        self.labelled = true;
        if let Some(open) = &self.open {
            let sketch = open.name.clone();
            self.problem(
                ProblemKind::DatumInSketch {
                    word: e.name.clone(),
                    sketch,
                },
                loc,
            );
            return None;
        }
        let ty = match kind {
            DatumKind::Plane => Ty::Plane,
            DatumKind::Axis | DatumKind::Origin | DatumKind::CoordinateSystem => Ty::Axis,
        };
        let name = self.path(label.as_deref().unwrap_or(&e.name));
        if let Some(clash) = self.clash(&name) {
            let problem = if label.is_none() {
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                }
            } else {
                clash
            };
            self.problem(problem, loc);
            return None;
        }
        if self.mode == Mode::Infer {
            self.names.insert(
                name,
                Slot {
                    ty,
                    value: Value::Unknown,
                },
            );
            return Some(vec![Value::Unknown]);
        }
        if args.iter().any(|a| a.value.is_poison()) {
            return Some(vec![Value::Poison]);
        }
        // a number given as `?`: the datum is placed once it is given (Law 12)
        let hole = args.iter().enumerate().find_map(|(i, a)| {
            a.value.hole().map(|at| {
                let what = match (kind, i) {
                    (DatumKind::Plane, _) => "offset",
                    (DatumKind::Axis | DatumKind::Origin | DatumKind::CoordinateSystem, _) => {
                        "point"
                    }
                };
                (
                    Query {
                        node: name.clone(),
                        missing: format!("the {what} of {} `{name}`", e.name),
                        kind: a.ty.name(),
                    },
                    at,
                )
            })
        });
        let first = args.first()?;
        let (from, geometry) = if let Some((query, at)) = hole {
            self.extra_queries.push((query.clone(), at));
            (
                first.value.faces().filter(|_| kind == DatumKind::Plane),
                Some(Resolution::Pending(query)),
            )
        } else if e.op == Op::MidPlane {
            let (Some(a), Some(b)) = (first.value.faces(), args.get(1)?.value.faces()) else {
                return Some(vec![Value::Unknown]);
            };
            if !self.check_face(e, a, loc, false) || !self.check_face(e, b, loc, false) {
                return None;
            }
            match self.mid_datum(a, b) {
                Ok(geometry) => (Some(a), geometry),
                Err(detail) => {
                    self.problem(
                        ProblemKind::NotAFacePair {
                            word: e.name.clone(),
                            detail,
                        },
                        loc,
                    );
                    return None;
                }
            }
        } else if kind == DatumKind::Plane {
            let (Some(face), Some(offset)) = (first.value.faces(), args.get(1)?.value.num()) else {
                return Some(vec![Value::Unknown]);
            };
            if !self.check_face(e, face, loc, false) {
                return None;
            }
            (Some(face), self.face_datum(face, offset))
        } else if let Some(face) = first.value.centre() {
            (Some(face), self.face_datum(face, 0.0))
        } else if let Some((x, y)) = first.value.point() {
            // no sketch is open: a point given by numbers is on the XY plane
            let plane = Frame::xy(0.0);
            (
                None,
                Some(Resolution::Resolved(plane.at(plane.point(x, y)))),
            )
        } else {
            return Some(vec![Value::Unknown]);
        };
        let at = end(&self.board);
        let id = match self.board.add(Datum::new(name.clone(), kind, at, from)) {
            Ok(id) => id,
            Err(err) => {
                self.board_problem(err, loc);
                return None;
            }
        };
        if let Some(g) = geometry
            && let Err(err) = self.board.set_resolution(id, g)
        {
            self.board_problem(err, loc);
            return None;
        }
        if matches!(self.board.resolution(id), Some(Resolution::Pending(_))) {
            self.program.complete = false;
        } else {
            self.program.datums.push(DatumItem {
                label: name.clone(),
                kind,
                before: self.program.items.len(),
            });
        }
        self.names.insert(
            name,
            Slot {
                ty,
                value: Value::Datum(id),
            },
        );
        Some(vec![Value::Datum(id)])
    }
}
