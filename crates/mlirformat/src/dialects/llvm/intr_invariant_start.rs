use super::*;

#[mlir::op(
    "llvm.intr.invariant.start",
    format = "$size `,` $ptr attr-dict `:` qualified(type($ptr))"
)]
pub struct InvariantStartOp {
    pub ptr: ValueId,
    #[attr(int = "i64")]
    pub size: Attribute<'static>,
    #[dtype(is = "!llvm.ptr")]
    pub res: Type<'static>,
}
