use super::*;

/// `andn`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.andn_nf_rrm",
    asmfmt = "{nf} andn $dst:r32, $src1:r32, $addr:m32 \
        | {nf} andn $dst:r64, $src1:r64, $addr:m64",
    mcfmt = "EVEX.128.0F38.W0.NF(src1) F2 /r(dst, addr) disp8*1 \
        | EVEX.128.0F38.W1.NF(src1) F2 /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AndnNfRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
