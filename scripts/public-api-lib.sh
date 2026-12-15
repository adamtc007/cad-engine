# Shared by check-public-api-ratchet.sh and update-public-api-baselines.sh (AGENTS rule 14).
# Sourced, not run.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

die() { printf 'public-api: %s\n' "$1" >&2; exit 1; }

needs_tools() {
  command -v cargo-public-api >/dev/null ||
    die "cargo-public-api is not installed (cargo install cargo-public-api --locked --version 0.52.0)"
  rustup run nightly rustc --version >/dev/null 2>&1 ||
    die "cargo public-api needs a nightly toolchain (rustup toolchain install nightly)"
}

crates() { for d in "$ROOT"/crates/*/; do basename "$d"; done; }

# The surface of one crate as others see it: default features (so the
# test-fixtures feature is not surface), blanket and auto-trait impls left out
# (-ss), and the StructuralPartialEq marker every derived PartialEq brings.
surface() {
  cargo public-api --manifest-path "$ROOT/crates/$1/Cargo.toml" -ss 2>/dev/null |
    grep -v '^impl core::marker::StructuralPartialEq for '
}

# Hand-written functions in a surface on stdin: free functions and inherent
# methods. A method listed under `impl Trait for T` is the trait's (derived,
# or written to its contract), so it is not counted.
hand_written_fns() {
  awk '
    # generic arguments out, innermost first, so `Key<K>` and `Oracle<'"'"'a>` compare as their paths
    function bare(x) { while (match(x, /<[^<>]*>/)) x = substr(x, 1, RSTART - 1) substr(x, RSTART + RLENGTH); return x }
    /^impl/ {
      head = $0; sub(/ where .*/, "", head)
      in_trait = (head ~ / for /)
      target = head; sub(/.* for /, "", target); target = bare(target)
      next
    }
    # an associated type or const of the trait impl being read (`pub type T::Fact = …`,
    # `pub const T::WORDS: …`) does not end it; any other item does
    /^pub type / {
      t = $0; sub(/^pub type /, "", t); sub(/[ <=].*/, "", t); towner = t; sub(/::[^:]*$/, "", towner)
      if (in_trait && towner == target) next
    }
    /^pub const [^ (]*::[^ ]*: / {
      t = $0; sub(/^pub const /, "", t); sub(/: .*/, "", t); towner = bare(t); sub(/::[^:]*$/, "", towner)
      if (in_trait && towner == target) next
    }
    /^pub (struct|enum|mod|type|trait|const|static|use) / { in_trait = 0 }
    /^pub (const )?(async )?(unsafe )?fn / {
      path = $0; sub(/^pub (const )?(async )?(unsafe )?fn /, "", path); path = bare(path); sub(/\(.*/, "", path)
      owner = path; sub(/::[^:]*$/, "", owner)
      if (!(in_trait && owner == target)) n++
    }
    END { print n + 0 }'
}

# Names directly under api: the types, functions, constants and modules re-exported.
api_names() {
  awk '
    /^pub (struct|enum|fn|const|static|type|trait|mod|union) / {
      p = $3; sub(/[<(].*$/, "", p); sub(/:$/, "", p)
      if (split(p, seg, "::") == 3 && seg[2] == "api") n++
    }
    END { print n + 0 }'
}

# Public fields of structs (not of enum variants).
pub_fields() {
  awk '
    /^pub struct / { s = $3; sub(/[<(].*/, "", s); structs[s] = 1; next }
    /^pub [a-z_0-9]+::/ {
      p = $2; sub(/:$/, "", p)
      if ($0 !~ /^pub [^ ]+: /) next
      owner = p; sub(/::[^:]*$/, "", owner)
      if (owner in structs) n++
    }
    END { print n + 0 }'
}

budget_of() { awk -v c="$1" '$1 == c { print $2 }' "$ROOT/public-api/budgets.txt"; }
