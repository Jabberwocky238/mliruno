use super::*;

/// It performs scaled mma computation
#[mlir::op(
    "xegpu.dpas_mx",
    format = "$a `,` $b (`,` $acc^)? (`scale_a` `=` $scale_a^)? (`scale_b` `=` $scale_b^)? attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, NoMemoryEffect, DpasMx(a, b, acc, scale_a, scale_b, layout_a, layout_b, layout_cd, layout_a_scale, layout_b_scale, result))
)]
pub struct DpasMxOp {
    pub a: ValueId,
    pub b: ValueId,
    pub acc: Option<ValueId>,
    pub scale_a: Option<ValueId>,
    pub scale_b: Option<ValueId>,
    pub layout_a: Option<Attribute<'static>>,
    pub layout_b: Option<Attribute<'static>>,
    pub layout_cd: Option<Attribute<'static>>,
    pub layout_a_scale: Option<Attribute<'static>>,
    pub layout_b_scale: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
