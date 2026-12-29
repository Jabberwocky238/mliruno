use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.masked.load",
    format = "$data `,` $mask (`,` $pass_thru^)? attr-dict `:` functional-type($data $mask $pass_thru, $res)",
    traits(LLVM_AnyPointer(data), LLVM_VectorOf<I1>(mask), LLVM_AnyVector(pass_thru), LLVM_AnyVector(res), I32Attr(alignment))
)]
pub struct MaskedLoadOp {
    pub data: ValueId,
    pub mask: ValueId,
    pub pass_thru: Vec<ValueId>,
    #[attr(int = "i32")]
    pub alignment: Attr,
    pub nontemporal: bool,
    pub res: Ty,
}
