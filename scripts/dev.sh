#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")/.."

case ${1-} in
    test|run|build)
        command_name=$1
        shift
        exec cargo "$command_name" --locked "$@"
        ;;
    web|package|test-web)
        if [[ -z ${PYTHON-} ]]; then
            for interpreter in python3 python3.12 python3.13 python3.14 python3.15 python3.11; do
                if "$interpreter" -c 'import tomllib' 2>/dev/null; then
                    PYTHON=$interpreter
                    break
                fi
            done
        fi
        exec "${PYTHON:?Set PYTHON to Python 3.11 or newer}" scripts/bundle.py "$@"
        ;;
    *)
        echo 'Usage: ./scripts/dev.sh test|run|build [cargo options] | web | test-web [--serve] | package [TARGET ...]' >&2
        exit 2
        ;;
esac
