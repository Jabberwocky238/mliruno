use super::*;

/// cooperative sparse matrix-multiply and accumulate
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）
#[mlir::op(
    "nvvm.mma.sp.sync",
    generic_only,
    traits(AttrSizedOperandSegments)
)]
pub struct MmaSpOp {
    #[attr(dialect = "nvvm.shape")]
    pub shape: Attribute<'static>,
    #[name = "intOverflowBehavior"]
    #[attr(dialect = "nvvm.mma_int_overflow")]
    pub int_overflow_behavior: Option<Attribute<'static>>,
    #[name = "multiplicandAPtxType"]
    #[attr(dialect = "nvvm.mma_type")]
    pub multiplicand_a_ptx_type: Option<Attribute<'static>>,
    #[name = "multiplicandBPtxType"]
    #[attr(dialect = "nvvm.mma_type")]
    pub multiplicand_b_ptx_type: Option<Attribute<'static>>,
    #[name = "orderedMetadata"]
    pub ordered_metadata: bool,
    #[attr(dialect = "nvvm.mma_kind")]
    pub kind: Option<Attribute<'static>>,
    #[name = "operandA"]
    pub operand_a: Vec<ValueId>,
    #[name = "operandB"]
    pub operand_b: Vec<ValueId>,
    #[name = "operandC"]
    pub operand_c: Vec<ValueId>,
    #[name = "sparseMetadata"]
    #[dtype(is = i32)]
    pub sparse_metadata: ValueId,
    #[name = "sparsitySelector"]
    #[dtype(is = i32)]
    pub sparsity_selector: ValueId,
    pub res: Type<'static>,
}
