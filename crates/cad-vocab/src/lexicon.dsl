; The base lexicon of T1.2: ten words, each an atom of kind `word` in a dsl-ast AtomBag.
;
; Every word carries a signature (:inputs and :outputs, bottom of the stack first,
; each parameter written `(label type)`), a one-line :gloss and one :example; the
; lexicon refuses a word without them (AGENTS rule 11). :named lists named values,
; :optional the named values a word does without when they are not given, :names marks a word that takes the next token as a name, :binds links the word to
; the cad-board word whose contract decides its legality, :labels marks a word that
; takes an optional `:as <name>`, :domain groups words for `vocabulary`, :op says
; what it does.

(word xy
  :domain sketch
  :inputs []
  :outputs [(plane plane)]
  :op plane-xy
  :gloss "the XY plane, as a value for sketch to draw on"
  :example "xy :at 0 mm sketch outline")

(word sketch
  :domain sketch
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
  :domain sketch
  :inputs [(sketch sketch)]
  :outputs []
  :op close-sketch
  :gloss "close the open sketch and put it on the board"
  :example "end-sketch")

(word rect
  :domain sketch
  :inputs [(corner point2) (w length) (h length)]
  :outputs []
  :op rect
  :gloss "draw a w by h rectangle in the open sketch, its corner at the point"
  :example "origin 40 mm 20 mm rect")

(word circle
  :domain sketch
  :inputs [(centre point2) (d diameter)]
  :outputs []
  :op circle
  :gloss "draw a circle of diameter d about the point in the open sketch"
  :example "12 mm 10 mm at Ø10 mm circle")

(word pad
  :domain feature
  :inputs [(sketch sketch) (length length)]
  :outputs [(solid solid)]
  :labels true
  :binds pad
  :op pad
  :gloss "raise a solid from a fully constrained sketch"
  :example "outline 10 mm pad")

(word pocket
  :domain feature
  :inputs [(sketch sketch) (terminator terminator)]
  :outputs [(solid solid)]
  :labels true
  :binds pocket
  :op pocket
  :gloss "cut a sketch into the solid as far as the terminator says"
  :example "bore through pocket :as hole")

(word through
  :domain feature
  :inputs []
  :outputs [(terminator terminator)]
  :op terminator-through
  :gloss "cut all the way through the solid"
  :example "bore through pocket")

(word to-depth
  :domain feature
  :inputs [(depth length)]
  :outputs [(terminator terminator)]
  :op terminator-depth
  :gloss "cut to a depth from the sketch plane, and stop: a blind pocket"
  :example "bore 25 mm to-depth pocket :as blind")

(word up-to
  :domain feature
  :inputs [(face faces)]
  :outputs [(terminator terminator)]
  :op terminator-up-to
  :gloss "cut until the face named, and stop there"
  :example "bore block bottom-of up-to pocket")

; Patterns repeat the feature they are given. More than two kinds of input
; (rule 11), so the count, the spacing and the direction are named values.

(word linear
  :domain feature
  :inputs [(feature solid)]
  :outputs [(solid solid)]
  :named [(count count) (spacing length) (along axis)]
  :labels true
  :binds pattern
  :op pattern-linear
  :gloss "repeat a feature in a row, count off at the spacing, along x or y"
  :example "hole1 linear :count 2 off :spacing 80 mm :along x :as row")

(word polar
  :domain feature
  :inputs [(feature solid)]
  :outputs [(solid solid)]
  :named [(count count) (about axis)]
  :labels true
  :binds pattern
  :op pattern-polar
  :gloss "repeat a feature in a circle, count off, about z (the sketch's normal through its origin) or a datum axis"
  :example "hole1 polar :count 6 off :about spindle :as bolts")

; Datums (layer 3): an axis or a plane, made from a point or a face, named by
; :as and used by name; one made from a face resolves when the face does.

(word axis-through
  :domain datum
  :inputs [(point point2)]
  :outputs [(axis axis)]
  :labels true
  :op datum-axis
  :gloss "a datum axis through the point, along the normal of its plane"
  :example "60 mm 40 mm at axis-through :as spindle")

(word plane-at
  :domain datum
  :inputs [(face faces) (offset length)]
  :outputs [(plane plane)]
  :labels true
  :op datum-plane
  :gloss "a datum plane offset from one planar face along its normal"
  :example "block top-of 10 mm plane-at :as above")

(word mid-plane
  :domain datum
  :inputs [(face faces) (other faces)]
  :outputs [(plane plane)]
  :labels true
  :op datum-mid-plane
  :gloss "a datum plane midway between two parallel planar faces"
  :example "block front-of block back-of mid-plane :as centre-plane")

(word origin
  :domain sketch
  :inputs []
  :outputs [(point2 point2)]
  :op point-origin
  :gloss "the sketch origin, as a point"
  :example "origin 40 mm 20 mm rect")

(word at
  :domain sketch
  :inputs [(x length) (y length)]
  :outputs [(point2 point2)]
  :op point-at
  :gloss "the point x, y in the sketch plane"
  :example "12 mm 10 mm at Ø10 mm circle")

