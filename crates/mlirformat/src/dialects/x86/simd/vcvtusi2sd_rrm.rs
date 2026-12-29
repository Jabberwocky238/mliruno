use super::*;

/// `vcvtusi2sd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vcvtusi2sd_rrm",
    asmfmt = "vcvtusi2sd $dst:xmm1, $src1:xmm2, $addr:m32 \
        | vcvtusi2sd $dst:xmm1, $src1:xmm2, $addr:m64",
    mcfmt = "EVEX.LIG.F2.0F.W0(src1) 7B /r(dst, addr) \
        | EVEX.LIG.F2.0F.W1(src1) 7B /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtusi2sdRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
