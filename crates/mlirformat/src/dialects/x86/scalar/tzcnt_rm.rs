use super::*;

/// `tzcnt`（寄存器、内存）
#[mlir::op(
    "x86.tzcnt_rm",
    asmfmt = "tzcnt $dst:r16, $addr:m16 \
        | tzcnt $dst:r32, $addr:m32 \
        | tzcnt $dst:r64, $addr:m64",
    mcfmt = "w16: 66 F3 0F BC /r({dst, src1}, addr) o16 \
        | w32: F3 0F BC /r(dst, addr) o32 \
        | w64: F3 REX.W 0F BC /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct TzcntRm {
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
