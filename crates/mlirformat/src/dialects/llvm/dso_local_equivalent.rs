use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.dso_local_equivalent",
    format = "$function_name attr-dict `:` qualified(type($res))",
    traits(Pure, ConstantLike, LLVM_AnyPointer(res))
)]
pub struct DSOLocalEquivalentOp {
    pub function_name: Attr,
    pub res: Ty,
}
