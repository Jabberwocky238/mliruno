use super::*;

/// `vucomisd`（寄存器、寄存器）
#[mlir::op(
    "x86.vucomisd_rr",
    asmfmt = "vucomisd $src1:xmm1, $src2:xmm2 \
        | vucomisd $src1:xmm1, $src2:xmm2 {sae}",
    mcfmt = "VEX.LIG.66.0F.WIG 2E /r(src1, src2) \
        | EVEX.LIG.66.0F.W1 2E /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct VucomisdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
