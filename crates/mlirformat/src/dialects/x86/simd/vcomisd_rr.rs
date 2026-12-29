use super::*;

/// `vcomisd`（寄存器、寄存器）
#[mlir::op(
    "x86.vcomisd_rr",
    asmfmt = "vcomisd $src1:xmm1, $src2:xmm2 \
        | vcomisd $src1:xmm1, $src2:xmm2 {sae}",
    mcfmt = "VEX.LIG.66.0F.WIG 2F /r(src1, src2) \
        | EVEX.LIG.66.0F.W1 2F /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct VcomisdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
