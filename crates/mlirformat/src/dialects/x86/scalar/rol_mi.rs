use super::*;

/// `rol`（内存、立即数）
#[mlir::op(
    "x86.rol_mi",
    asmfmt = "rol $addr:m16, $imm:imm8 \
        | rol $addr:m32, $imm:imm8 \
        | rol $addr:m64, $imm:imm8 \
        | rol $addr:m8, $imm:imm8",
    mcfmt = "66 C1 /0(addr) ib(imm) o16 \
        | C1 /0(addr) ib(imm) o32 \
        | REX.W C1 /0(addr) ib(imm) \
        | C0 /0(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RolMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
