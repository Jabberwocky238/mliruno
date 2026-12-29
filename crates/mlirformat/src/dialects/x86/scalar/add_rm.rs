use super::*;

/// `add`（寄存器、内存）
#[mlir::op(
    "x86.add_rm",
    asmfmt = "add $dst:r16, $addr:m16 \
        | add $dst:r32, $addr:m32 \
        | add $dst:r64, $addr:m64 \
        | add $dst:r8, $addr:m8",
    mcfmt = "66 03 /r({dst, src1}, addr) o16 \
        | 03 /r({dst, src1}, addr) o32 \
        | REX.W 03 /r({dst, src1}, addr) \
        | 02 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AddRm {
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
