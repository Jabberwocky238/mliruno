use super::*;

/// `vcvtsh2si`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtsh2si_rr",
    asmfmt = "vcvtsh2si $dst:r64, $src1:xmm2 {er} \
        | vcvtsh2si $dst:r32, $src1:xmm2 {er}",
    mcfmt = "EVEX.LIG.F3.MAP5.W1 2D /r(dst, src1) \
        | EVEX.LIG.F3.MAP5.W0 2D /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vcvtsh2siRr {
    pub src1: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
