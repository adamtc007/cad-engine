; LANDED (T7.5 step 4, cad-core-029-R3; owner-authorised at the prompt, T7 standing ruling 2): in
; crates/cad-vocab/src/pack/drawing.dsl after `bom-table`, with `Op::Note` in the op table and the board's `Mark`
; record (layer 9) in the same commit; the lexicon 84 -> 87 with its two neighbours.
;
; (word note
;   :inputs [(sheet sheet)]
;   :outputs []
;   :named [(text text) (at position)]
;   :labels true
;   :op drawing-note
;   :gloss "write a note of :text on the sheet, its first line's start :at x y on the sheet, and name it"
;   :example "drawing note :text \"Tighten the clamp screws to 25 N m\" :at 20 mm 40 mm :as torque-note")
;
; Freedoms: none. Its mark: the sheet, its text, where it starts. Refused (C0094): an empty text. Drawn as an annotation; its
; text and place read back and held against the source (Law 6).
