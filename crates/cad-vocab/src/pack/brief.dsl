; The brief pack (T8.10, cad-core-045; rulings on cad-core-044, 2026-12-02): a design brief's statements, each a declaration — verb, subject, named values — written in a brief file of its own and brought into a design by `brief`, the file read upward from the design where it is, within the project (a product has its brief before its drawing: `briefs/`; ruling 3 on cad-core-057). The subject is a path, the product then its parts, read as a word's name operand is (ruled 2026-10-19). A statement makes nothing on the board; the build gives each a verdict.
; The conceptual level (T8.8, cad-core-047; rulings on cad-core-046): `define` states the product's tree by full path, `connect` joins two of its assemblies or parts directly by a named connection, landing on a face of each (cad-core-048), `prefer` and `choose` weigh and settle an assembly's alternatives; the check reports the tree and builds nothing.
; The slots are as `pack.rs` says; the pack is the word's domain.
; lowers nothing: no word here puts an instruction in the program or a node on the board, so the kernel-run cache's salt leaves this file out (scripts/gate-lib.sh, cad-core-048 slice 0; held by brief_words.rs, the_brief_pack_lowers_nothing).

(word brief
  :inputs []
  :outputs []
  :file true
  :op brief
  :gloss "the statements of the brief in the file named, relative to this one and within the project, made of this design: each path checked against its parts, and each statement given a verdict on every build, in each state it holds in — met; not met, with the figure and by how much; or not yet testable, with the reason; a limit not met does not stop the build, and the design's status says it was not met"
  :example "brief \"../../briefs/proa.cad\"")

(word realise
  :inputs []
  :outputs []
  :names true
  :named [(by names)]
  :optional [(copy count)]
  :op realise
  ; written in a drawn design, after its `brief` (cad-core-058; rulings on cad-core-057, option A): the drawn part says which box of the brief it realises; the subject is a path of the brief, a part, an assembly, an interface or a connection; `:by` names the design's instances, or for a connection its instances or mates, or for an interface its drawn interfaces, `<instance>.<interface>` (cad-core-071), as many as follow on the line; a part several off takes its instances in copy order, or one with `:copy n`; a connection between rows names its copy with `:copy n` (Law 10: the order is said, never matched by nearest)
  ; refused at check, with no kernel: a path that is no part, assembly, interface or connection of the brief; a name that is no instance or mate of the design; an instance that realises two paths; a count that is not the part's `:off`; two alternatives of one assembly drawn; a connection's foot that lands on what does not realise one of its ends, or crosses into a third; a drawn interface on an instance that does not realise its side's part, or the copy its copy stands on, of another kind than the side's `:offers`, or as many as the side is not; a mate named for a click that does not join two drawn interfaces realising its two sides, of its copy (cad-core-071)
  ; judged on every build, in each state the brief and the design share: each instance inside its box at its place, the frame taken from the instance realising the brief's first box and printed; met, not met with the figure and by how much, or not yet testable with the reason; not met is breached; a drawn interface's site inside its side's box, a placeholder's, which has no site, not yet testable (cad-core-071); a path with nothing realising it is listed not drawn, an instance realising no path answers to no path, neither a fault
  ; free to move (ruling 1 on cad-core-058; owner, 2026-12-05, cad-core-060): what is carried across a connection allowing a movement in that state and not in every state is not yet testable; a movement allowed in every state (a slideway) is no state's own, and what it carries is judged at the station its landing says; a connection's fittings, where it says its envelope, are judged inside its box, which stands on the part it lands on, turned as the part that brings it stands (cad-core-068)
  :gloss "in a drawn design, say which path of its brief the instances named realise, or for a connection its instances or mates, or for an interface its drawn interfaces (instance.interface): one of several off by :copy; each is held inside its box at its place on every build"
  :example "realise proa.hulls.main-hull :by hull-1")

