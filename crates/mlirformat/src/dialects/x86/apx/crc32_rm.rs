use super::*;

/// `crc32`（寄存器、内存）
#[mlir::op(
    "x86.crc32_rm",
    asmfmt = "crc32 $dst:r32, $addr:m16 \
        | crc32 $dst:r32, $addr:m32 \
        | crc32 $dst:r32, $addr:m8 \
        | crc32 $dst:r64, $addr:m64 \
        | crc32 $dst:r64, $addr:m8 \
        | crc32 $dst:r32, $addr:m16 \
        | crc32 $dst:r32, $addr:m32 \
        | crc32 $dst:r32, $addr:m8 \
        | crc32 $dst:r64, $addr:m64 \
        | crc32 $dst:r64, $addr:m8",
    mcfmt = "66 F2 0F 38 F1 /r({dst, src1}, addr) o16 disp8*1 \
        | F2 0F 38 F1 /r({dst, src1}, addr) o32 disp8*1 \
        | F2 0F 38 F0 /r({dst, src1}, addr) disp8*1 \
        | F2 REX.W 0F 38 F1 /r({dst, src1}, addr) disp8*1 \
        | F2 REX.W 0F 38 F0 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.66.MAP4.W0 F1 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0 F1 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0 F0 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W1 F1 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W1 F0 /r({dst, src1}, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Crc32Rm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
