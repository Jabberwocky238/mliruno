use super::*;

/// Subgroup matrix multiply-add with MxN shape and MX scaling
#[mlir::op(
    "xevm.mma_mx",
    format = "$a `,` $b `,` $scale_a `,` $scale_b (`,` $c^)? ` ` `{` `shape` `=` $shape `,` `types` `=` $types `}` attr-dict `:` functional-type(operands, results)"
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
