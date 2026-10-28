; LANDED (T7.3 step 2, cad-core-027-R3; owner-authorised at the prompt, T7 standing ruling 2): in
; crates/cad-vocab/src/pack/assembly.dsl after `place`'s neighbours, with `Op::FrameAt` in the op table in the same
; commit; the lexicon 82 → 83.
;
; (word frame-at
;   :inputs [(axis interface) (face interface)]
;   :outputs []
;   :optional [(offset length)]
;   :labels true
;   :op frame-at
;   :gloss "a named frame on the assembly from an interface that has an axis (a bore, a journal, a taper) and one that has a
;           plane, of the instances where their mates leave them: its origin is where the axis meets the plane, moved :offset
;           along the plane's normal out of the material (a negative one into it), its two directions that normal (the tool
;           vector) and the axis; resolved through the mates and so through a sub-assembly and an articulation, the frame
;           stands wherever they leave its instances"
;   :example "qsm-1.spindle-seat qsm-1.cassette-face frame-at :offset -195 mm :as qsm-tcp")
;
; Freedoms: none. It makes nothing on the board; the checker resolves it at the end of the check (`place_frames`) from the
; mates' placements and the interfaces' recorded geometry, and refuses (C0093) an axis lying in the face's plane. A frame
; whose part is not built yet waits (Law 12). The facts are the engine's: each frame, and for each pair the distance and
; each one's perpendicular distance to the other's axis line (conformance `frame.<a>.<b>`).
