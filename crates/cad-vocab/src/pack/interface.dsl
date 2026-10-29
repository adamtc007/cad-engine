; The interface pack (layer 7: the named mating sites a part exposes): its words, each an atom of kind `word`.
; The slots are as `pack.rs` says; the pack is the word's domain.

(word expose
  :inputs [(site faces)]
  :also-inputs [[(site edges)] [(site part)] [(site interface)] [(site plane)]]
  ; a datum plane (`plane-at`, `mid-plane`) is a site (ruled 2026-10-26 on cad-core-017 OQ1): the interface lies in it, its normal the plane's
  ; a tbd part (ruled 2026-10-27 on cad-core-023 S1) takes every optional slot a made site does — :count :pcd :at :across :by :thread — so a skeleton's layout and belt mates are checked before any part exists; the checker's C0010 restriction to :kind :nominal :fit is lifted at T7.0
  :outputs [(interface interface)]
  :named [(kind interface-kind)]
  :optional [(nominal size) (fit fit) (count count) (pcd diameter) (at angle) (across length) (by length) (thread thread) (angle angle) (teeth count)]
  ; :kind taper (ruled 2026-10-27 on cad-core-023 S4, T7.1 entry): a cone as an interface — :nominal the gauge diameter, :angle the included angle (D1-3: Ø53.975 mm at 14.25 deg included — 1:4 on the diameter, 7°7′30″ a side; the receiver's taper, ruled A7 2026-10-28); taper in taper is a revolute (5) by itself, the cone fixing the axial seat, and with its flange face the D1 location (fixed, 6)
  ; a bolt-pattern with no :by is one row of :count holes, each :across from the next (ruled 2026-10-28 on cad-core-025-R2 OQ1(a), confirmed -R3 OQ2)
  ; :thread on a bolt-circle or bolt-pattern (ruled 2026-10-27 on cad-core-023 P5): the holes are tapped to the designation, as a journal or bore carries its thread
  ; `:pcd` is admitted on `:kind face` as a groove's pitch circle (ruled 2026-10-26 on cad-core-015): the face lies in the groove's mid-plane; two such faces face-on-face, closing a loop, are a belt
  ; :kind gear (the gear row, T7.4): an outside cylinder by its :pcd and its :teeth; two gears whose axes are parallel at half the sum of their pitch circles mesh — a coupling like the belt's, the turns coupled by the teeth with the sense reversed, never placing; the tooth form is not modelled (the helix ruling: the designation carries it)
  :labels true
  :op expose
  :binds expose
  :gloss "offer the faces or edges (or a tbd part, or in an assembly an instance's interface, outward as its part offers it) as an interface of a kind, its nominal size and ISO 286 fit (or, on a journal or bore, its thread designation: `:thread Tr16x4`, `:thread M16x2`, the geometry a plain cylinder at the major diameter, the helix not modelled), and name it; a bolt-circle's holes are :count on a :pcd (the first :at an angle), a bolt-pattern's :count across :across by :by, either tapped by :thread; a taper is a cone by its gauge :nominal and included :angle; a gear is a cylinder by its :pcd and :teeth, meshing another at half the sum of their pitch circles"
  :example "bore walls-of expose :kind bore :nominal Ø40 mm :fit H7 :as bore")
