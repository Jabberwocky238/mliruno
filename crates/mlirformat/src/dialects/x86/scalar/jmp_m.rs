use super::*;

/// `jmp`（内存）
#[mlir::op(
    "x86.jmp_m",
    asmfmt = "{alt} jmp $addr:m \
        | jmp $addr:m16 \
        | notrack jmp $addr:m16 \
        | jmp $addr:m32 \
        | notrack jmp $addr:m32 \
        | jmp $addr:m64 \
        | notrack jmp $addr:m64",
    mcfmt = "FF /5(addr) o32 \
        | 66 FF /4(addr) o16 N.E. \
        | 3E 66 FF /4(addr) o16 N.E. \
        | FF /4(addr) o32 N.E. \
        | 3E FF /4(addr) o32 N.E. \
        | FF /4(addr) \
        | 3E FF /4(addr)",
    traits(AttrSizedOperandSegments, IsTerminator)
)]
#[derive(PartialEq)]
pub struct JmpM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
}