; The reference words: what a feature leaves, named by what it is for. Each
; takes a solid or a set the one before gave; none names a kernel index.

(word top-of
  :domain reference
  :inputs [(feature solid)]
  :also-inputs [[(group views)]]
  :outputs [(faces faces)]
  :also-outputs [[(view view)]]
  :op select-top
  :gloss "the face a pad ends on; of a projection group, its top view"
  :example "block top-of")

(word bottom-of
  :domain reference
  :inputs [(feature solid)]
  :outputs [(faces faces)]
  :op select-bottom
  :gloss "the face a pad starts from"
  :example "block bottom-of")

(word sides-of
  :domain reference
  :inputs [(feature solid)]
  :outputs [(faces faces)]
  :op select-sides
  :gloss "the faces a pad sweeps out round its profile"
  :example "block sides-of")

(word front-of
  :domain reference
  :inputs [(feature solid)]
  :also-inputs [[(group views)]]
  :outputs [(faces faces)]
  :also-outputs [[(view view)]]
  :op select-front
  :gloss "the one side of a pad that faces the front, -y; of a projection group, its front view"
  :example "block front-of")

(word back-of
  :domain reference
  :inputs [(feature solid)]
  :outputs [(faces faces)]
  :op select-back
  :gloss "the one side of a pad that faces the back, +y"
  :example "block back-of")

(word left-of
  :domain reference
  :inputs [(feature solid)]
  :outputs [(faces faces)]
  :op select-left
  :gloss "the one side of a pad that faces left, -x"
  :example "block left-of")

(word right-of
  :domain reference
  :inputs [(feature solid)]
  :also-inputs [[(group views)]]
  :outputs [(faces faces)]
  :also-outputs [[(view view)]]
  :op select-right
  :gloss "the one side of a pad that faces right, +x; of a projection group, its right view"
  :example "block right-of")

(word walls-of
  :domain reference
  :inputs [(feature solid)]
  :outputs [(faces faces)]
  :op select-walls
  :gloss "the faces a pocket cuts round its profile: the wall of a bore"
  :example "bore walls-of")

(word edges-of
  :domain reference
  :inputs [(faces faces)]
  :outputs [(edges edges)]
  :op select-edges
  :gloss "the edges that bound those faces"
  :example "block sides-of edges-of")

(word vertical
  :domain reference
  :inputs [(edges edges)]
  :outputs [(edges edges)]
  :op select-vertical
  :gloss "keep the edges that run up the build axis"
  :example "block sides-of edges-of vertical")

(word horizontal
  :domain reference
  :inputs [(edges edges)]
  :outputs [(edges edges)]
  :op select-horizontal
  :gloss "keep the edges that run across the build axis"
  :example "block top-of edges-of horizontal")

(word around
  :domain reference
  :inputs [(feature solid)]
  :outputs [(edges edges)]
  :op select-around
  :gloss "the rim a pocket leaves on the face it enters"
  :example "bore around")

; Dress-up words: they act on the edges a reference names, on the solid those
; edges belong to. The edges say which solid, as pad's and pocket's base is the tip.

(word fillet
  :domain feature
  :inputs [(edges edges) (radius length)]
  :outputs [(solid solid)]
  :labels true
  :binds fillet
  :op fillet
  :gloss "round the edges to a radius"
  :example "block sides-of edges-of vertical 5 mm fillet :as corners")

(word chamfer
  :domain feature
  :inputs [(edges edges) (length length)]
  :outputs [(solid solid)]
  :labels true
  :binds chamfer
  :op chamfer
  :gloss "bevel the edges by a length"
  :example "bore around 1 mm chamfer :as lead-in")

(word centre-of
  :domain reference
  :inputs [(face faces)]
  :outputs [(centre point2)]
  :op centre-of
  :gloss "the centre of mass of one planar face (a hole in it moves it), as a point in the sketch being drawn"
  :example "block top-of centre-of Ø40 mm circle")

; Interfaces (layer 7): the mating sites a part offers, each resolving to its
; topology through a reference; mates (T3) reference interfaces, never faces.

(word expose
  :domain interface
  :inputs [(site faces)]
  :also-inputs [[(site edges)] [(site part)]]
  :outputs [(interface interface)]
  :named [(kind interface-kind)]
  :optional [(nominal size) (fit fit) (count count) (pcd diameter) (at angle) (across length) (by length)]
  :labels true
  :op expose
  :gloss "offer the faces or edges (or a tbd part) as an interface of a kind, its nominal size and ISO 286 fit, and name it; a bolt-circle's holes are :count on a :pcd (the first :at an angle), a bolt-pattern's :count across :across by :by"
  :example "bore walls-of expose :kind bore :nominal Ø40 mm :fit H7 :as bore")

; Placeholders (Law 12): a part not yet designed stands in by the interfaces
; it will offer, so layout and mating proceed against it; wherever it is asked
; it is pending, an open question.

