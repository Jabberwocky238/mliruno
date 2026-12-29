use super::*;

/// `mov`（写死的操作数、内存）
#[mlir::op(
    "x86.mov_fm",
    asmfmt = "mov <al>, $addr:m8 \
        | mov <ax>, $addr:m16 \
        | mov <eax>, $addr:m32",
    mcfmt = "w8: A0 id(addr) N.E. rax_out=al \
        | w16: 66 A1 id(addr) o16 N.E. rax_out=ax \
        | w32: A1 id(addr) o32 N.E. rax_out=eax",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovFm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub rax_out: Gpr,
}
