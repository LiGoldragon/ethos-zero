#!/bin/sh
# Carries this tree to Prometheus and runs a command in it there.
here=$(cd "$(dirname "$0")" && pwd)
rsync -a --delete --exclude target --exclude .git "$here/" prometheus.goldragon.criome:night-6249d0/ethos-second/ &&
ssh prometheus.goldragon.criome "cd ~/night-6249d0/ethos-second && export CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=$HOME/night-6249d0/target && nice $*"
