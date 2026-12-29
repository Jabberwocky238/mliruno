use super::*;

/// `vphsubd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vphsubd_rrm",
    asmfmt = "vphsubd $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vphsubd $dst:ymm1, $src1:ymm2, $addr:m256",
    mcfmt = "VEX.128.66.0F38.WIG(src1) 06 /r(dst, addr) \
        | VEX.256.66.0F38.WIG(src1) 06 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VphsubdRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
