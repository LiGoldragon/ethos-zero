# Compile three peers from the same declarations. A revision changes only
# Total's wire type; a rewrite changes only layout and adds a comment.
set -eu
export XDG_CONFIG_HOME="$configuration"
mkdir -p "$out/src"
cp "$suite/lib.rs" "$out/src/lib.rs"
for peer in baseline revision rewrite; do
  modules="$out/src/$peer"
  mkdir -p "$modules"
  roots=""
  for source in "$suite"/*.ethos; do
    name="$(basename "$source")"
    case "$peer:$name" in
      revision:signal.ethos) sed 's/Total\.Integer/Total.String/' "$source" ;;
      rewrite:*) printf '; Same declaration on one line.\n'; tr '\n' ' ' < "$source"; printf '\n' ;;
      *) cat "$source" ;;
    esac > "$modules/$name"
    roots="$roots «$modules/$name»"
  done
  status=0
  reply="$("$package/bin/ethos-zero" "Generate.{ [$roots ] «$modules» }" 2>&1)" || status=$?
  case "$status:$reply" in
    0:Generated.*) echo "$reply" ;;
    *) echo "$peer (exit $status): $reply" >&2; exit 1 ;;
  esac
done

# Compile the same pair of mutually naming types twice. The second generation
# changes only Beta's declaration; Marker, which neither names, stays. The
# pair shares a file: types that reach each other stand in one file, and
# across two files they are refused when read together (ethos-cycle 0.1.0).
for peer in baseline_cycle revision_cycle; do
  modules="$out/src/$peer"
  mkdir -p "$modules"
  roots=""
  for source in "$suite"/cycle/*.ethos; do
    name="$(basename "$source")"
    case "$peer:$name" in
      revision_cycle:alpha.ethos) sed 's/^    Missing }$/    Missing\n    Integer }/' "$source" ;;
      *) cat "$source" ;;
    esac > "$modules/$name"
    roots="$roots «$modules/$name»"
  done
  status=0
  reply="$("$package/bin/ethos-zero" "Generate.{ [$roots ] «$modules» }" 2>&1)" || status=$?
  case "$status:$reply" in
    0:Generated.*:crate:handwritten*Missing*) echo "$reply" ;;
    *) echo "$peer (exit $status): $reply" >&2; exit 1 ;;
  esac
done
