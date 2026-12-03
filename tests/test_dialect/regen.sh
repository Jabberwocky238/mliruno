#!/bin/sh
# Regenerates MLIR's `test` dialect (mlir/test/lib/Dialect/Test of llvm-project 23.1.5) into
# tests/test_dialect/test.gen.rs. A dialect for tests alone: it lives here, never in a crate's src.
#   tests/test_dialect/regen.sh
# td/Test holds the upstream Test*.td unchanged; td/mlir the two upstream files they include that
# mlirformat's own td/ (cut down to its dialects) has not. The rest of `mlir/...` is mlirformat's td/.
set -e
cd "$(dirname "$0")/../.."
cargo build -q --release -p mlirformat --features tblgen --bin mlirformat
MLIRFORMAT=$(cargo metadata -q --no-deps --format-version 1 | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')/release/mlirformat
D=tests/test_dialect
HAND=
[ -f $D/test_ops.rs ] && HAND="--hand $D/test_ops.rs"
# the directives of C++ the plugin registers (lib.rs)
HAND="$HAND --directive CustomOptionalOperand --directive DummyRegionRef --directive OptionalCustomParser --directive UsingPropertyInCustom --directive IntProperty --directive SumProperty"
# TestOps.td and TestOpsSyntax.td each define the dialect's base classes, so one TableGen run
# cannot read both: each is generated on its own and the parts merged.
PARTS=$(mktemp -d)
for f in TestOps TestOpsSyntax; do
    mkdir -p "$PARTS/$f"
    # shellcheck disable=SC2086
    "$MLIRFORMAT" tblgen --dialect test -I crates/mlirformat/td -I $D/td -I $D/td/Test -o "$PARTS/$f" $HAND $D/td/Test/$f.td
done
python3 crates/mlirformat/scripts/merge_dialect.py --dialect test -o $D/test.gen.rs --prefix TestOpsSyntax=Syntax "$PARTS"/TestOps/test.gen.rs "$PARTS"/TestOpsSyntax/test.gen.rs
rm -rf "$PARTS"
