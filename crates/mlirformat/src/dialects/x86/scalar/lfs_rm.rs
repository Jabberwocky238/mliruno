use super::*;

/// `lfs`（寄存器、内存）
#[mlir::op(
    "x86.lfs_rm",
    asmfmt = "lfs $dst:r16, $addr:m \
        | lfs $dst:r32, $addr:m \
        | lfs $dst:r64, $addr:m",
    mcfmt = "w16: 66 0F B4 /r({dst, src1}, addr) o16 \
        | w32: 0F B4 /r(dst, addr) o32 \
        | w64: REX.W 0F B4 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LfsRm {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
