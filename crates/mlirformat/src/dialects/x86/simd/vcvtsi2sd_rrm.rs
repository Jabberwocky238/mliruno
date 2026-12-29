use super::*;

/// `vcvtsi2sd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vcvtsi2sd_rrm",
    asmfmt = "vcvtsi2sd $dst:xmm1, $src1:xmm2, $addr:m32 \
        | vcvtsi2sd $dst:xmm1, $src1:xmm2, $addr:m64 \
        | vcvtsi2sd $dst:xmm1, $src1:xmm2, $addr:m32 \
        | vcvtsi2sd $dst:xmm1, $src1:xmm2, $addr:m64",
    mcfmt = "VEX.LIG.F2.0F.W0(src1) 2A /r(dst, addr) \
        | VEX.LIG.F2.0F.W1(src1) 2A /r(dst, addr) \
        | EVEX.LIG.F2.0F.W0(src1) 2A /r(dst, addr) \
        | EVEX.LIG.F2.0F.W1(src1) 2A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtsi2sdRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
