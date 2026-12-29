use super::*;

/// `imul`（内存）
#[mlir::op(
    "x86.imul_nf_m16",
    asmfmt = "{nf} imul $addr:m16",
    mcfmt = "EVEX.128.66.MAP4.W0.NF F7 /5(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ImulNfM16 {
    pub ax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub dx_out: Gpr,
}
