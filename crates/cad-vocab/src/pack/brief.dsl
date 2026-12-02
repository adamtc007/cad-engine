; The brief pack (T8.10, cad-core-045; rulings on cad-core-044, 2026-12-02): a design brief's statements, each a declaration — verb, subject, named values — written in a brief file of its own and brought into a design by `brief`. The subject is a path, the product then its parts, read as a word's name operand is (ruled 2026-10-19). A statement makes nothing on the board; the build gives each a verdict.
; The conceptual level (T8.8, cad-core-047; rulings on cad-core-046): `define` states the product's tree by full path, `connect` joins two of its assemblies or parts directly, `prefer` and `choose` weigh and settle an assembly's alternatives; the check reports the tree and builds nothing.
; The slots are as `pack.rs` says; the pack is the word's domain.
; lowers nothing: no word here puts an instruction in the program or a node on the board, so the kernel-run cache's salt leaves this file out (scripts/gate-lib.sh, cad-core-048 slice 0; held by brief_words.rs, the_brief_pack_lowers_nothing).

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
  :optional [(kind noun-kind) (off count) (envelope envelope) (from side) (to side)]
  :op define
  ; the product is stated once, first: `define proa :kind product`; every path of the brief starts with it; a node's parent is the path above it, defined above it (T8.8, cad-core-047)
  :gloss "in a brief, name the product, once (:kind product); or a node of it by its full path, an assembly or a part, how many off and the box it takes (:envelope, ? where not yet known), an alternative of an assembly, or a state of the product; or a measure of it, square from a side of one part to a side of another (:from part.side :to part.side), for a limit to bound"
  :example "define proa.main-hull :kind part :envelope 8000 mm 4100 mm ?")

(word limit
  :inputs []
  :outputs []
  :names true
  :optional [(at-most length) (at-least length) (when state)]
  :op limit
  :gloss "in a brief, bound a measure of the product at most or at least a length, in the state :when names or else in every state the design draws: the box round every instance (external-envelope.length along x, .width across y, .height up z), or a measure the brief defines"
  :example "limit proa.external-envelope.width :at-most 2550 mm :when folded")

(word connect
  :inputs []
  :outputs []
  :names true
  :named [(to node)]
  :optional [(allows movement) (about axis) (when state)]
  :op connect
  ; direct, node to node; the spot on each is a later slice (rulings on cad-core-046, 1 and 7)
  :gloss "in a brief, join one assembly or part to another, directly: rigid unless it allows a turn, a slide or both (:allows, :about the axis); in every state, or with :when only in the state named, that state's exception; while it lies inside an alternative not chosen it is considered, and fixed otherwise"
  :example "connect proa.main-beam :to proa.ama :allows turn :about z :when folding")

(word prefer
  :inputs []
  :outputs []
  :names true
  :op prefer
  :gloss "in a brief, mark an alternative of an assembly as the working assumption, until one is chosen"
  :example "prefer proa.main-beam.twin")

(word choose
  :inputs []
  :outputs []
  :names true
  :named [(because text)]
  :op choose
  :gloss "in a brief, settle which alternative of an assembly the design takes, and say why: the others stay in the record, set aside"
  :example "choose proa.main-beam.twin :because \"two thin beams fold under the deck\"")
