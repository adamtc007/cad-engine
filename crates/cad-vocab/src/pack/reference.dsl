; The reference pack (the reference type, the bridge from intent to realised topology (Law 10)): its words, each an atom of kind `word`.
; The slots are as `pack.rs` says; the pack is the word's domain.

(word top-of
  :inputs [(feature solid)]
  :also-inputs [[(group views)]]
  :outputs [(faces faces)]
  :also-outputs [[(view view)]]
  :op select-top
  :binds top-of
  :gloss "the face a pad ends on; of a projection group, its top view"
  :example "block top-of")

(word bottom-of
  :inputs [(feature solid)]
  :outputs [(faces faces)]
  :op select-bottom
  :binds bottom-of
  :gloss "the face a pad starts from"
  :example "block bottom-of")

(word sides-of
  :inputs [(feature solid)]
  :outputs [(faces faces)]
  :op select-sides
  :binds sides-of
  :gloss "the faces a pad sweeps out round its profile"
  :example "block sides-of")

(word front-of
  :inputs [(feature solid)]
  :also-inputs [[(group views)]]
  :outputs [(faces faces)]
  :also-outputs [[(view view)]]
  :op select-front
  :binds front-of
  :gloss "the one side of a pad that faces the front, -y; of a projection group, its front view"
  :example "block front-of")

(word back-of
  :inputs [(feature solid)]
  :outputs [(faces faces)]
  :op select-back
  :binds back-of
  :gloss "the one side of a pad that faces the back, +y"
  :example "block back-of")

(word left-of
  :inputs [(feature solid)]
  :outputs [(faces faces)]
  :op select-left
  :binds left-of
  :gloss "the one side of a pad that faces left, -x"
  :example "block left-of")

(word right-of
  :inputs [(feature solid)]
  :also-inputs [[(group views)]]
  :outputs [(faces faces)]
  :also-outputs [[(view view)]]
  :op select-right
  :binds right-of
  :gloss "the one side of a pad that faces right, +x; of a projection group, its right view"
  :example "block right-of")

(word walls-of
  :inputs [(feature solid)]
  :outputs [(faces faces)]
  :op select-walls
  :binds walls-of
  :gloss "the faces a pocket cuts round its profile: the wall of a bore"
  :example "bore walls-of")

(word edges-of
  :inputs [(faces faces)]
  :outputs [(edges edges)]
  :op select-edges
  :binds edges-of
  :gloss "the edges that bound those faces"
  :example "block sides-of edges-of")

(word vertical
  :inputs [(edges edges)]
  :outputs [(edges edges)]
  :op select-vertical
  :binds vertical
  :gloss "keep the edges that run up the build axis"
  :example "block sides-of edges-of vertical")

(word horizontal
  :inputs [(edges edges)]
  :outputs [(edges edges)]
  :op select-horizontal
  :binds horizontal
  :gloss "keep the edges that run across the build axis"
  :example "block top-of edges-of horizontal")

(word around
  :inputs [(feature solid)]
  :outputs [(edges edges)]
  :op select-around
  :binds around
  :gloss "the rim a pocket leaves on the face it enters"
  :example "bore around")

(word centre-of
  :inputs [(face faces)]
  :outputs [(centre point2)]
  :op centre-of
  :binds centre-of
  :gloss "the centre of mass of one planar face (a hole in it moves it), as a point in the sketch being drawn"
  :example "block top-of centre-of Ø40 mm circle")

(word face-of
  :inputs [(element element)]
  :outputs [(faces faces)]
  :op select-face-of
  :binds face-of
  :gloss "the one face a feature swept from an element of its sketch, the element named in the feature's scope"
  :example "spindle.journal-2 face-of")

(word faces-of
  :inputs [(element element)]
  :also-inputs [[(feature solid)]]
  :outputs [(faces faces)]
  :also-outputs [[(faces faces)]]
  :op select-faces-of
  :binds faces-of
  :gloss "the faces a feature swept from an element of its sketch, or from each of a set a repeat made; of a feature, from every element of its sketch"
  :example "shell.lobe faces-of")

