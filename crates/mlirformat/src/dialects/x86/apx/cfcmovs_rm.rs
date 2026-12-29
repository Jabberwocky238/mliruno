use super::*;

/// `cfcmovs`（寄存器、内存）
#[mlir::op(
    "x86.cfcmovs_rm",
    asmfmt = "cfcmovs $dst:r16, $addr:m16 \
        | cfcmovs $dst:r32, $addr:m32 \
        | cfcmovs $dst:r64, $addr:m64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0 48 /r({dst, src1}, addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0 48 /r(dst, addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1 48 /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CfcmovsRm {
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
