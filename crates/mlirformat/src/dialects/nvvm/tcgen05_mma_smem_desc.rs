use super::*;

/// Constructs a Shared Memory descriptor for MMA Operands A or B
#[mlir::op(
    "nvvm.tcgen05.mma_smem_desc",
    format = "`(` operands `)` attr-dict `:` `(` type(operands) `)` `->` type($res)"
)]
pub struct Tcgen05MmaSmemDescOp {
    #[name = "startAddr"]
    pub start_addr: ValueId,
    #[name = "leadingDimOffset"]
    pub leading_dim_offset: ValueId,
    #[name = "strideDimOffset"]
    pub stride_dim_offset: ValueId,
    #[name = "baseOffset"]
    pub base_offset: ValueId,
    #[name = "leadingDimMode"]
    pub leading_dim_mode: ValueId,
    #[name = "swizzleMode"]
    pub swizzle_mode: ValueId,
    pub res: Type<'static>,
}
