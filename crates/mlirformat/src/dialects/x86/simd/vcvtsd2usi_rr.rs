use super::*;

/// `vcvtsd2usi`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtsd2usi_rr",
    asmfmt = "vcvtsd2usi $dst:r64, $src1:xmm2 {er} \
        | vcvtsd2usi $dst:r32, $src1:xmm2 {er}",
    mcfmt = "EVEX.LIG.F2.0F.W1 79 /r(dst, src1) \
        | EVEX.LIG.F2.0F.W0 79 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vcvtsd2usiRr {
    pub src1: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
