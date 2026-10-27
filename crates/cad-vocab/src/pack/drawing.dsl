; The drawing pack (layer 9: sheets, views, sections, dimensions and exports): its words, each an atom of kind `word`.
; The slots are as `pack.rs` says; the pack is the word's domain.

(word sheet
  :inputs []
  :outputs [(sheet sheet)]
  :named [(size sheet-size)]
  :optional [(title text) (number text) (drawn-by text) (revision text) (date text) (material text) (page text)]
  ; :page (ruled 2026-10-27 on cad-core-021-R4 OQ3): the title block's Sheet field as written, "1 of 2" — a GA of two sheets carries one number and must say which sheet this is
  :labels true
  :op drawing-sheet
  :binds sheet
  :gloss "a drawing sheet of a size (A4, A3), landscape, on the kernel's own template, named by :as; its title block says the :title, the drawing :number, who it is :drawn-by, its :revision, its :date as written, its :material and its :page (\"1 of 2\", the Sheet field), and the scale of its views; a field not given is left blank"
  :example "sheet :size A4 :title \"Spindle housing\" :number \"SH-001\" :revision \"A\" :date \"2026-10-22\" :drawn-by \"AT\" :as drawing")

(word view
  :inputs [(solid solid) (sheet sheet)]
  :also-inputs [(assembly assembly) (sheet sheet)]
  :outputs [(view view)]
  :named [(from projection) (scale scale) (at position)]
  :labels true
  :op drawing-view
  :binds view
  :gloss "draw the finished part (or the assembly) on the sheet as seen :from the front, top or right, at a :scale, centred :at x y on the sheet, and name it"
  :example "cube drawing view :from front :scale 1:1 :at 100 mm 150 mm :as front-view")

(word views
  :inputs [(solid solid) (sheet sheet)]
  :also-inputs [(assembly assembly) (sheet sheet)]
  :outputs [(views views)]
  :named [(from projections) (scale scale) (at position)]
  :labels true
  :op drawing-views
  :binds views
  :gloss "draw the finished part (or the assembly) on the sheet as a third-angle projection group, seen :from the sides named (front, top, right), the first the anchor the others are set out about, at one :scale, the anchor centred :at x y, and name it; front-of, top-of and right-of the group are its views"
  :example "housing drawing views :from front top right :scale 1:2 :at 90 mm 130 mm :as housing-views")

(word section-view
  :inputs [(view view)]
  :outputs [(section view)]
  :named [(through plane) (from section-side) (scale scale) (at position)]
  :labels true
  :op drawing-section
  :binds section-view
  :gloss "cut the view :through a datum plane (in a view of the assembly, an instance's interface: `:through shell-1 interface bearing` cuts through a bore's or a journal's axis, or on a face's plane) and draw the cut seen :from the left, right, above or below of the view, square on, at a :scale, centred :at x y, and name it"
  :example "plan section-view :through centre-plane :from below :scale 1:2 :at 200 mm 150 mm :as section-a")

(word dimension
  :inputs [(site faces) (view view)]
  :also-inputs [[(site edges) (view view)] [(first interface) (second interface) (view view)] [(interface interface) (view view)]]
  :outputs []
  :named [(kind dimension-kind)]
  :optional [(on dimension-side) (offset position)]
  :labels true
  :op drawing-dimension
  :binds dimension
  :gloss "dimension the faces or edges as the view shows them (or, in a view of the assembly, between an interface of each of two instances): a distance across (x), up (y) or true, a diameter or a radius, the angle between two edges the view draws (:kind angle, ruled 2026-10-26), or a thread's designation as a callout on one threaded interface (:kind thread, from the interface's nominal; the helix is not modelled), drawn :on a side (below, above, left, right) if named, its label :offset dx dy from the view's centre if named, and name it"
  :example "cube front-of front-view dimension :kind distance-x :as width")

(word export
  :inputs [(sheet sheet)]
  :also-inputs [(solid solid)]
  :outputs []
  :named [(as export-format) (to path)]
  :op drawing-export
  :binds export
  :gloss "write the sheet out :as dxf (headless) or svg or pdf (drawn by the GUI's renderer), or the solid :as step, stl or fcstd (headless), :to a file inside the build's output directory"
  :example "drawing export :as dxf :to cube-drawing.dxf")

(word balloon
  :inputs [(instance instance) (view view)]
  :outputs []
  :named [(item item)]
  :labels true
  :op drawing-balloon
  :binds balloon
  :gloss "point at the instance in a view of the assembly with a balloon showing its :item in the bill of materials (auto: the bill's), its leader on the instance's centroid, and name it"
  :example "cap-1 headstock-views front-of balloon :item auto :as cap-1-balloon")

(word bom-table
  :inputs [(sheet sheet)]
  :outputs []
  :named [(at position)]
  :labels true
  :op drawing-bom-table
  :binds bom-table
  :gloss "draw the bill of materials on the sheet as a table, an item a row, centred :at x y, and name it"
  :example "drawing bom-table :at 200 mm 120 mm :as parts-list")
