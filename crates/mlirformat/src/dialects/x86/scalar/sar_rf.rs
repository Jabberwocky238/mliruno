use super::*;

/// `sar`（寄存器、写死的操作数）
#[mlir::op(
    "x86.sar_rf",
    asmfmt = "sar $dst:r16, <cl> \
        | sar $dst:r32, <cl> \
        | sar $dst:r64, <cl> \
        | sar $dst:r8, <cl>",
    mcfmt = "66 D3 /7({dst, src1}) o16 \
        | D3 /7({dst, src1}) o32 \
        | REX.W D3 /7({dst, src1}) \
        | D2 /7({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SarRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
