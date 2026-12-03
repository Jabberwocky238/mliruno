#!/bin/sh
# mlirformat has its own version, not the workspace's: mlirformat, mlirformat-macros, and the
# mlirformat-macros dependency of mlirformat (pinned `=`) share it. With an argument (a release
# tag, `v<version>` or `mlirformat-v<version>`), it must match too.
set -eu
cd "$(dirname "$0")/.."
version_of() { sed -n 's/^version = "\(.*\)"/\1/p' "$1" | head -1; }
main=$(version_of Cargo.toml)
macros=$(version_of macros/Cargo.toml)
dependency=$(sed -n 's/^mlirformat-macros = .*version = "=\{0,1\}\([^"]*\)".*/\1/p' Cargo.toml)
status=0
check() {
    if [ "$2" != "$main" ]; then
        echo "error: $1 is $2, mlirformat is $main" >&2
        status=1
    fi
}
check "mlirformat-macros" "$macros"
check "the mlirformat-macros dependency" "$dependency"
if [ $# -gt 0 ]; then
    tag=${1#mlirformat-}
    check "the tag" "${tag#v}"
fi
[ $status -eq 0 ] && echo "versions: $main"
exit $status
