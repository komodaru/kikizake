#!/bin/bash
# Builds the checker of recorded answers against SibylFS, a formal specification of POSIX file
# systems written in Lem (README.md). Nothing of SibylFS or Lem is kept here: both are read from
# checkouts, whose revisions are checked.
#
#   mac/sibylfs/build.sh <sibylfs_src checkout> <lem checkout, built> <out dir>
#
# Needs OCaml with ocamlfind, cppo, num and sexplib.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
spec=$(cd "$1" && pwd)
lem=$(cd "$2" && pwd)
mkdir -p "$3"
cd "$3"
at() {
  local got
  got=$(git -C "$1" rev-parse --short=7 HEAD)
  [ "$got" = "$2" ] || { echo "$1 is at $got, not $2" >&2; exit 1; }
}
at "$spec" 30675bc
at "$lem" 3802cb0

src=$spec/fs_spec/src
for f in t_fs_spec t_dir_heap; do cppo -D aspect_perms "$src/$f.lem_cppo" -o "$f.lem"; done
cp "$src"/t_fs_prelude.lem "$src"/t_list_array.lem "$src"/lem_support.ml{,i} .
"$lem/lem" -wl ign -ocaml -lib "$lem/library" t_list_array.lem t_fs_prelude.lem t_fs_spec.lem t_dir_heap.lem

# OCaml 4.14 takes an operator's definition in parentheses only, and refuses a module's name
# inside the module itself
ops='(>>=|<\|\|\|>|\|\|\|)'
sed -i -E "s/let $ops :/let (\1) :/; s/([A-Za-z_]+)\.$ops/\1.(\2)/g" t_*.ml
python3 "$here/own_names.py" t_*.ml
# (the derived converters are not used, and strings are made at once: they do not change since)
sed -E 's/ with sexp$//' "$src/abstract_string.mli" > abstract_string.mli
sed -E 's/^type t = string with sexp$/type t = string/
/^let implode l =$/,/^  imp 0 l$/c\let implode l = String.init (List.length l) (List.nth l)' "$src/abstract_string.ml" > abstract_string.ml

lib=$lem/ocaml-lib/_build_num
cp "$here/check.ml" .
units=(abstract_string lem_support t_list_array t_fs_prelude t_fs_spec t_dir_heap check)
for f in "${units[@]}"; do
  if [ -f "$f.mli" ]; then ocamlfind ocamlopt -w -a -package num,sexplib -I "$lib" -c "$f.mli"; fi
  ocamlfind ocamlopt -w -a -package num,sexplib -I "$lib" -c "$f.ml"
done
ocamlfind ocamlopt -w -a -package num,sexplib -linkpkg -I "$lib" extract.cmxa "${units[@]/%/.cmx}" -o check
