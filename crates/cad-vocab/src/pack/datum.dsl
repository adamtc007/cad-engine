; The datum pack (layer 3: datum axes and planes): its words, each an atom of kind `word`.
; The slots are as `pack.rs` says; the pack is the word's domain.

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
