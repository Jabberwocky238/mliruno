use super::*;

/// `rdseed`（寄存器）
#[mlir::op(
    "x86.rdseed_r",
    asmfmt = "rdseed $dst:r16 \
        | rdseed $dst:r32 \
        | rdseed $dst:r64",
    mcfmt = "w16: 66 0F C7 /7({dst, src1}) o16 \
        | w32: 0F C7 /7(dst) o32 \
        | w64: REX.W 0F C7 /7(dst)"
)]
#[derive(PartialEq)]
pub struct RdseedR {
    pub src1: Option<ValueId>,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
