use super::*;

/// Subgroup matrix multiply-add with MxN shape and MX scaling
#[mlir::op(
    "xevm.mma_mx",
    format = "$a `,` $b `,` $scale_a `,` $scale_b (`,` $c^)? ` ` `{` `shape` `=` $shape `,` `types` `=` $types `}` attr-dict `:` functional-type(operands, results)",
    traits(AnyTypeOf<XeVM_MatrixElemVector>(a), AnyTypeOf<XeVM_MatrixElemVector>(b), AnyTypeOf<XeVM_ScaleOperand>(scale_a), AnyTypeOf<XeVM_ScaleOperand>(scale_b), AnyTypeOf<XeVM_MatrixElemVector>(c), AnyTypeOf<XeVM_MatrixElemVector>(d), Mma(c, d))
)]
pub struct MMAMxOp {
    pub a: ValueId,
    pub b: ValueId,
    pub scale_a: ValueId,
    pub scale_b: ValueId,
    pub c: Option<ValueId>,
    #[attr(dialect = "xevm.mma_shape")]
    pub shape: Attribute<'static>,
    #[attr(dialect = "xevm.mma_types")]
    pub types: Attribute<'static>,
    pub d: Type<'static>,
}
