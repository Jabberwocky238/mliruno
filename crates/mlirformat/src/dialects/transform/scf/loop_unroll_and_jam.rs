use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.loop.unroll_and_jam",
    format = "$target attr-dict `:` type($target)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), ConfinedAttr<I64Attr, IntPositive>(factor))
)]
pub struct LoopUnrollAndJamOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub factor: Attr,
}
