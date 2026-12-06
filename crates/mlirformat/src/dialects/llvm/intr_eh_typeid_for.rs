use super::*;

#[mlir::op(
    "llvm.intr.eh.typeid.for",
    format = "$type_info attr-dict `:` functional-type($type_info, $res)"
)]
pub struct EhTypeidForOp {
    pub type_info: ValueId,
    pub res: Type<'static>,
}
