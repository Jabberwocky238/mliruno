use super::*;

/// `sldt`（寄存器）
#[mlir::op(
    "x86.sldt_r",
    asmfmt = "sldt $dst:r16 \
        | sldt $dst:r32 \
        | sldt $dst:r64",
    mcfmt = "w16: 66 0F 00 /0({dst, src1}) o16 \
        | w32: 0F 00 /0(dst) o32 \
        | w64: REX.W 0F 00 /0(dst)"
)]
#[derive(PartialEq)]
pub struct SldtR {
    pub src1: Option<ValueId>,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
