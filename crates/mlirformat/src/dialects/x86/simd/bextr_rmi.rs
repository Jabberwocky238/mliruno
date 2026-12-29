use super::*;

/// `bextr`（寄存器、内存、立即数）
#[mlir::op(
    "x86.bextr_rmi",
    asmfmt = "bextr $dst:r32, $addr:m32, $imm:imm32 \
        | bextr $dst:r64, $addr:m64, $imm:imm64",
    mcfmt = "XOP.128.0A.W0 10 /r(dst, addr) id(imm) \
        | XOP.128.0A.W1 10 /r(dst, addr) id(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BextrRmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
