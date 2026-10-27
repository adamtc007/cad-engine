; The library pack (the lexicon's own layer: words defined in files of their own and brought into a design's scope): its words, each an atom of kind `word`.
; The slots are as `pack.rs` says; the pack is the word's domain.

(word library
  :inputs []
  :outputs []
  :file true
  :op library
  :gloss "the definitions in the file named, relative to this one, in scope by their names from here on: served under the file's name, each checked where it is used; the file holds definitions only, and its content is hashed as a part's is"
  :example "library \"shop.cad\"")

(word let
  :inputs []
  :outputs []
  :op let
  ; ruled 2026-10-27 on cad-core-024 OQ1 (T7.0): the brief's figures in one place; no arithmetic (a derived figure is its own let, marked ;; derived)
  :gloss "a named value of a library file, a name and one literal on its line: wherever the name is written after the library is brought in, in any file that brings it in, it stands as that literal, positional or named; a figure written once, and a changed let moves every fact that read it"
  :example "let centre-height 150 mm")
