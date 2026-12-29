use super::*;

/// `xor`（寄存器、内存）
#[mlir::op(
    "x86.xor_rm",
    asmfmt = "xor $dst:r16, $addr:m16 \
        | xor $dst:r32, $addr:m32 \
        | xor $dst:r64, $addr:m64 \
        | xor $dst:r8, $addr:m8",
    mcfmt = "66 33 /r({dst, src1}, addr) o16 \
        | 33 /r({dst, src1}, addr) o32 \
        | REX.W 33 /r({dst, src1}, addr) \
        | 32 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct XorRm {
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
