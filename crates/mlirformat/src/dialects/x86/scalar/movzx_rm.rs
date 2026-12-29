use super::*;

/// `movzx`（寄存器、内存）
#[mlir::op(
    "x86.movzx_rm",
    asmfmt = "movzx $dst:r16, $addr:m8 \
        | movzx $dst:r32, $addr:m16 \
        | movzx $dst:r32, $addr:m8 \
        | movzx $dst:r64, $addr:m16 \
        | movzx $dst:r64, $addr:m8",
    mcfmt = "w16: 66 0F B6 /r({dst, src1}, addr) o16 \
        | w32: 0F B7 /r(dst, addr) o32 \
        | w32: 0F B6 /r(dst, addr) o32 \
        | w64: REX.W 0F B7 /r(dst, addr) \
        | w64: REX.W 0F B6 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovzxRm {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
