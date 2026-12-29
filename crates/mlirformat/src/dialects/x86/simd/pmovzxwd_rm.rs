use super::*;

/// `pmovzxwd`（寄存器、内存）
#[mlir::op(
    "x86.pmovzxwd_rm",
    asmfmt = "pmovzxwd $dst:xmm1, $addr:m64",
    mcfmt = "66 0F 38 33 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmovzxwdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
