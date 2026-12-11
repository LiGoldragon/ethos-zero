#!/bin/sh
# Prove the two compiler modules remain byte-identical to the published 39
# generator.  The caller supplies the pinned 39 package as $package and the
# normal ethos-zero limits configuration as $configuration.
set -eu

export XDG_CONFIG_HOME="${configuration:?configuration is required}"
root=${root:-${PWD}}
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT HUP INT TERM

for name in error ethos-zero; do
    source="$root/$name.ethos"
    directory="$scratch/$name"
    mkdir -p "$directory"
    status=0
    reply=$("$package/bin/ethos-zero" \
        "Generate.{ [ «$source» ] «$directory» }" 2>&1) || status=$?
    case "$status:$reply" in
        0:Generated.*) ;;
        *)
            echo "$name (exit $status): $reply" >&2
            exit 1
            ;;
    esac
    target="$directory/$name.rs"
    committed="$root/src/$name.rs"
    cmp -s "$target" "$committed" || {
        echo "$committed is not fresh against the pinned Ethos Zero 39 binary" >&2
        diff -u "$committed" "$target" >&2 || true
        exit 1
    }
done
touch "${out:?out is required}"
