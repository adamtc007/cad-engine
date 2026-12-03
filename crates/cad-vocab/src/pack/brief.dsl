; The brief pack (T8.10, cad-core-045; rulings on cad-core-044, 2026-12-02): a design brief's statements, each a declaration — verb, subject, named values — written in a brief file of its own and brought into a design by `brief`. The subject is a path, the product then its parts, read as a word's name operand is (ruled 2026-10-19). A statement makes nothing on the board; the build gives each a verdict.
; The conceptual level (T8.8, cad-core-047; rulings on cad-core-046): `define` states the product's tree by full path, `connect` joins two of its assemblies or parts directly by a named connection, landing on a face of each (cad-core-048), `prefer` and `choose` weigh and settle an assembly's alternatives; the check reports the tree and builds nothing.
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
  :optional [(kind noun-kind) (off count) (envelope envelope) (spaced length) (along extent) (from side) (to side) (provides text) (rests-on text) (chosen text) (vision-and-scope text)]
  :op define
  ; what a statement rests on (cad-core-056): `:rests-on "2, 4.1"`, sections of the product's V&S by number; `:chosen "<what and why>"`, what was chosen and not given; either or both, on define, connect, limit and prefer; choose takes `:rests-on`, its `:because` being what it holds chosen (cad-core-056-R1); a module's `:rests-on` is its capability's, and what is under the module rests on the capability; the product names its V&S, `:vision-and-scope "<path from the brief's file>"`, and each section rested on is a numbered heading of it, one that is not an open question
  ; a figure not known is `?`, with its unit or without, wherever a brief takes a figure (owner, 2026-12-03; cad-core-056-R2): an envelope's size, a limit's bound, a count (`:off ?`), a row's spacing (`:spaced ?`, its `:along` then optional), a landing's place (`:at ? ?`, or either one) and a turn (`:turned ? :about z`); each is an open question by name and by which figure, and what wants it is not placed, with that reason; a landing left out is not said yet, and `:at` left out is the face's centre, as before
  ; the product is stated once, first: `define proa :kind product`; every path of the brief starts with it; a node's parent is the path above it, defined above it (T8.8, cad-core-047)
  ; a module groups assemblies under the capability it provides (owner, 2026-12-03, cad-core-055): one name under the product, no box and no connections of its own; its public side is what crosses it; `:provides` is prose the engine carries and does not read, its full text in the product's V&S
  ; several off is that many boxes, a row `:spaced` apart `:along` the product's length, width or height, standing evenly about where its landing puts it, each a plain copy of the first (cad-core-049; `:handed` withdrawn by the owner, 2026-12-02: a feature of a part or a connection at the draughting level)
  :gloss "in a brief, name the product, once (:kind product); or a module of it, one name under it, and the capability it provides (:kind module, :provides); or a node of it by its full path, an assembly or a part, how many off and the box it takes (:envelope, ? where not yet known), several off spaced along a side, an alternative of an assembly, or a state of the product; or a measure of it, square from a side of one part to a side of another (:from part.side :to part.side), for a limit to bound"
  :example "define proa.main-hull :kind part :envelope 8000 mm 4100 mm ?")

(word limit
  :inputs []
  :outputs []
  :names true
  :optional [(at-most length) (at-least length) (when state) (rests-on text) (chosen text)]
  :op limit
  :gloss "in a brief, bound a measure of the product at most or at least a length, in the state :when names or else in every state the design draws: the box round every instance (external-envelope.length along x, .width across y, .height up z), or a measure the brief defines"
  :example "limit proa.external-envelope.width :at-most 2550 mm :when folded")

(word connect
  :inputs []
  :outputs []
  :names true
  :optional [(to node) (as connection) (on face) (from face) (at point2) (allows movement) (turned angle) (about axis) (released flag) (when state) (carried-by node) (considered text) (rests-on text) (chosen text)]
  :op connect
  ; named connection is the interface (owner, 2026-12-02): the name is required and the connection's path is the product then the name; a line about it in another state is written against that path (cad-core-048)
  ; a box's faces in the brief's frame: x along, y across, z up; top +z, bottom -z, back +y, front -y, right +x, left -x; `:at` is along the face's two axes in x, y, z order, from its centre; faces are as the boxes stand in the state
  ; the connection is public, the rest of the assembly private (owner, 2026-12-03): a connection to an assembly is written once, to it; a line on its path `:carried-by` a part of one of its alternatives says, privately, where it lands and how it stands, in every state or `:when` one; a line on its path `:considered` says the connection is not decided, and what is not (cad-core-054-R1)
  ; `:turned` is in quarter-turns, so a box stays a box: the part it comes from stands turned from how it stands on the part it goes to; `:released` in a state, it places nothing and is not verified (cad-core-049)
  :gloss "in a brief, join one assembly or part to another :as a named connection, directly: rigid unless it allows a turn, a slide or both (:allows, :about the axis), or standing turned by quarter-turns (:turned, :about the axis); where it lands, :on a face of the part it goes to, :from the facing face of the part it comes from, :at a place on that face from its centre; in every state, or with :when only in the state named; a line on the connection's own path says how it holds in another state, or that it is let go in it (:released); a connection to an assembly, a line on its path says which part of an alternative carries it (:carried-by), and where it lands and how it stands, privately; or that it is still considered, and what is undecided (:considered)"
  :example "connect proa.ama :to proa.main-hull :as ama-clamp :on bottom :from top :at 0 mm 425 mm :when folded")

(word prefer
  :inputs []
  :outputs []
  :names true
  :optional [(rests-on text) (chosen text)]
  :op prefer
  :gloss "in a brief, mark an alternative of an assembly as the working assumption, until one is chosen"
  :example "prefer proa.main-beam.twin")

(word choose
  :inputs []
  :outputs []
  :names true
  :named [(because text)]
  :optional [(rests-on text)]
  :op choose
  :gloss "in a brief, settle which alternative of an assembly the design takes, and say why: the others stay in the record, set aside"
  :example "choose proa.main-beam.twin :because \"two thin beams fold under the deck\"")
