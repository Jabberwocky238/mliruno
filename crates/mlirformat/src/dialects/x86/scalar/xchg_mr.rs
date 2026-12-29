use super::*;

/// `xchg`（内存、寄存器）
#[mlir::op(
    "x86.xchg_mr",
    asmfmt = "xchg $addr:m16, $dst:r16 \
        | lock xchg $addr:m16, $dst:r16 \
        | xchg $addr:m32, $dst:r32 \
        | lock xchg $addr:m32, $dst:r32 \
        | xchg $addr:m64, $dst:r64 \
        | lock xchg $addr:m64, $dst:r64 \
        | xchg $addr:m8, $dst:r8 \
        | lock xchg $addr:m8, $dst:r8",
    mcfmt = "66 87 /r({dst, src1}, addr) o16 \
        | F0 66 87 /r({dst, src1}, addr) o16 \
        | 87 /r({dst, src1}, addr) o32 \
        | F0 87 /r({dst, src1}, addr) o32 \
        | REX.W 87 /r({dst, src1}, addr) \
        | F0 REX.W 87 /r({dst, src1}, addr) \
        | 86 /r({dst, src1}, addr) \
        | F0 86 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct XchgMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
