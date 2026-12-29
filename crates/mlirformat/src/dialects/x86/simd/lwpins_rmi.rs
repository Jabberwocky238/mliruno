use super::*;

/// `lwpins`（寄存器、内存、立即数）
#[mlir::op(
    "x86.lwpins_rmi",
    asmfmt = "lwpins $src1:r32, $addr:m32, $imm:imm32 \
        | lwpins $src1:r64, $addr:m32, $imm:imm32",
    mcfmt = "XOP.128.0A.W0(src1) 12 /0(addr) id(imm) \
        | XOP.128.0A.W1(src1) 12 /0(addr) id(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LwpinsRmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
