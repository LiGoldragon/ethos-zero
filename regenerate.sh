#!/bin/sh
# Builds the command on Prometheus, generates everything there, brings it back.
here=$(cd "$(dirname "$0")" && pwd)
there=prometheus.goldragon.criome:${here#"$HOME"/}
"$here/try.sh" "cargo build -q -p ethos && nice ./generate.sh \$CARGO_TARGET_DIR/debug/ethos" || exit
for crate in protos ethos examples contracts; do
    rsync -a "$there/$crate/src/" "$here/$crate/src/"
done