(word ridges-of
  :inputs [(faces faces)]
  :outputs [(edges edges)]
  :op select-ridges
  :binds ridges-of
  :gloss "the edges where faces of the set meet each other: the ridges between lobes"
  :example "shell.lobe faces-of ridges-of")

(word between
  :inputs [(a faces) (b faces)]
  :also-inputs [[(base solid) (tool solid)]]
  :also-outputs [[(faces faces)]]
  :outputs [(edges edges)]
  :op select-between
  :binds between
  :gloss "the edges where two sets of faces meet; of two solids, the faces their boolean kept of the second (a cut's walls where the tool went)"
  :example "shell.lobe.2 face-of shell.lobe.3 face-of between")

(word nearest
  :inputs [(faces faces) (to faces)]
  :also-inputs [[(faces faces) (to axis)] [(faces faces) (to plane)]]
  :outputs [(faces faces)]
  :also-outputs [[(faces faces)] [(faces faces)]]
  :op select-nearest
  :binds nearest
  :gloss "of the faces, the one nearest a face (an end) or a datum; faces as near as each other are candidates"
  :example "spindle.collar faces-of spindle.chuck-end face-of nearest")

(word largest
  :inputs [(faces faces)]
  :outputs [(faces faces)]
  :op select-largest
  :binds largest
  :gloss "of the faces, the one of the largest area; faces as large as each other are candidates"
  :example "spindle faces-of largest")

(word smallest
  :inputs [(faces faces)]
  :outputs [(faces faces)]
  :op select-smallest
  :binds smallest
  :gloss "of the faces, the one of the smallest area; faces as small as each other are candidates"
  :example "spindle faces-of smallest")

(word from
  :inputs [(faces faces) (end faces)]
  :outputs [(faces faces)]
  :named [(nth count)]
  :op select-nth
  :binds from
  :gloss "of the faces, the nth counting out from an end, the nearest first; faces as far as each other are candidates"
  :example "spindle.shoulder faces-of spindle.tail face-of from :nth 2 off")

(word fillet-of
  :inputs [(dressed solid)]
  :outputs [(faces faces)]
  :op select-dressed
  :binds fillet-of
  :gloss "the faces a fillet or a chamfer made: its rounds, or its bevels"
  :example "corners fillet-of")

(word floor-of
  :inputs [(cut solid)]
  :outputs [(faces faces)]
  :op select-floor
  :binds floor-of
  :gloss "the floor of a blind pocket or hole: the face at its depth, looking back out of it"
  :example "keyed floor-of")

(word cylinders
  :inputs [(faces faces)]
  :outputs [(faces faces)]
  :op select-cylinders
  :binds cylinders
  :gloss "of the faces, the cylinders: a bore's wall, a spigot's, a flange's rim"
  :example "cap faces-of cylinders largest")

(word planes
  :inputs [(faces faces)]
  :outputs [(faces faces)]
  :op select-planes
  :binds planes
  :gloss "of the faces, the planes: a seat, an end, a shoulder"
  :example "cap faces-of planes largest")

(word of-diameter
  :inputs [(faces faces) (d diameter)]
  :outputs [(faces faces)]
  :op select-of-diameter
  :binds of-diameter
  :gloss "of the faces, the cylinders of the diameter given"
  :example "cap faces-of Ø40 mm of-diameter")

(word adopt
  :inputs [(faces faces)]
  :outputs [(faces faces)]
  :labels true
  :optional [(density density)]
  :op adopt
  :binds adopt
  :gloss "name faces of an imported solid by :as, in the import's scope (`cap.od`): what the selectors before it found, found again by them whenever the file changes, Resolved or Lost by name; an import has no history to state its material, so the body's :density (kg/m3) is given here"
  :example "cap faces-of Ø40 mm of-diameter adopt :as od :density 7850 kg/m3")

(word union
  :inputs [(faces faces) (more faces)]
  :outputs [(faces faces)]
  :op select-union
  :binds union
  :gloss "two sets of faces as one: a seat of several faces, one site"
  :example "left-foot top-of right-foot top-of union")
