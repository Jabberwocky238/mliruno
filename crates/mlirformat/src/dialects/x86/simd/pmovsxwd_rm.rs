use super::*;

/// `pmovsxwd`（寄存器、内存）
#[mlir::op(
    "x86.pmovsxwd_rm",
    asmfmt = "pmovsxwd $dst:xmm1, $addr:m64",
    mcfmt = "66 0F 38 23 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmovsxwdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
