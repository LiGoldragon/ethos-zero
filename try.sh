#!/bin/sh
# Carries this tree to Prometheus, and runs a command in it there.
here=$(cd "$(dirname "$0")" && pwd)
rsync -a --delete --exclude target --exclude .git "$here/" prometheus.goldragon.criome:night-68b5f8/ethos/ &&
ssh prometheus.goldragon.criome "cd night-68b5f8/ethos && export CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=\$HOME/night-68b5f8/target && nice $*"
