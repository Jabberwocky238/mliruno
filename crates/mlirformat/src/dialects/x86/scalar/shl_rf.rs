use super::*;

/// `shl`（寄存器、写死的操作数）
#[mlir::op(
    "x86.shl_rf",
    asmfmt = "shl $dst:r16, <cl> \
        | shl $dst:r32, <cl> \
        | shl $dst:r64, <cl> \
        | shl $dst:r8, <cl>",
    mcfmt = "66 D3 /4({dst, src1}) o16 \
        | D3 /4({dst, src1}) o32 \
        | REX.W D3 /4({dst, src1}) \
        | D2 /4({dst, src1})"
)]
#[derive(PartialEq)]
pub struct ShlRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
