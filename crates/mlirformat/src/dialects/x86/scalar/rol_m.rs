use super::*;

/// `rol`（内存）
#[mlir::op(
    "x86.rol_m",
    asmfmt = "rol $addr:m16 \
        | rol $addr:m32 \
        | rol $addr:m64 \
        | rol $addr:m8",
    mcfmt = "66 D1 /0(addr) o16 \
        | D1 /0(addr) o32 \
        | REX.W D1 /0(addr) \
        | D0 /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RolM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
