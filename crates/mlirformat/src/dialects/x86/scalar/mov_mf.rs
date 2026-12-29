use super::*;

/// `mov`（内存、写死的操作数）
#[mlir::op(
    "x86.mov_mf",
    asmfmt = "mov $addr:m8, <al> \
        | mov $addr:m16, <ax> \
        | mov $addr:m32, <eax>",
    mcfmt = "w8: A2 id(addr) N.E. rax=al \
        | w16: 66 A3 id(addr) o16 N.E. rax=ax \
        | w32: A3 id(addr) o32 N.E. rax=eax",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovMf {
    pub rax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
}
