; LANDED (T7.5, cad-core-029-R5; ruled (a) on cad-core-029-R4 OQ1): in crates/cad-vocab/src/pack/drawing.dsl after
; `note`, with `Op::OptionsTable` and the board's `MarkKind::Options` (a mark of the sheet, as a note is) in the same commit;
; the lexicon 87 -> 88. As landed: filled at render by `export` (the design built first, every configuration's facts the
; rows of the build that exports; a build alone draws the names and dashes); the frame fit is not checked at check (the
; rows are the engine's); its cells are held by a kernel test, not read back by the build. The proposal as it was:
;
; PROPOSED (T7.5 step 7, cad-core-029-R4; T7 standing ruling 2): not landed. The ruling on cad-core-028 OQ5 puts an
; options table on each GA, "every configuration's TCP, mass and margin from the facts". No word draws it, and the
; facts it shows are known only after every configuration is built, so landing it is more than a step: for the owner.
;
; (word options-table
;   :inputs [(sheet sheet)]
;   :outputs []
;   :named [(at position)]
;   :labels true
;   :op drawing-options-table
;   :gloss "draw the design's configurations on the sheet as a table, one row each: its name, its TCP, its whole mass, and its least support margin with the instance and the position, read from each configuration's build, centred :at x y, and name it"
;   :example "ga options-table :at 300 mm 60 mm :as options")
;
; Freedoms: none. Board: a table record beside `BomTable` (layer 9): its sheet and where it stands. Check: on a sheet of a
; design with `variant`s (a design without one has no options, refused by name); its extent held to the frame as the
; bill's is (C0089).
;
; What it needs that no word has needed (the reason it is not landed here): its rows are kernel facts of every variant
; (Law 6; the TCP, the mass and the margin are not predicted), while each variant's page is emitted before any variant
; is built. Two ways:
;   (a) at render: the page carries an empty table of rows by name; `render` builds every variant first (as it does
;       today), then fills each page's table from the outcomes' facts before the GUI draws it, and reads it back.
;       Every build's script is unchanged, so the store's hits stand; the table is the renderer's alone.
;   (b) a second pass in the build: every variant built, then each page re-emitted with the rows as text. Every
;       design with an options table builds its pages twice; conformance hashes the second.
; Proposed: (a). The number of rows is the number of variants, and the columns fixed (name, TCP x y z, mass kg,
; least margin mm with the instance and the position, or "none" without an articulation).
