use super::*;

/// `cvtpd2ps`（寄存器、内存）
#[mlir::op(
    "x86.cvtpd2ps_rm",
    asmfmt = "cvtpd2ps $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 5A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvtpd2psRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
