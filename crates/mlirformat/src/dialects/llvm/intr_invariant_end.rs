use super::*;

#[mlir::op(
    "llvm.intr.invariant.end",
    format = "$start `,` $size `,` $ptr attr-dict `:` qualified(type($ptr))"
)]
pub struct InvariantEndOp {
    #[dtype(is = "!llvm.ptr")]
    pub start: ValueId,
    pub ptr: ValueId,
    #[attr(int = "i64")]
    pub size: Attribute<'static>,
}
