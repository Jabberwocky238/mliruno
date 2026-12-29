use super::*;

/// `vcvtss2usi`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtss2usi_rr",
    asmfmt = "vcvtss2usi $dst:r64, $src1:xmm2 {er} \
        | vcvtss2usi $dst:r32, $src1:xmm2 {er}",
    mcfmt = "EVEX.LIG.F3.0F.W1 79 /r(dst, src1) \
        | EVEX.LIG.F3.0F.W0 79 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vcvtss2usiRr {
    pub src1: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
