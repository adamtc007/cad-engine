//! What a kernel says of itself: the conventions of its boundary
//! representation, which the board predicts on (ruled (i) on cad-core-075,
//! question 1: the profile is the kernel's, and the board reads it).

/// The conventions of a kernel's boundary representation that an Euler delta
/// assumes (ruled 2026-10-22 in conversation, recorded on receipt
/// cad-core-001): the catalogue's counts are OCCT's, and a kernel that
/// represents a periodic face otherwise counts the same feature differently.
/// The board predicts with the profile the kernel it builds on reports; no
/// word depends on it (Law 13). A board told nothing predicts on OCCT's, the
/// catalogue's: a check that reaches no kernel compares with none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KernelProfile {
    /// OCCT, FreeCAD's kernel: a periodic face (a cylinder's wall) is cut by
    /// a seam edge, so its boundary is one loop, and each circle has a vertex
    /// where the seam meets it.
    #[default]
    Occt,
    /// A periodic face with no seam (Parasolid, ShapeManager): each circle is
    /// a closed edge with one vertex, and a cylinder's wall is bounded by a
    /// loop at each end. Verified on Fusion 2706.1.17 (cad-core-036-R5): the 60 generated designs, and the recorded corpora, nothing contradicted.
    Unseamed,
}

impl KernelProfile {
    /// Every profile the catalogue knows.
    pub const ALL: [KernelProfile; 2] = [KernelProfile::Occt, KernelProfile::Unseamed];

    pub fn name(self) -> &'static str {
        match self {
            KernelProfile::Occt => "OCCT (seam edge on a periodic face)",
            KernelProfile::Unseamed => "no seam on a periodic face (Parasolid, ShapeManager)",
        }
    }

    /// Whether its deltas were verified against a kernel.
    pub fn verified(self) -> bool {
        match self {
            KernelProfile::Occt => true,
            KernelProfile::Unseamed => true,
        }
    }
}
