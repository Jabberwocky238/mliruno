use super::*;

/// `cfcmovle`（寄存器、内存）
#[mlir::op(
    "x86.cfcmovle_rm",
    asmfmt = "cfcmovle $dst:r16, $addr:m16 \
        | cfcmovle $dst:r32, $addr:m32 \
        | cfcmovle $dst:r64, $addr:m64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0 4E /r({dst, src1}, addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0 4E /r(dst, addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1 4E /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CfcmovleRm {
    pub src1: Option<ValueId>,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
