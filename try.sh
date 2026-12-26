#!/bin/sh
# Carries this tree to the same place on Prometheus, and runs a command in it there.
here=$(cd "$(dirname "$0")" && pwd)
there=${here#"$HOME"/}
rsync -a --delete --exclude target --exclude .git "$here/" "prometheus.goldragon.criome:$there/" &&
ssh prometheus.goldragon.criome "cd $there && export CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=\$HOME/$there-target && nice $*"
