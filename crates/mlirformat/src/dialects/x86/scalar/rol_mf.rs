use super::*;

/// `rol`（内存、写死的操作数）
#[mlir::op(
    "x86.rol_mf",
    asmfmt = "rol $addr:m16, <cl> \
        | rol $addr:m32, <cl> \
        | rol $addr:m64, <cl> \
        | rol $addr:m8, <cl>",
    mcfmt = "66 D3 /0(addr) o16 \
        | D3 /0(addr) o32 \
        | REX.W D3 /0(addr) \
        | D2 /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RolMf {
    pub cl: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
