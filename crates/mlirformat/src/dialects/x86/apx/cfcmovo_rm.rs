use super::*;

/// `cfcmovo`（寄存器、内存）
#[mlir::op(
    "x86.cfcmovo_rm",
    asmfmt = "cfcmovo $dst:r16, $addr:m16 \
        | cfcmovo $dst:r32, $addr:m32 \
        | cfcmovo $dst:r64, $addr:m64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0 40 /r({dst, src1}, addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0 40 /r(dst, addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1 40 /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CfcmovoRm {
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
