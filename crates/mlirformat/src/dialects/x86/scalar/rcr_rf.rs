use super::*;

/// `rcr`（寄存器、写死的操作数）
#[mlir::op(
    "x86.rcr_rf",
    asmfmt = "rcr $dst:r16, <cl> \
        | rcr $dst:r32, <cl> \
        | rcr $dst:r64, <cl> \
        | rcr $dst:r8, <cl>",
    mcfmt = "66 D3 /3({dst, src1}) o16 \
        | D3 /3({dst, src1}) o32 \
        | REX.W D3 /3({dst, src1}) \
        | D2 /3({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RcrRf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
