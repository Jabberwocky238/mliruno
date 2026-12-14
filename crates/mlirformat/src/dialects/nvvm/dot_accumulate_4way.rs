use super::*;

/// Four-way byte dot product-accumulate instruction
#[mlir::op(
    "nvvm.dot.accumulate.4way",
    format = "$a $a_type `,` $b $b_type `,` $c attr-dict `:` type($a) `,` type($b)",
    traits(VectorOfLengthAndType<4, I8>(a, b), I32(c, res))
)]
pub struct DotAccumulate4WayOp {
    pub a: ValueId,
    #[attr(dialect = "nvvm.dot_accumulate_type")]
    pub a_type: Attribute<'static>,
    pub b: ValueId,
    #[attr(dialect = "nvvm.dot_accumulate_type")]
    pub b_type: Attribute<'static>,
    #[dtype(is = i32)]
    pub c: ValueId,
    #[dtype(is = i32)]
    pub res: Type<'static>,
}
