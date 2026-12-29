use super::*;

/// `rdrand`（寄存器）
#[mlir::op(
    "x86.rdrand_r",
    asmfmt = "rdrand $dst:r16 \
        | rdrand $dst:r32 \
        | rdrand $dst:r64",
    mcfmt = "w16: 66 0F C7 /6({dst, src1}) o16 \
        | w32: 0F C7 /6(dst) o32 \
        | w64: REX.W 0F C7 /6(dst)"
)]
#[derive(PartialEq)]
pub struct RdrandR {
    pub src1: Option<ValueId>,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
