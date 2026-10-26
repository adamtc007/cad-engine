; The interface pack (layer 7: the named mating sites a part exposes): its words, each an atom of kind `word`.
; The slots are as `pack.rs` says; the pack is the word's domain.

(word expose
  :inputs [(site faces)]
  :also-inputs [[(site edges)] [(site part)] [(site interface)] [(site plane)]]
  ; a datum plane (`plane-at`, `mid-plane`) is a site (ruled 2026-10-26 on cad-core-017 OQ1): the interface lies in it, its normal the plane's
  :outputs [(interface interface)]
  :named [(kind interface-kind)]
  :optional [(nominal size) (fit fit) (count count) (pcd diameter) (at angle) (across length) (by length) (thread thread)]
  ; `:pcd` is admitted on `:kind face` as a groove's pitch circle (ruled 2026-10-26 on cad-core-015): the face lies in the groove's mid-plane; two such faces face-on-face, closing a loop, are a belt
  :labels true
  :op expose
  :binds expose
  :gloss "offer the faces or edges (or a tbd part, or in an assembly an instance's interface, outward as its part offers it) as an interface of a kind, its nominal size and ISO 286 fit (or, on a journal or bore, its thread designation: `:thread Tr16x4`, `:thread M16x2`, the geometry a plain cylinder at the major diameter, the helix not modelled), and name it; a bolt-circle's holes are :count on a :pcd (the first :at an angle), a bolt-pattern's :count across :across by :by"
  :example "bore walls-of expose :kind bore :nominal Ø40 mm :fit H7 :as bore")
