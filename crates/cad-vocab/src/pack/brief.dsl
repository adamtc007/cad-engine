; The brief pack (T8.10, cad-core-045; rulings on cad-core-044, 2026-12-02): a design brief's statements, each a declaration — verb, subject, named values — written in a brief file of its own and brought into a design by `brief`. The subject is a path, the product then its parts, read as a word's name operand is (ruled 2026-10-19). A statement makes nothing on the board; the build gives each a verdict.
; The slots are as `pack.rs` says; the pack is the word's domain.

(word brief
  :inputs []
  :outputs []
  :file true
  :op brief
  :gloss "the statements of the brief in the file named, relative to this one, made of this design: each path checked against its parts, and each statement given a verdict on every build, in each state it holds in — met; not met, with the figure and by how much; or not yet testable, with the reason; a limit not met does not stop the build, and the design's status says it was not met"
  :example "brief \"proa-brief.cad\"")

(word define
  :inputs []
  :outputs []
  :names true
  :optional [(kind noun-kind) (from side) (to side)]
  :op define
  ; the product is stated once, first: `define proa :kind product`; every path of the brief starts with it or with a part
  :gloss "in a brief, name the product, once (:kind product); or name a measure of it, square from a side of one part to a side of another (:from part.side :to part.side), for a limit to bound"
  :example "define proa.sailing-beam :from hull-body.lee-side :to ama.outer-side")

(word limit
  :inputs []
  :outputs []
  :names true
  :optional [(at-most length) (at-least length) (when state)]
  :op limit
  :gloss "in a brief, bound a measure of the product at most or at least a length, in the state :when names or else in every state the design draws: the box round every instance (external-envelope.length along x, .width across y, .height up z), or a measure the brief defines"
  :example "limit proa.external-envelope.width :at-most 2550 mm :when folded")
