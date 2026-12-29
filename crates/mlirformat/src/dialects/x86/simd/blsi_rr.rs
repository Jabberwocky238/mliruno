use super::*;

/// `blsi`（寄存器、寄存器）
#[mlir::op(
    "x86.blsi_rr",
    asmfmt = "blsi $dst:r32, $src1:r32 \
        | blsi $dst:r64, $src1:r64 \
        | blsi $dst:r32, $src1:r32 \
        | blsi $dst:r64, $src1:r64",
    mcfmt = "VEX.128.0F38.W0(dst) F3 /3(src1) \
        | VEX.128.0F38.W1(dst) F3 /3(src1) \
        | EVEX.128.0F38.W0(dst) F3 /3(src1) \
        | EVEX.128.0F38.W1(dst) F3 /3(src1)"
)]
#[derive(PartialEq)]
pub struct BlsiRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
