use super::*;

/// `cvttpd2dq`（寄存器、内存）
#[mlir::op(
    "x86.cvttpd2dq_rm",
    asmfmt = "cvttpd2dq $dst:xmm1, $addr:m128",
    mcfmt = "66 0F E6 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvttpd2dqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
