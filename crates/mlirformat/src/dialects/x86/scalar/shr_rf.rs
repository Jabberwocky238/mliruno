use super::*;

/// `shr`（寄存器、写死的操作数）
#[mlir::op(
    "x86.shr_rf",
    asmfmt = "shr $dst:r16, <cl> \
        | shr $dst:r32, <cl> \
        | shr $dst:r64, <cl> \
        | shr $dst:r8, <cl>",
    mcfmt = "66 D3 /5({dst, src1}) o16 \
        | D3 /5({dst, src1}) o32 \
        | REX.W D3 /5({dst, src1}) \
        | D2 /5({dst, src1})"
)]
#[derive(PartialEq)]
pub struct ShrRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
