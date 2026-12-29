use super::*;

/// `t1mskc`（寄存器、寄存器）
#[mlir::op(
    "x86.t1mskc_rr",
    asmfmt = "t1mskc $dst:r32, $src1:r32 \
        | t1mskc $dst:r64, $src1:r64",
    mcfmt = "XOP.128.09.W0(dst) 01 /7(src1) \
        | XOP.128.09.W1(dst) 01 /7(src1)"
)]
#[derive(PartialEq)]
pub struct T1mskcRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
