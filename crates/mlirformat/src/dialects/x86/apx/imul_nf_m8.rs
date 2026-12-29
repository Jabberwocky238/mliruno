use super::*;

/// `imul`（内存）
#[mlir::op(
    "x86.imul_nf_m8",
    asmfmt = "{nf} imul $addr:m8",
    mcfmt = "EVEX.128.MAP4.W0.NF F6 /5(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ImulNfM8 {
    pub al: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub al_out: Gpr,
    #[dtype]
    pub ax_out: Gpr,
}
