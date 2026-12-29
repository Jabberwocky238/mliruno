use super::*;

/// `lgs`（寄存器、内存）
#[mlir::op(
    "x86.lgs_rm",
    asmfmt = "lgs $dst:r16, $addr:m \
        | lgs $dst:r32, $addr:m \
        | lgs $dst:r64, $addr:m",
    mcfmt = "w16: 66 0F B5 /r({dst, src1}, addr) o16 \
        | w32: 0F B5 /r(dst, addr) o32 \
        | w64: REX.W 0F B5 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LgsRm {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
