#!/bin/bash
# bouw-python (keystone), altijd nice en -I
cd "$(dirname "$(readlink -f "$0")")"; exec nice -n 0 "${PYTHON:-python3}" -I -B "$@"
