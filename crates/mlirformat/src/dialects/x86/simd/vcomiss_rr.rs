use super::*;

/// `vcomiss`（寄存器、寄存器）
#[mlir::op(
    "x86.vcomiss_rr",
    asmfmt = "vcomiss $src1:xmm1, $src2:xmm2 \
        | vcomiss $src1:xmm1, $src2:xmm2 {sae}",
    mcfmt = "VEX.LIG.0F.WIG 2F /r(src1, src2) \
        | EVEX.LIG.0F.W0 2F /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct VcomissRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
