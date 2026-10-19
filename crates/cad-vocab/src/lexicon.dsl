; The base lexicon of T1.2: ten words, each an atom of kind `word` in a dsl-ast AtomBag.
;
; Every word carries a signature (:inputs and :outputs, bottom of the stack first,
; each parameter written `(label type)`), a one-line :gloss and one :example; the
; lexicon refuses a word without them (AGENTS rule 11). :named lists named values,
; :names marks a word that takes the next token as a name, :binds links the word to
; the cad-board word whose contract decides its legality, :labels marks a word that
; takes an optional `:as <name>`, :op says what it does.

(word xy
  :inputs []
  :outputs [(plane plane)]
  :op plane-xy
  :gloss "the XY plane, as a value for sketch to draw on"
  :example "xy :at 0 mm sketch outline")

(word sketch
  :inputs [(plane plane)]
  :outputs [(sketch sketch)]
  :named [(at length)]
  :names true
  :binds sketch
  :op open-sketch
  :gloss "open a sketch on the plane, offset by :at, and name it"
  :example "xy :at 0 mm sketch outline")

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

(word pad
  :inputs [(sketch sketch) (length length)]
  :outputs [(solid solid)]
  :labels true
  :binds pad
  :op pad
  :gloss "raise a solid from a fully constrained sketch"
  :example "outline 10 mm pad")

(word pocket
  :inputs [(sketch sketch) (terminator terminator)]
  :outputs [(solid solid)]
  :labels true
  :binds pocket
  :op pocket
  :gloss "cut a sketch into the solid as far as the terminator says"
  :example "bore through pocket :as hole")

(word through
  :inputs []
  :outputs [(terminator terminator)]
  :op terminator-through
  :gloss "cut all the way through the solid"
  :example "bore through pocket")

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
