#!/bin/bash
cd "$(dirname "$(readlink -f "$0")")"; export PYTHONDONTWRITEBYTECODE=1; exec nice -n 0 "${PYTHON:-python3}" -I -B "$@"
