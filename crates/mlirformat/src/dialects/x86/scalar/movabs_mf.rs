use super::*;

/// `movabs`（内存、写死的操作数）
#[mlir::op(
    "x86.movabs_mf",
    asmfmt = "movabs $addr:m8, <al> \
        | movabs $addr:m16, <ax> \
        | movabs $addr:m32, <eax> \
        | movabs $addr:m64, <rax>",
    mcfmt = "w8: A2 io(addr) rax=al \
        | w16: 66 A3 io(addr) o16 rax=ax \
        | w32: A3 io(addr) o32 rax=eax \
        | w64: REX.W A3 io(addr) rax=rax",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovabsMf {
    pub rax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
}
