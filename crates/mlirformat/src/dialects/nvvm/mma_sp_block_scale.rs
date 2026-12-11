use super::*;

/// cooperative sparse matrix-multiply and accumulate with block scaling
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）
#[mlir::op(
    "nvvm.mma.sp.block_scale",
    generic_only,
    traits(AttrSizedOperandSegments)
)]
pub struct MmaSpBlockScaleOp {
    #[attr(dialect = "nvvm.shape")]
    pub shape: Attribute<'static>,
    #[name = "multiplicandAPtxType"]
    #[attr(dialect = "nvvm.mma_type")]
    pub multiplicand_a_ptx_type: Option<Attribute<'static>>,
    #[name = "multiplicandBPtxType"]
    #[attr(dialect = "nvvm.mma_type")]
    pub multiplicand_b_ptx_type: Option<Attribute<'static>>,
    #[name = "scaleVecSize"]
    #[attr(dialect = "nvvm.scale_vec_size")]
    pub scale_vec_size: Attribute<'static>,
    #[name = "blockScaleFormat"]
    #[attr(dialect = "nvvm.block_scale_format")]
    pub block_scale_format: Attribute<'static>,
    #[attr(dialect = "nvvm.block_scale_kind")]
    pub kind: Attribute<'static>,
    #[name = "orderedMetadata"]
    pub ordered_metadata: bool,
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
    #[name = "scaleAData"]
    #[dtype(is = i32)]
    pub scale_a_data: ValueId,
    #[name = "byteIdA"]
    #[dtype(is = i16)]
    pub byte_id_a: ValueId,
    #[name = "threadIdA"]
    #[dtype(is = i16)]
    pub thread_id_a: ValueId,
    #[name = "scaleBData"]
    #[dtype(is = i32)]
    pub scale_b_data: ValueId,
    #[name = "byteIdB"]
    #[dtype(is = i16)]
    pub byte_id_b: ValueId,
    #[name = "threadIdB"]
    #[dtype(is = i16)]
    pub thread_id_b: ValueId,
    pub res: Type<'static>,
}
