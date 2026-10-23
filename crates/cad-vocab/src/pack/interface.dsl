; The interface pack (layer 7: the named mating sites a part exposes): its words, each an atom of kind `word`.
; The slots are as `pack.rs` says; the pack is the word's domain.

(word expose
  :inputs [(site faces)]
  :also-inputs [[(site edges)] [(site part)] [(site interface)]]
  :outputs [(interface interface)]
  :named [(kind interface-kind)]
  :optional [(nominal size) (fit fit) (count count) (pcd diameter) (at angle) (across length) (by length)]
  :labels true
  :op expose
  :binds expose
  :gloss "offer the faces or edges (or a tbd part, or in an assembly an instance's interface, outward as its part offers it) as an interface of a kind, its nominal size and ISO 286 fit, and name it; a bolt-circle's holes are :count on a :pcd (the first :at an angle), a bolt-pattern's :count across :across by :by"
  :example "bore walls-of expose :kind bore :nominal Ø40 mm :fit H7 :as bore")
