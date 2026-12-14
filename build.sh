#!/bin/sh
set -eu
cd "$(dirname "$0")"
docker buildx build --target artifact --output type=local,dest=dist .
test -s dist/Matrix.scr
printf 'Built %s/dist/Matrix.scr\n' "$PWD"
