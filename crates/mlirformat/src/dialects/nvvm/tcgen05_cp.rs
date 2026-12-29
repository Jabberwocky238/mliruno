use super::*;

/// Tcgen05 copy operation
#[mlir::op(
    "nvvm.tcgen05.cp",
    format = "$taddr`,` $smem_desc attr-dict",
    traits(LLVM_PointerInAddressSpace<6>(taddr), I64(smem_desc), Tcgen05Cp(shape, multicast))
)]
pub struct Tcgen05CpOp {
    pub shape: Tcgen05CpShape,
    #[attr(default = "cta_1")]
    pub group: Option<CTAGroupKind>,
    #[attr(default = "none")]
    pub multicast: Option<Tcgen05CpMulticast>,
    #[name = "srcFormat"]
    pub src_format: Option<Tcgen05CpSrcFormat>,
    pub taddr: ValueId,
    #[dtype(is = i64)]
    pub smem_desc: ValueId,
}
