use super::*;

#[mlir::op(
    "llvm.inttoptr",
    format = "$arg (`dereferenceable` `` $dereferenceable^)? attr-dict `:` type($arg) `to` type($res)",
    traits(Pure, LLVM_ScalarOrVectorOf<AnySignlessInteger>(arg), LLVM_ScalarOrVectorOf<LLVM_AnyPointer>(res))
)]
pub struct IntToPtrOp {
    pub arg: ValueId,
    pub dereferenceable: Option<Dereferenceable>,
    pub res: Ty,
}
