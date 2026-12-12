use super::*;

/// Verbatim operation
#[mlir::op(
    "emitc.verbatim",
    format = "$value (`args` $fmtArgs^ `:` type($fmtArgs))? attr-dict"
)]
pub struct VerbatimOp {
    pub value: String,
    #[name = "fmtArgs"]
    pub fmt_args: Vec<ValueId>,
}
