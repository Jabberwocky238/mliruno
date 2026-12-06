use super::*;

#[mlir::op(
    "vector.scan",
    format = "$kind `,` $source `,` $initial_value attr-dict `:` type($source) `,` type($initial_value)",
    results(
        dest,
        accumulated_value
    ),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ScanOp {
    #[slot(dest)]
    pub source: ValueId,
    #[slot(accumulated_value)]
    pub initial_value: ValueId,
    #[attr(dialect = "vector.kind")]
    pub kind: Attribute<'static>,
    #[attr(int = "i64")]
    pub reduction_dim: Attribute<'static>,
    pub inclusive: Attribute<'static>,
    pub dest: Type<'static>,
    pub accumulated_value: Type<'static>,
}
