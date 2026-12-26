#!/bin/sh
# Writes the Rust of the language itself and of the examples, with the command
# whose path is given. Run at the root of the tree.
set -e
generate() {
    "$ethos" "Generate.{ { ethos/language/prelude.datom $1 $2 $3 } $4/$3.rs }"
}
ethos=$1
generate ethos.datom main problem protos/src
for module in command prelude registry runtime structure syntax; do
    generate ethos.datom main "$module" ethos/src
done
for module in alarm bell call clock codon herdr job kinds lock memory number shape sink tree week; do
    generate examples/ethos.datom main "$module" examples/src
done
for module in alarm clock; do
    generate examples/ethos.datom redesign "$module" examples/src/redesign
done
for module in listener listener_meta maker maker_meta maker_translator nexus ordinary translator; do
    generate contracts/ethos.datom main "$module" contracts/src
done
