use super::*;

/// `t1mskc`（寄存器、内存）
#[mlir::op(
    "x86.t1mskc_rm",
    asmfmt = "t1mskc $dst:r32, $addr:m32 \
        | t1mskc $dst:r64, $addr:m64",
    mcfmt = "XOP.128.09.W0(dst) 01 /7(addr) \
        | XOP.128.09.W1(dst) 01 /7(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct T1mskcRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
