; The assembly pack (layer 8: parts, made and tbd, and their instances): its words, each an atom of kind `word`.
; The slots are as `pack.rs` says; the pack is the word's domain.

(word tbd
  :inputs []
  :outputs [(part part)]
  :optional [(envelope envelope)]
  :names true
  :labels true
  :op tbd
  :gloss "a part not yet designed, named by :as: it offers interfaces by kind and nominal and nothing else, and takes the :envelope declared (Ø d and a length, a cylinder on its z axis; or three lengths, a box), if one is"
  :example "tbd part :as spindle :envelope Ø50 mm 300 mm")

(word part
  :inputs []
  :outputs [(part part)]
  :file true
  :labels true
  :op part
  :gloss "a part made in the file named, relative to this one, and named by :as: built there as its own design, it brings its envelope, its volume and its interfaces with their geometry, and nothing of its history"
  :example "part \"spindle-housing-interfaces.cad\" :as housing")

(word instance
  :inputs [(part part)]
  :outputs [(instance instance)]
  :labels true
  :op instance
  :gloss "put the part on the assembly once, named by :as, where its own frame is until it is placed"
  :example "cap instance :as cap-1")

(word place
  :inputs [(instance instance)]
  :outputs [(instance instance)]
  :named [(at point3)]
  :optional [(rotate rotation)]
  :op place
  :gloss "set where the instance is: its part turned :rotate about x, y or z through its own origin by an angle, then moved :at x y z"
  :example "cap-1 place :at 0 mm 0 mm 80 mm :rotate x 180 deg")