(word tbd
  :domain part
  :inputs []
  :outputs [(part part)]
  :optional [(envelope envelope)]
  :names true
  :labels true
  :op tbd
  :gloss "a part not yet designed, named by :as: it offers interfaces by kind and nominal and nothing else, and takes the :envelope declared (Ø d and a length, a cylinder on its z axis; or three lengths, a box), if one is"
  :example "tbd part :as spindle :envelope Ø50 mm 300 mm")

; Parts as units (layer 8, ruling 7 on cad-asm-000): a part made in a file of
; its own is checked and built there, as its own design; only its recorded
; facts come onto this board, never its history.

(word part
  :domain part
  :inputs []
  :outputs [(part part)]
  :file true
  :labels true
  :op part
  :gloss "a part made in the file named, relative to this one, and named by :as: built there as its own design, it brings its envelope, its volume and its interfaces with their geometry, and nothing of its history"
  :example "part \"spindle-housing-interfaces.cad\" :as housing")

; Instances (layer 8): each a use of a part on the assembly, placed explicitly
; until mates place them (T3.2).

(word instance
  :domain assembly
  :inputs [(part part)]
  :outputs [(instance instance)]
  :labels true
  :op instance
  :gloss "put the part on the assembly once, named by :as, where its own frame is until it is placed"
  :example "cap instance :as cap-1")

(word place
  :domain assembly
  :inputs [(instance instance)]
  :outputs [(instance instance)]
  :named [(at point3)]
  :optional [(rotate rotation)]
  :op place
  :gloss "set where the instance is: its part turned :rotate about x, y or z through its own origin by an angle, then moved :at x y z"
  :example "cap-1 place :at 0 mm 0 mm 80 mm :rotate x 180 deg")

; Drawings (layer 9): a sheet, the views that project a solid onto it, and the
; dimensions drawn in a view on what a reference names. A dimension is resolved
; twice: to the solid's elements, then to the view's own edges, never by index.

(word sheet
  :domain drawing
  :inputs []
  :outputs [(sheet sheet)]
  :named [(size sheet-size)]
  :optional [(title text) (number text) (drawn-by text)]
  :labels true
  :op drawing-sheet
  :gloss "a drawing sheet of a size, landscape, on the kernel's own template, named by :as; its title block says the :title, the drawing :number and who it is :drawn-by, and the scale of its views; a field not given is left blank"
  :example "sheet :size A4 :title \"Spindle housing\" :number \"SH-001\" :drawn-by \"AT\" :as drawing")

(word view
  :domain drawing
  :inputs [(solid solid) (sheet sheet)]
  :outputs [(view view)]
  :named [(from projection) (scale scale) (at position)]
  :labels true
  :op drawing-view
  :gloss "draw the finished part on the sheet as seen :from the front, top or right, at a :scale, centred :at x y on the sheet, and name it"
  :example "cube drawing view :from front :scale 1:1 :at 100 mm 150 mm :as front-view")

(word views
  :domain drawing
  :inputs [(solid solid) (sheet sheet)]
  :outputs [(views views)]
  :named [(from projections) (scale scale) (at position)]
  :labels true
  :op drawing-views
  :gloss "draw the finished part on the sheet as a third-angle projection group, seen :from the sides named (front, top, right), the first the anchor the others are set out about, at one :scale, the anchor centred :at x y, and name it; front-of, top-of and right-of the group are its views"
  :example "housing drawing views :from front top right :scale 1:2 :at 90 mm 130 mm :as housing-views")

(word section-view
  :domain drawing
  :inputs [(view view)]
  :outputs [(section view)]
  :named [(through plane) (from section-side) (scale scale) (at position)]
  :labels true
  :op drawing-section
  :gloss "cut the view :through a datum plane and draw the cut seen :from the left, right, above or below of the view, square on, at a :scale, centred :at x y, and name it"
  :example "plan section-view :through centre-plane :from below :scale 1:2 :at 200 mm 150 mm :as section-a")

(word dimension
  :domain drawing
  :inputs [(site faces) (view view)]
  :also-inputs [(site edges) (view view)]
  :outputs []
  :named [(kind dimension-kind)]
  :optional [(on dimension-side) (offset position)]
  :labels true
  :op drawing-dimension
  :gloss "dimension the faces or edges as the view shows them: a distance across (x), up (y) or true, a diameter or a radius, drawn :on a side (below, above, left, right) if named, its label :offset dx dy from the view's centre if named, and name it"
  :example "cube front-of front-view dimension :kind distance-x :as width")

(word export
  :domain drawing
  :inputs [(sheet sheet)]
  :also-inputs [(solid solid)]
  :outputs []
  :named [(as export-format) (to path)]
  :op drawing-export
  :gloss "write the sheet out :as dxf (headless) or svg or pdf (drawn by the GUI's renderer), or the solid :as step, stl or fcstd (headless), :to a file inside the build's output directory"
  :example "drawing export :as dxf :to cube-drawing.dxf")
