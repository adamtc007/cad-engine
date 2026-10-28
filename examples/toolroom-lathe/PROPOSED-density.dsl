; LANDED (T7.3 step 3, cad-core-027-R4; owner-authorised at the prompt, T7 standing ruling 2): in
; crates/cad-vocab/src/pack/feature.dsl before `fuse`, with `Op::Density` in the op table in the same commit; the
; lexicon 83 → 84. A new unit with it, `kg/m3` (Unit::Density, Ty::Density): a literal carries its unit.
;
; (word density
;   :inputs [(rho density)]
;   :outputs []
;   :op density
;   :gloss "the material density of this part, in kg/m3: the part's nominal, from which the kernel's volume and centre of
;           volume become a mass and a centre of mass, the part's alone and summed through its instances in an assembly's
;           report; an imported body, which has no history to say it, takes it at `adopt :density`"
;   :example "7850 kg/m3 density")
;
; And on `adopt` (reference.dsl), one optional named value: `:optional [(density density)]`, for the imported body. A new
; slot on an existing word, named in the receipt (standing ruling 5).
;
; Freedoms: none. It makes nothing on the board; the checker records the figure (`Report::density`) and the engine reads
; the kernel's volume and `CenterOfMass` of the body (`body.com`), so mass = volume x density and the centre is the
; kernel's. An assembly stands each made instance's part mass where the instance is (the link's turn and offset) and sums,
; the centre the mass-weighted mean; a made instance whose part states no density is left out and named (`massless`):
; Law 12, no guessed figure. The facts: `body.mass`, `instance.<i>.mass`, `mass`, `mass.left-out` (conformance).
