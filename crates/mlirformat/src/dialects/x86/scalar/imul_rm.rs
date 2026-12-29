use super::*;

/// `imul`（寄存器、内存）
#[mlir::op(
    "x86.imul_rm",
    asmfmt = "imul $dst:r16, $addr:m16 \
        | imul $dst:r32, $addr:m32 \
        | imul $dst:r64, $addr:m64",
    mcfmt = "66 0F AF /r({dst, src1}, addr) o16 \
        | 0F AF /r({dst, src1}, addr) o32 \
        | REX.W 0F AF /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ImulRm {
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
