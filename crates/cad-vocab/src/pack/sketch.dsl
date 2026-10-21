; The sketch pack (layer 4: the sketch and what it is drawn with): its words, each an atom of kind `word`.
; The slots are as `pack.rs` says; the pack is the word's domain.

(word xy
  :inputs []
  :outputs [(plane plane)]
  :op plane-xy
  :gloss "the XY plane, as a value for sketch to draw on"
  :example "xy :at 0 mm sketch outline")

(word sketch
  :inputs [(plane plane)]
  :also-inputs [(face faces)]
  :outputs [(sketch sketch)]
  :named [(at length)]
  :optional [(from corner)]
  :names true
  :binds sketch
  :op open-sketch
  :gloss "open a sketch on the plane, or on one planar face from its centre or a :from corner, offset by :at along its normal, and name it"
  :example "block front-of sketch boss :from lower-left :at 0 mm")

(word end-sketch
  :inputs [(sketch sketch)]
  :outputs []
  :op close-sketch
  :gloss "close the open sketch and put it on the board"
  :example "end-sketch")

(word rect
  :inputs [(corner point2) (w length) (h length)]
  :outputs []
  :op rect
  :gloss "draw a w by h rectangle in the open sketch, its corner at the point"
  :example "origin 40 mm 20 mm rect")

(word circle
  :inputs [(centre point2) (d diameter)]
  :outputs []
  :op circle
  :gloss "draw a circle of diameter d about the point in the open sketch"
  :example "12 mm 10 mm at Ø10 mm circle")

(word origin
  :inputs []
  :outputs [(point2 point2)]
  :op point-origin
  :gloss "the sketch origin, as a point"
  :example "origin 40 mm 20 mm rect")

(word at
  :inputs [(x length) (y length)]
  :outputs [(point2 point2)]
  :op point-at
  :gloss "the point x, y in the sketch plane"
  :example "12 mm 10 mm at Ø10 mm circle")
