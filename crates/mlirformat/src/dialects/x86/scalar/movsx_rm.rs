use super::*;

/// `movsx`（寄存器、内存）
#[mlir::op(
    "x86.movsx_rm",
    asmfmt = "movsx $dst:r16, $addr:m8 \
        | movsx $dst:r32, $addr:m16 \
        | movsx $dst:r32, $addr:m8 \
        | movsx $dst:r64, $addr:m16 \
        | movsx $dst:r64, $addr:m8",
    mcfmt = "w16: 66 0F BE /r({dst, src1}, addr) o16 \
        | w32: 0F BF /r(dst, addr) o32 \
        | w32: 0F BE /r(dst, addr) o32 \
        | w64: REX.W 0F BF /r(dst, addr) \
        | w64: REX.W 0F BE /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovsxRm {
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
