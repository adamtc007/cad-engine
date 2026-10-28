; The assembly pack (layer 8: parts, made and tbd, their instances, and the mates that place them): its words, each an atom of kind `word`.
; The slots are as `pack.rs` says; the pack is the word's domain.

(word tbd
  :inputs []
  :outputs [(part part)]
  :optional [(envelope envelope)]
  :names true
  :labels true
  :op tbd
  :binds tbd
  :gloss "a part not yet designed, named by :as: it offers interfaces by kind and nominal and nothing else, and takes the :envelope declared (Ø d and a length, a cylinder on its z axis; or three lengths, a box), if one is"
  :example "tbd part :as spindle :envelope Ø50 mm 300 mm")

(word part
  :inputs []
  :outputs [(part part)]
  :file true
  :labels true
  :op part
  :binds part
  :gloss "a part made in the file named, relative to this one, and named by :as: built there as its own design, it brings its envelope, its volume and its interfaces with their geometry, and nothing of its history"
  :example "part \"spindle-housing-interfaces.cad\" :as housing")

(word instance
  :inputs [(part part)]
  :outputs [(instance instance)]
  :labels true
  :op instance
  :binds instance
  :gloss "put the part on the assembly once, named by :as, where its own frame is until it is placed"
  :example "cap instance :as cap-1")

(word place
  :inputs [(instance instance)]
  :outputs [(instance instance)]
  :optional [(at point3) (rotate rotation) (travel travel)]
  ; :at is given unless the instance only states its travel (T7.3 step 4): a mated instance is not hand-placed (C0072) but its freedom still has a range, `huron-output-1 place :travel 0 deg 90 deg`
  ; :travel <from> <to>: the range the one freedom its mates leave it travels, in that freedom's unit (mm along a slide, deg about a turn, its nominal read as the mobility report reads it); the build's interference is read at the nominal and at both ends (ruled 2026-10-27 on cad-core-023 M4; T7.2)
  :op place
  :binds place
  :gloss "set where the instance is: its part turned :rotate about x, y or z through its own origin by an angle, then moved :at x y z"
  :example "cap-1 place :at 0 mm 0 mm 80 mm :rotate x 180 deg")

; variant (ruled 2026-10-28 on cad-core-026 OQ5; T7 standing ruling 2): the design's alternatives; no freedoms of its own, and it makes nothing on the board
(word variant
  :inputs []
  :outputs []
  :names true
  :labels true
  :op variant
  :gloss "a named alternative of the design: the lines after it, to the next blank line, are this variant's own — its instances, where they are placed, their mates and their balloons — and a name may open several such blocks; each variant builds as the design with its own lines and no other's, with its own mobility, interference and bill, the bill named by the variant"
  :example "variant :as direct-mount")

; frame-at (ruled 2026-10-28, cad-core-027-R3 entry; T7 standing ruling 2): a named frame on the assembly; no freedoms of its own, and it makes nothing on the board
(word frame-at
  :inputs [(axis interface) (face interface)]
  :outputs []
  :optional [(offset length)]
  :labels true
  :op frame-at
  :gloss "a named frame on the assembly from an interface that has an axis (a bore, a journal, a taper) and one that has a plane, of the instances where their mates leave them: its origin is where the axis meets the plane, moved :offset along the plane's normal out of the material (a negative one into it), its two directions that normal (the tool vector) and the axis; resolved through the mates and so through a sub-assembly and an articulation, the frame stands wherever they leave its instances"
  :example "qsm-1.spindle-seat qsm-1.cassette-face frame-at :offset -195 mm :as qsm-tcp")

(word interface
  :inputs [(instance instance)]
  :outputs [(interface interface)]
  :names true
  :op interface
  :binds interface
  :gloss "the interface named after it that the instance's part offers, as the part declares it: what a mate joins"
  :example "housing-1 interface bore")

(word mate
  :inputs [(first interface) (second interface)]
  :outputs []
  :labels true
  :op mate
  :binds mate
  :gloss "join two instances at an interface of each, named by :as: a journal in a bore of its nominal (the fit reported), a face on a face, a bolt circle or pattern on its like, an axis on an axis"
  :example "spindle-1 interface journal housing-1 interface bore mate :as spindle-in-bore")

(word pressed
  :inputs [(first interface) (second interface)]
  :outputs []
  :labels true
  :op pressed
  :binds mate
  :gloss "press a journal into a bore of its nominal, named by :as: the two are one piece, a fixed joint, the fit reported"
  :example "bearing-1 interface bore spindle-1 interface journal pressed :as bearing-on")

(word ground
  :inputs [(instance instance)]
  :outputs []
  :op ground
  :binds ground
  :gloss "fix the instance where it is placed: the assembly is placed from its mates outward from it"
  :example "housing-1 ground")

(word bom
  :inputs []
  :outputs []
  :op bom
  :binds bom
  :gloss "the bill of materials: the instances made so far collected by part, an item each in the order of its first instance, with the part's name, its file, how many, made or tbd, and its volume each; a sub-assembly one item, its own bill nested"
  :example "bom")

(word assembly
  :inputs []
  :outputs [(assembly assembly)]
  :op assembly
  :binds assembly
  :gloss "the assembly this file makes, its instances where they are placed, as one shape to draw on a sheet"
  :example "assembly drawing views :from front top right :scale 1:2 :at 90 mm 140 mm :as headstock-views")
