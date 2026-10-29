; The feature pack (layer 5: the features, and how far a cut goes): its words, each an atom of kind `word`.
; The slots are as `pack.rs` says; the pack is the word's domain.

(word pad
  :inputs [(sketch sketch) (length length)]
  :outputs [(solid solid)]
  :labels true
  :binds pad
  :op pad
  :gloss "raise a solid from a fully constrained sketch"
  :example "outline 10 mm pad")

(word blank
  :inputs [(sketch sketch) (length length)]
  :outputs [(solid solid)]
  :labels true
  :binds blank
  :op blank
  :gloss "raise a solid of its own from a fully constrained sketch, on nothing: a new piece, its body apart"
  :example "pin-end 30 mm blank :as dowel")

; :hash (T7.5, ruled 2026-10-29): an optional pin, cad-inspect's content hash of the body (`cad-mcp inspect`); a new slot, no signature changed
(word import
  :inputs []
  :outputs [(solid solid)]
  :optional [(hash text)]
  :file true
  :labels true
  :binds import
  :op import
  :gloss "a solid read from the STEP file named, relative to this one, and named by :as: a body of its own with no history, its faces named only by adopting them; its content is hashed as a part's is; :hash pins the body, cad-inspect's hash of its faces, and the check refuses it by name where the file's body differs"
  :example "import \"cap.step\" :as cap")

; density (T7.3; ruled at entry, standing ruling 2): a part's nominal, as `expose :nominal` is an interface's; no freedoms, nothing on the board
(word density
  :inputs [(rho density)]
  :outputs []
  :op density
  :gloss "the material density of this part, in kg/m3: the part's nominal, from which the kernel's volume and centre of volume become a mass and a centre of mass, the part's alone and summed through its instances in an assembly's report; an imported body, which has no history to say it, takes it at `adopt :density`"
  :example "7850 kg/m3 density")

(word fuse
  :inputs [(base solid) (tool solid)]
  :outputs [(solid solid)]
  :labels true
  :binds fuse
  :op fuse
  :gloss "make two solids one, each the last made of its body; the history goes on from the one"
  :example "housing boss fuse :as bossed")

(word cut
  :inputs [(base solid) (tool solid)]
  :outputs [(solid solid)]
  :labels true
  :binds cut
  :op cut
  :gloss "take the tool solid away from the base, each the last made of its body"
  :example "housing dowel cut :as doweled")

(word common
  :inputs [(base solid) (tool solid)]
  :outputs [(solid solid)]
  :labels true
  :binds common
  :op common
  :gloss "keep what two solids have in common, each the last made of its body"
  :example "stock envelope common :as trimmed")

(word pocket
  :inputs [(sketch sketch) (terminator terminator)]
  :outputs [(solid solid)]
  :labels true
  :binds pocket
  :op pocket
  :gloss "cut a sketch into the solid as far as the terminator says"
  :example "bore through pocket :as hole")

(word revolve
  :inputs [(sketch sketch)]
  :outputs [(solid solid)]
  :named [(about axis)]
  :labels true
  :binds revolve
  :op revolve
  :gloss "turn a fully constrained profile a full turn about the sketch's x or y axis into a solid"
  :example "profile revolve :about x :as spindle")

(word groove
  :inputs [(sketch sketch)]
  :outputs [(solid solid)]
  :named [(about axis)]
  :labels true
  :binds groove
  :op groove
  :gloss "turn a fully constrained profile a full turn about the sketch's x or y axis and cut it from the solid"
  :example "relief-cut groove :about x :as thread-relief")

(word through
  :inputs []
  :outputs [(terminator terminator)]
  :op terminator-through
  :gloss "cut all the way through the solid"
  :example "bore through pocket")

(word to-depth
  :inputs [(depth length)]
  :outputs [(terminator terminator)]
  :op terminator-depth
  :gloss "cut to a depth from the sketch plane, and stop: a blind pocket"
  :example "bore 25 mm to-depth pocket :as blind")

(word up-to
  :inputs [(face faces)]
  :outputs [(terminator terminator)]
  :op terminator-up-to
  :gloss "cut until the face named, and stop there"
  :example "bore block bottom-of up-to pocket")

(word linear
  :inputs [(feature solid)]
  :outputs [(solid solid)]
  :also-inputs [[(element element) (count count)]]
  :also-outputs [[]]
  :named [(spacing length) (along axis)]
  :optional [(count count)]
  :labels true
  :binds pattern
  :op pattern-linear
  :gloss "repeat a feature in a row, count off at the spacing, along x or y; in a sketch, a named circle the count given, its copies named by its name and index"
  :example "hole1 linear :count 2 off :spacing 80 mm :along x :as row")

(word polar
  :inputs [(feature solid)]
  :outputs [(solid solid)]
  :also-inputs [[(element element) (count count)]]
  :also-outputs [[]]
  :named [(about axis)]
  :optional [(count count) (from angle)]
  ; :from <angle> (T7.3, audit P4): in a sketch, the set is turned that far round the origin from where its element is drawn, the element included — draw the first on the axis at the radius, turn the set to its angle
  :labels true
  :binds pattern
  :op pattern-polar
  :gloss "repeat a feature in a circle, count off, about z (the sketch's normal through its origin) or a datum axis; in a sketch, a named circle or arc the count given about z, its copies named by its name and index, arcs ringed round meeting each other; a circle's set turned :from an angle round the origin, its first included"
  :example "hole1 polar :count 6 off :about spindle :as bolts")

(word fillet
  :inputs [(edges edges) (radius length)]
  :outputs [(solid solid)]
  :labels true
  :binds fillet
  :op fillet
  :gloss "round the edges to a radius"
  :example "block sides-of edges-of vertical 5 mm fillet :as corners")

(word chamfer
  :inputs [(edges edges) (length length)]
  :outputs [(solid solid)]
  :labels true
  :binds chamfer
  :op chamfer
  :gloss "bevel the edges by a length"
  :example "bore around 1 mm chamfer :as lead-in")
