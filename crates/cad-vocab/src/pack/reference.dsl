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
  :outputs [(faces faces)]
  :op select-faces-of
  :binds faces-of
  :gloss "the faces a feature swept from an element of its sketch, or from each of a set a repeat made"
  :example "shell.lobe faces-of")
