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
  :labels true
  :op circle
  :gloss "draw a circle of diameter d about the point in the open sketch, and name it if :as says"
  :example "12 mm 10 mm at Ø10 mm circle")

(word line
  :inputs [(from point2) (to point2)]
  :outputs []
  :labels true
  :op line
  :gloss "draw a line between two points in the open sketch, from where the line before it ended; lines close into a profile where the last ends at the first's start"
  :example "40 mm 0 mm at 40 mm 120 mm at line :as journal-2")

(word shoulder
  :inputs [(pen point2) (d diameter)]
  :outputs [(pen point2)]
  :labels true
  :op turn-shoulder
  :gloss "in a turned profile, its axis along x: a line square to the axis from the pen to the diameter given, Ø0 being the axis; the pen left at its end"
  :example "origin Ø40 mm shoulder :as end-face")

(word journal
  :inputs [(pen point2) (length length)]
  :outputs [(pen point2)]
  :labels true
  :op turn-journal
  :gloss "in a turned profile: a line along the axis from the pen, the length given, at the diameter the pen is at; the pen left at its end"
  :example "60 mm journal :as journal-1")

(word taper
  :inputs [(pen point2)]
  :outputs [(pen point2)]
  :named [(to diameter) (over length)]
  :labels true
  :op turn-taper
  :gloss "in a turned profile: a line slanted from the pen to the diameter given over the length given along the axis; the pen left at its end"
  :example "taper :to Ø30 mm :over 20 mm :as nose")

(word relief
  :inputs [(pen point2)]
  :outputs [(pen point2)]
  :named [(depth length) (width length)]
  :labels true
  :op turn-relief
  :gloss "in a turned profile: an undercut from the pen, in as deep as given and along as wide, the word after it rising out of it (a shoulder: the undercut at its root); two lines named by its name and 1 and 2"
  :example "relief :depth 1 mm :width 3 mm :as undercut")

(word arc
  :inputs [(centre point2) (d diameter)]
  :outputs []
  :labels true
  :op arc
  :gloss "draw an arc of the circle of diameter d about the point, its ends where it meets the arcs beside it once a repeat rings it round"
  :example "0 mm -4 mm at Ø48 mm arc :as lobe")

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
