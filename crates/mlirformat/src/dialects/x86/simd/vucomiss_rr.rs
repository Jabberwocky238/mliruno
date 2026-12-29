use super::*;

/// `vucomiss`（寄存器、寄存器）
#[mlir::op(
    "x86.vucomiss_rr",
    asmfmt = "vucomiss $src1:xmm1, $src2:xmm2 \
        | vucomiss $src1:xmm1, $src2:xmm2 {sae}",
    mcfmt = "VEX.LIG.0F.WIG 2E /r(src1, src2) \
        | EVEX.LIG.0F.W0 2E /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct VucomissRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
