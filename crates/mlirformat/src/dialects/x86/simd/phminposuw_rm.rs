use super::*;

/// `phminposuw`（寄存器、内存）
#[mlir::op(
    "x86.phminposuw_rm",
    asmfmt = "phminposuw $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 41 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PhminposuwRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
