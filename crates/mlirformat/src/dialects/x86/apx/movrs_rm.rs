use super::*;

/// `movrs`（寄存器、内存）
#[mlir::op(
    "x86.movrs_rm",
    asmfmt = "movrs $dst:r8, $addr:m8 \
        | movrs $dst:r8, $addr:m8 \
        | movrs $dst:r16, $addr:m16 \
        | movrs $dst:r16, $addr:m16 \
        | movrs $dst:r32, $addr:m32 \
        | movrs $dst:r32, $addr:m32 \
        | movrs $dst:r64, $addr:m64 \
        | movrs $dst:r64, $addr:m64",
    mcfmt = "w8: 0F 38 8A /r({dst, src1}, addr) disp8*1 \
        | w8: EVEX.128.MAP4.W0 8A /r({dst, src1}, addr) disp8*1 \
        | w16: 66 0F 38 8B /r({dst, src1}, addr) o16 disp8*1 \
        | w16: EVEX.128.66.MAP4.W0 8B /r({dst, src1}, addr) disp8*1 \
        | w32: 0F 38 8B /r(dst, addr) o32 disp8*1 \
        | w32: EVEX.128.MAP4.W0 8B /r(dst, addr) disp8*1 \
        | w64: REX.W 0F 38 8B /r(dst, addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1 8B /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovrsRm {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
