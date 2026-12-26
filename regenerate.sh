#!/bin/sh
# Builds the command on Prometheus, generates everything there, brings it back.
here=$(cd "$(dirname "$0")" && pwd)
"$here/try.sh" "cargo build -q -p ethos && nice ./generate.sh \$CARGO_TARGET_DIR/debug/ethos" &&
rsync -a prometheus.goldragon.criome:night-68b5f8/ethos/protos/src/ "$here/protos/src/" &&
rsync -a prometheus.goldragon.criome:night-68b5f8/ethos/ethos/src/ "$here/ethos/src/" &&
rsync -a prometheus.goldragon.criome:night-68b5f8/ethos/examples/src/ "$here/examples/src/" &&
rsync -a prometheus.goldragon.criome:night-68b5f8/ethos/contracts/src/ "$here/contracts/src/"
