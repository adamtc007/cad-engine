; The datum pack (layer 3: datum axes and planes): its words, each an atom of kind `word`.
; The slots are as `pack.rs` says; the pack is the word's domain.

(word axis-through
  :inputs [(point point2)]
  :outputs [(axis axis)]
  :labels true
  :op datum-axis
  :binds axis-through
  :gloss "a datum axis through the point, along the normal of its plane"
  :example "60 mm 40 mm at axis-through :as spindle")

(word plane-at
  :inputs [(face faces) (offset length)]
  :outputs [(plane plane)]
  :labels true
  :op datum-plane
  :binds plane-at
  :gloss "a datum plane offset from one planar face along its normal"
  :example "block top-of 10 mm plane-at :as above")

(word mid-plane
  :inputs [(face faces) (other faces)]
  :outputs [(plane plane)]
  :labels true
  :op datum-mid-plane
  :binds mid-plane
  :gloss "a datum plane midway between two parallel planar faces"
  :example "block front-of block back-of mid-plane :as centre-plane")
