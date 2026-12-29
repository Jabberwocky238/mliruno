use super::*;

/// `lzcnt`（寄存器、内存）
#[mlir::op(
    "x86.lzcnt_rm",
    asmfmt = "lzcnt $dst:r16, $addr:m16 \
        | lzcnt $dst:r32, $addr:m32 \
        | lzcnt $dst:r64, $addr:m64",
    mcfmt = "w16: 66 F3 0F BD /r({dst, src1}, addr) o16 \
        | w32: F3 0F BD /r(dst, addr) o32 \
        | w64: F3 REX.W 0F BD /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LzcntRm {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
