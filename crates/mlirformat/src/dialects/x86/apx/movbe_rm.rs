use super::*;

/// `movbe`（寄存器、内存）
#[mlir::op(
    "x86.movbe_rm",
    asmfmt = "movbe $dst:r16, $addr:m16 \
        | movbe $dst:r16, $addr:m16 \
        | movbe $dst:r32, $addr:m32 \
        | movbe $dst:r32, $addr:m32 \
        | movbe $dst:r64, $addr:m64 \
        | movbe $dst:r64, $addr:m64",
    mcfmt = "w16: 66 0F 38 F0 /r({dst, src1}, addr) o16 disp8*1 \
        | w16: EVEX.128.66.MAP4.W0 60 /r({dst, src1}, addr) disp8*1 \
        | w32: 0F 38 F0 /r(dst, addr) o32 disp8*1 \
        | w32: EVEX.128.MAP4.W0 60 /r(dst, addr) disp8*1 \
        | w64: REX.W 0F 38 F0 /r(dst, addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1 60 /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovbeRm {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
