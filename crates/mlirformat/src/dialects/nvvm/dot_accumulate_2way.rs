use super::*;

/// Two-way 16-bit to 8-bit dot product-accumulate instruction
#[mlir::op(
    "nvvm.dot.accumulate.2way",
    format = "$a $a_type `,` $b $b_type `,` $c attr-dict `:` type($a) `,` type($b)",
    traits(BoolAttr(b_hi), VectorOfLengthAndType<2, I16>(a), VectorOfLengthAndType<4, I8>(b), I32(c, res))
)]
pub struct DotAccumulate2WayOp {
    pub a: ValueId,
    #[attr(dialect = "nvvm.dot_accumulate_type")]
    pub a_type: Attribute<'static>,
    pub b: ValueId,
    #[attr(dialect = "nvvm.dot_accumulate_type")]
    pub b_type: Attribute<'static>,
    #[dtype(is = i32)]
    pub c: ValueId,
    pub b_hi: Attribute<'static>,
    #[dtype(is = i32)]
    pub res: Type<'static>,
}
