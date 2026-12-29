use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.memref.multibuffer",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(transformed), ConfinedAttr<I64Attr, IntPositive>(factor))
)]
pub struct MemRefMultiBufferOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub factor: Attr,
    pub skip_analysis: bool,
    pub transformed: Ty,
}
