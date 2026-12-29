use super::*;

/// `xadd`（内存、寄存器）
#[mlir::op(
    "x86.xadd_mr",
    asmfmt = "xadd $addr:m16, $dst:r16 \
        | lock xadd $addr:m16, $dst:r16 \
        | xadd $addr:m32, $dst:r32 \
        | lock xadd $addr:m32, $dst:r32 \
        | xadd $addr:m64, $dst:r64 \
        | lock xadd $addr:m64, $dst:r64 \
        | xadd $addr:m8, $dst:r8 \
        | lock xadd $addr:m8, $dst:r8",
    mcfmt = "66 0F C1 /r({dst, src1}, addr) o16 \
        | F0 66 0F C1 /r({dst, src1}, addr) o16 \
        | 0F C1 /r({dst, src1}, addr) o32 \
        | F0 0F C1 /r({dst, src1}, addr) o32 \
        | REX.W 0F C1 /r({dst, src1}, addr) \
        | F0 REX.W 0F C1 /r({dst, src1}, addr) \
        | 0F C0 /r({dst, src1}, addr) \
        | F0 0F C0 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct XaddMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
