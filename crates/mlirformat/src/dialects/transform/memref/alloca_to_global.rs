use super::*;

#[mlir::op(
    "transform.memref.alloca_to_global",
    format = "$alloca attr-dict `:` functional-type(operands, results)",
    results(get_global, global)
)]
pub struct MemRefAllocaToGlobalOp {
    #[slot(alloca_ty)]
    pub alloca: ValueId,
    pub alloca_ty: Type<'static>,
    #[dtype(name = "getGlobal")]
    pub get_global: Type<'static>,
    pub global: Type<'static>,
}
