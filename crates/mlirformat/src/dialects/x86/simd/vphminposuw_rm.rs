use super::*;

/// `vphminposuw`（寄存器、内存）
#[mlir::op(
    "x86.vphminposuw_rm",
    asmfmt = "vphminposuw $dst:xmm1, $addr:m128",
    mcfmt = "VEX.128.66.0F38.WIG 41 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VphminposuwRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
