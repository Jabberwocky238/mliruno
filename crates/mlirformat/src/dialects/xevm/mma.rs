use super::*;

/// Subgroup matrix multiply-add
#[mlir::op(
    "xevm.mma",
    format = "$a `,` $b (`,` $c^)? ` ` `{` `shape` `=` $shape `,` `types` `=` $types `}` attr-dict `:` functional-type(operands, results)",
    traits(AnyTypeOf<XeVM_MatrixElemVector>(a), AnyTypeOf<XeVM_MatrixElemVector>(b), AnyTypeOf<XeVM_MatrixElemVector>(c), AnyTypeOf<XeVM_MatrixElemVector>(d), Mma(c, d))
)]
pub struct MMAOp {
    pub a: ValueId,
    pub b: ValueId,
    pub c: Option<ValueId>,
    #[attr(dialect = "xevm.mma_shape")]
    pub shape: Attribute<'static>,
    #[attr(dialect = "xevm.mma_types")]
    pub types: Attribute<'static>,
    pub d: Type<'static>,
}
