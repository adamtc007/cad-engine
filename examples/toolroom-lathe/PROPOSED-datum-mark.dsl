; LANDED (T7.5 step 4, cad-core-029-R3; owner-authorised at the prompt, T7 standing ruling 2): in
; crates/cad-vocab/src/pack/drawing.dsl after `bom-table`, with `Op::DatumMark` in the op table and the board's `Mark`
; record (layer 9) in the same commit; the lexicon 84 -> 87 with its two neighbours.
;
; (word datum-mark
;   :inputs [(site faces) (view view)]
;   :also-inputs [(interface interface) (view view)]
;   :outputs []
;   :named [(letter text) (at position)]
;   :labels true
;   :op drawing-datum-mark
;   :gloss "mark the faces as the view shows them (or, in a view of the assembly, an instance's interface) as a datum feature (ISO 5459): its :letter in the frame, one capital, not I, O or Q, once on a drawing, its triangle :at dx dy from the view's centre and its frame above it, and name it"
;   :example "plate bottom-of plate-views front-of datum-mark :letter \"A\" :at 0 mm -20 mm :as datum-a")
;
; Freedoms: none. Its mark: the faces or interface, its letter, where its triangle stands. Refused (C0094): not one capital,
; I, O or Q, or a letter marked already on the drawing. Drawn as a balloon square with a filled triangle on the face (ISO
; 5459), its frame 10 mm above in the view; its text and place read back and held against the source (Law 6).
