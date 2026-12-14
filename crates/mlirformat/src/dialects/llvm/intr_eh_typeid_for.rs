use super::*;

#[mlir::op(
    "llvm.intr.eh.typeid.for",
    format = "$type_info attr-dict `:` functional-type($type_info, $res)",
    traits(LLVM_AnyPointer(type_info), LLVM_Type(res))
)]
pub struct EhTypeidForOp {
    pub type_info: ValueId,
    pub res: Type<'static>,
}
