use super::*;

/// `urdmsr`（寄存器、寄存器）
#[mlir::op(
    "x86.urdmsr_rr",
    asmfmt = "urdmsr $dst:r64, $src1:r64 \
        | urdmsr $dst:r64, $src1:r64",
    mcfmt = "F2 0F 38 F8 /r(dst, src1) \
        | EVEX.128.F2.MAP4.W0 F8 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct UrdmsrRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
