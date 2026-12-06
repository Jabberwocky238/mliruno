use super::*;

#[mlir::op(
    "llvm.intr.eh.typeid.for",
    format = "$type_info attr-dict `:` functional-type($type_info, $res)",
    results(res)
)]
pub struct EhTypeidForOp {
    #[slot(type_info_ty)]
    pub type_info: ValueId,
    pub type_info_ty: Type<'static>,
    pub res: Type<'static>,
}
