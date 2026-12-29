use super::*;

/// `ror`（寄存器、写死的操作数）
#[mlir::op(
    "x86.ror_rf",
    asmfmt = "ror $dst:r16, <cl> \
        | ror $dst:r32, <cl> \
        | ror $dst:r64, <cl> \
        | ror $dst:r8, <cl>",
    mcfmt = "66 D3 /1({dst, src1}) o16 \
        | D3 /1({dst, src1}) o32 \
        | REX.W D3 /1({dst, src1}) \
        | D2 /1({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RorRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
