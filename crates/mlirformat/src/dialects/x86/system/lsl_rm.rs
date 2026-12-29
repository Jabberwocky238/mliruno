use super::*;

/// `lsl`（寄存器、内存）
#[mlir::op(
    "x86.lsl_rm",
    asmfmt = "lsl $dst:r16, $addr:m16 \
        | lsl $dst:r32, $addr:m16 \
        | lsl $dst:r64, $addr:m16",
    mcfmt = "w16: 66 0F 03 /r({dst, src1}, addr) o16 \
        | w32: 0F 03 /r(dst, addr) o32 \
        | w64: REX.W 0F 03 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LslRm {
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
