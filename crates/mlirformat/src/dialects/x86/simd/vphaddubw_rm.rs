use super::*;

/// `vphaddubw`（寄存器、内存）
#[mlir::op(
    "x86.vphaddubw_rm",
    asmfmt = "vphaddubw $dst:xmm1, $addr:m128",
    mcfmt = "XOP.128.09.W0 D1 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VphaddubwRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