(word define
  :inputs []
  :outputs []
  :names true
  :optional [(kind noun-kind) (off count) (envelope envelope) (spaced length) (along extent) (from side) (to side) (provides text) (offers interface-kind) (on face) (at point2) (allows movement) (about axis) (crosses names) (rests-on text) (chosen text) (vision-and-scope text) (domain text)]
  :op define
  ; what a statement rests on (cad-core-056): `:rests-on "2, 4.1"`, sections of the product's V&S by number; `:chosen "<what and why>"`, what was chosen and not given; either or both, on define, connect, limit and prefer; choose takes `:rests-on`, its `:because` being what it holds chosen (cad-core-056-R1); a module's `:rests-on` is its capability's, and what is under the module rests on the capability; the product names its V&S, `:vision-and-scope "<path from the brief's file>"`, and each section rested on is a numbered heading of it, one that is not an open question
  ; a figure not known is `?`, with its unit or without, wherever a brief takes a figure (owner, 2026-12-03; cad-core-056-R2): an envelope's size, a limit's bound, a count (`:off ?`), a row's spacing (`:spaced ?`, its `:along` then optional), a landing's place (`:at ? ?`, or either one), a turn (`:turned ? :about z`) and a requirement's gap (`:by ? mm`, cad-core-080); each is an open question by name and by which figure, and what wants it is not placed, with that reason; a landing left out is not said yet, and `:at` left out is the face's centre, as before
  ; the product is stated once, first: `define proa :kind product`; every path of the brief starts with it; a node's parent is the path above it, defined above it (T8.8, cad-core-047)
  ; a domain (cad-core-079; rulings on cad-core-078, the owner's "yes" of 2026-12-15): `define proa :kind domain` in the product's place, the template of a kind of product, its assemblies and parts, modules, interfaces, clicks, states, measures and requirements, with few figures or none; read as a brief and reported as a domain: its tree, its clicks matched so far, its structural verdicts state by state, each `?` under "each design gives it" and not an open question, and no boxes
  ; a design names the domain it was made from on its product line, `:domain "<path from the brief's file>"`, a `.cad` file within the project that is a domain, read beside the brief as its V&S is; refused where it is none; the design holds every statement it has and reads by its own lines alone; the domain is only compared against, by path under the root and nothing else: how many of its kinds are here, those left out, the design's own, and where it departs (the domain states a value that is not `?` and the design another, or leaves it out where that has a default), each with both values; reported, never refused, and where the design stands does not change
  ; a domain lists its measures and limits, each with its bound or "each design gives it" (cad-core-080; rulings on cad-core-079); its limits and requirements are compared as its kinds are, by verb and path, left out, the design's own or departing, a `?` the design's to give, prose not compared, departures counted by path; a domain changes as a V&S does, a new version beside the old (`<name>_v<n>.cad`): checked against it, a design is answered with the delta, statement by statement by verb and path (reads differently, gone, new), each with the design's statements at that path or none here, and a design whose domain has a later version beside it says so in one line; a drawn design brings in a design, never a domain
  ; a design's own part of the product's one V&S (cad-core-080; rulings on cad-core-078, question 2): `:rests-on "<sections>"` on a design's product line, read as on a module; a product with no domain, and a domain, rest on nothing; a statement of the domain resting on a section the design names as its own is reported, never refused
  ; a module groups assemblies under the capability it provides (owner, 2026-12-03, cad-core-055): one name under the product, no box and no connections of its own; its public side is what crosses it; `:provides` is prose the engine carries and does not read, its full text in the product's V&S
  ; an interface is a node of the part it belongs to (owner, 2026-12-15; rulings on cad-core-069): `define <part>.<name> :kind interface`, under a part, or under an assembly, public, each alternative carrying it on a part of its own (`:carried-by`, cad-core-071), nothing under it; what it offers (`:offers`, an interface kind, or left unsaid while the kind of the joint is not known), where it sits on its own part (`:on` a face, `:at` a place on it from its centre), its box (`:envelope`, standing outward from that face), how many (`:off`, `:spaced`, `:along`, counted once for each copy of its part), the movement it permits (`:allows`, `:about`) and what crosses it (`:crosses`, one name or more, the domain's to say: `load`, `power`, `coolant`; ruled on cad-core-078, answer 9); those six are said on an interface only
  ; several off is that many boxes, a row `:spaced` apart `:along` the product's length, width or height, standing evenly about where its landing puts it, each a plain copy of the first (cad-core-049; `:handed` withdrawn by the owner, 2026-12-02: a feature of a part or a connection at the draughting level)
  :gloss "in a brief, name the product, once (:kind product), or in its place the domain, the template a kind of product's designs are made from, each ? in it each design's to give (:kind domain), and on a design's product line the domain it was made from (:domain) and its own part of the V&S (:rests-on); or a module of it, one name under it, and the capability it provides (:kind module, :provides); or a node of it by its full path, an assembly or a part, how many off and the box it takes (:envelope, ? where not yet known), several off spaced along a side, an alternative of an assembly, or a state of the product; or an interface of a part or an assembly (:kind interface), what it offers (:offers), where it sits on that part (:on a face, :at a place on it), its box, how many on each copy of the part, the movement it permits (:allows, :about) and what crosses it, by name (:crosses); or a measure of it, square from a side of one part to a side of another (:from part.side :to part.side), for a limit to bound"
  :example "define proa.main-hull :kind part :envelope 8000 mm 4100 mm ?")

(word limit
  :inputs []
  :outputs []
  :names true
  :optional [(at-most length) (at-least length) (when state) (rests-on text) (chosen text)]
  :op limit
  :gloss "in a brief, bound a measure of the product at most or at least a length, in the state :when names or else in every state the design draws: the box round every instance (external-envelope.length along x, .width across y, .height up z), or a measure the brief defines"
  :example "limit proa.external-envelope.width :at-most 2550 mm :when folded")

(word require
  :inputs []
  :outputs []
  :names true
  :optional [(locked-to node) (clear-of node) (by length) (bears-on node) (needs referee) (says text) (when state) (rests-on text) (chosen text)]
  :op require
  ; what a brief requires of a thing (cad-core-066; rulings on cad-core-065, option A): one statement to one verdict, in the state :when names, declared above it, else in every state; recorded whether or not the engine can judge it
  ; judged from the boxes, with no kernel, one condition to a line: `:locked-to <path>`, nothing between the two is free to move in that state — every connection on the way rigid there, not let go; one that allows a movement, or is released, is not met, naming it; where a loop of connections is what would lock them, not yet testable, never met (the boxes do not count freedoms), and so where nothing joins them yet; `:clear-of <path>`, the two boxes do not overlap, and with `:by <length>` stand at least that far apart (`? mm` not yet testable); `:bears-on <path>`, the subject's bottom stands on the other's top, their footprints overlapping, not into it; each end a part or assembly defined above, neither under the other; not met says what was found and by how much; a box not placed is not yet testable, unless what is placed already fails
  ; what only loads or a trial can judge (Q15; ruling 1 on cad-core-065): `:needs loads` or `:needs trials` with `:says "<what is required>"`; it reads "not yet testable: needs loads" (or trials) in every state, is never met, and `:needs` is refused beside a condition
  ; `:says` may stand beside a condition too (ruling 1 on cad-core-066): the designer's own words for what is required, carried on the line and not read into; the condition is judged as it is without them
  :gloss "in a brief, state what is required of the product or a node of it, in the state :when names or else in every state: a condition judged from the boxes, locked to another node (:locked-to), clear of it (:clear-of, :by at least a gap) or bearing on it (:bears-on); or, where only loads or a trial can judge it, what it needs (:needs loads or trials) and what is required, in words (:says); recorded, and reported not yet testable, never met"
  :example "require proa.daggerboard :needs loads :says \"on a strike the board fails before the cassette\"")

(word connect
  :inputs []
  :outputs []
  :names true
  :optional [(to node) (as connection) (on face) (from face) (at point2) (allows movement) (turned angle) (about axis) (released flag) (when state) (carried-by node) (considered text) (envelope envelope) (rests-on text) (chosen text)]
  :op connect
  ; named connection is the interface (owner, 2026-12-02): the name is required and the connection's path is the product then the name; a line about it in another state is written against that path (cad-core-048)
  ; the interface and its position are two statements (V&S Q16, ruled 2026-12-15; cad-core-068): the line that makes it says the specification, what it joins, its size and what it allows; where it lands may be said there, or on a line of its own, `connect <name> :on <face> :from <face> :at x y`, its position, which holds in every state and with `:when` in that state; said once in every state, there or on its own line; that line says nothing else, and has its own `:rests-on` and `:chosen`; the report shows the position on a line of its own, and a list names each line, the interface or its position
  ; a box's faces in the brief's frame: x along, y across, z up; top +z, bottom -z, back +y, front -y, right +x, left -x; `:at` is along the face's two axes in x, y, z order, from its centre; faces are as the boxes stand in the state
  ; the connection is public, the rest of the assembly private (owner, 2026-12-03): a connection to an assembly is written once, to it; a line on its path `:carried-by` a part of one of its alternatives says, privately, where it lands and how it stands, in every state or `:when` one; a line on its path `:considered` says the connection is not decided, and what is not (cad-core-054-R1)
  ; `:turned` is in quarter-turns, so a box stays a box: the part it comes from stands turned from how it stands on the part it goes to; `:released` in a state, it places nothing and is not verified (cad-core-049)
  ; a connection is a part with a foot in both camps (owner, 2026-12-02; cad-core-060): `:envelope l w h` on the line that makes it, once (it is public, kept by every alternative that carries it), `?` where not known; its box stands on the face it lands on, at the landing's place, as the part it comes from stands, turned with it where it is turned (cad-core-068, reversing rulings on cad-core-060, point 2, first half), and the part it comes from lands on its far face, so stands off by its size along that direction; the box is drawn, counted in the external envelope, and holds the fittings that realise it; with no `:envelope` a connection has no size; a `?` in it places nothing across it
  ; the click (owner, 2026-12-15; rulings on cad-core-069): `connect <interface> :to <interface> :as <name>` joins a side of one part to its other side on another, its ends their parts; the click is the position: each side says its face and its box, so a click has no `:on`, `:from` or `:envelope`; where the side it goes to fixes no place on its part (`:at`), the click's `:at`, on its line or a line of its own (`connect <name> :at x y`), says it, and is refused where that side fixes its own; sides several off are paired in copy order, each copy of the part that comes placed by its first pair and checked by the rest; a side takes one other side in any one state and arrangement; `connect` joins a part to a part, or an interface to its other side, never one of each
  ; the other side has to match (owner, 2026-12-15; cad-core-071): a click's two sides are held to each other, kind by the mate table where both say what they offer, footprint as each stands after the click, how many in all, the movement each permits, what crosses; each line of the click allows no movement its sides do not; reported on the line after the click's, matched, matched so far (a `?` or a kind not said leaves that part open) or do not match, each difference named, the coming side's first; never refused, the click places what it can; an interface no connection joins, and each side a click leaves over where the counts differ, has a line, no other side, which is not a gap and does not change where the design stands; a part several off whose `:spaced` is not where its interfaces put its copies has one line in the boxes, both figures; a click to an assembly's interface is carried by a part of each alternative (`:carried-by`, with `:on` and `:at` saying where on that part the side sits, never `:from`)
  ; a stated interface is placed on its host whatever is behind it (V&S Q16, ruled 2026-12-15; cad-core-068): where the part it comes from has a `?` in its envelope, or none, its own box is drawn on the face it lands on all the same, counted and judged for clearance; that part is not placed, nor what hangs beyond it
  :gloss "in a brief, join one assembly or part to another :as a named connection, directly: rigid unless it allows a turn, a slide or both (:allows, :about the axis), or standing turned by quarter-turns (:turned, :about the axis); where it lands, its position, :on a face of the part it goes to, :from the facing face of the part it comes from, :at a place on that face from its centre, on the line that makes it or on a line of its own on the connection's path; in every state, or with :when only in the state named; a line on the connection's own path says how it holds in another state, or that it is let go in it (:released); a connection to an assembly, a line on its path says which part of an alternative carries it (:carried-by), and where it lands and how it stands, privately; or that it is still considered, and what is undecided (:considered); on the line that makes it, its own box where its size matters (:envelope, ? where not yet known), standing with the part it comes from, placed on the part it goes to whatever is behind it, what comes standing off by it; or click an interface of one part :to its other side on another, each side saying its own face and box, the click's :at saying where the side it goes to sits on its part where that side does not; the two sides held to each other and the match reported, never refused"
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
