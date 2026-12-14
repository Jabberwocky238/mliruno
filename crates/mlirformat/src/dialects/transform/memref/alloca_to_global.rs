use super::*;

#[mlir::op(
    "transform.memref.alloca_to_global",
    format = "$alloca attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(get_global), TransformHandleTypeInterface(global))
)]
pub struct MemRefAllocaToGlobalOp {
    pub alloca: ValueId,
    #[name = "getGlobal"]
    pub get_global: Type<'static>,
    pub global: Type<'static>,
}
