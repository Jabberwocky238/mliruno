use super::*;

/// `movabs`（写死的操作数、内存）
#[mlir::op(
    "x86.movabs_fm",
    asmfmt = "movabs <al>, $addr:m8 \
        | movabs <ax>, $addr:m16 \
        | movabs <eax>, $addr:m32 \
        | movabs <rax>, $addr:m64",
    mcfmt = "w8: A0 io(addr) rax_out=al \
        | w16: 66 A1 io(addr) o16 rax_out=ax \
        | w32: A1 io(addr) o32 rax_out=eax \
        | w64: REX.W A1 io(addr) rax_out=rax",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovabsFm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub rax_out: Gpr,
}
