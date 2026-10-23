; The library pack (the lexicon's own layer: words defined in files of their own and brought into a design's scope): its words, each an atom of kind `word`.
; The slots are as `pack.rs` says; the pack is the word's domain.

(word library
  :inputs []
  :outputs []
  :file true
  :op library
  :gloss "the definitions in the file named, relative to this one, in scope by their names from here on: served under the file's name, each checked where it is used; the file holds definitions only, and its content is hashed as a part's is"
  :example "library \"shop.cad\"")
