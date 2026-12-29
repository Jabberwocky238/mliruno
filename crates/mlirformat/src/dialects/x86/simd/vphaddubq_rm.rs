use super::*;

/// `vphaddubq`（寄存器、内存）
#[mlir::op(
    "x86.vphaddubq_rm",
    asmfmt = "vphaddubq $dst:xmm1, $addr:m128",
    mcfmt = "XOP.128.09.W0 D3 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VphaddubqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
