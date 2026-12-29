use super::*;

/// `vphsubwd`（寄存器、内存）
#[mlir::op(
    "x86.vphsubwd_rm",
    asmfmt = "vphsubwd $dst:xmm1, $addr:m128",
    mcfmt = "XOP.128.09.W0 E2 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VphsubwdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
