use super::*;

/// Tcgen05 copy operation
#[mlir::op(
    "nvvm.tcgen05.cp",
    format = "$taddr`,` $smem_desc attr-dict",
    traits(LLVM_PointerInAddressSpace<6>(taddr), I64(smem_desc), Tcgen05Cp(shape, multicast))
)]
pub struct Tcgen05CpOp {
    #[attr(dialect = "nvvm.tcgen05_cp_shape")]
    pub shape: Attribute<'static>,
    #[attr(dialect = "nvvm.cta_group", default = "<CTA_1>")]
    pub group: Option<Attribute<'static>>,
    #[attr(dialect = "nvvm.tcgen05_cp_multicast", default = "<NONE>")]
    pub multicast: Option<Attribute<'static>>,
    #[name = "srcFormat"]
    #[attr(dialect = "nvvm.tcgen05_cp_src_fmt")]
    pub src_format: Option<Attribute<'static>>,
    pub taddr: ValueId,
    #[dtype(is = i64)]
    pub smem_desc: ValueId,
}
