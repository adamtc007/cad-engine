; LANDED (T7.5 step 4, cad-core-029-R3; owner-authorised at the prompt, T7 standing ruling 2): in
; crates/cad-vocab/src/pack/drawing.dsl after `bom-table`, with `Op::Finish` in the op table and the board's `Mark`
; record (layer 9) in the same commit; the lexicon 84 -> 87 with its two neighbours.
;
; (word finish
;   :inputs [(site faces) (view view)]
;   :also-inputs [(interface interface) (view view)]
;   :outputs []
;   :named [(surface text) (at position)]
;   :labels true
;   :op drawing-finish
;   :gloss "mark the surface finish of the faces as the view shows them (or, in a view of the assembly, of an instance's interface) with the ISO 1302 symbol, material removal required: its :surface the process (\"ground\", \"lapped\", \"honed\", \"scraped\") or the roughness (\"Ra 0.8\", an ISO 1302 preferred value in µm), the symbol standing :at dx dy from the view's centre, and name it"
;   :example "plate top-of plate-views front-of finish :surface \"ground\" :at 0 mm 20 mm :as ground-a")
;
; Freedoms: none. It makes nothing on the board but its mark: the faces (a dimension's, `ref_refusal` checked) or the
; instance's interface it is on, its text, where it stands. Refused (C0094): a roughness off the ISO 1302 preferred series,
; a process not written over the symbol. Drawn as a DrawViewSymbol (the V closed by its bar, material removal required,
; the long arm extended and the text over it) put on the page at its view's point; its state read back.
