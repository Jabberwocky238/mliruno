use super::*;

/// `crc32`（寄存器、寄存器）
#[mlir::op(
    "x86.crc32_rr",
    asmfmt = "crc32 $dst:r32, $src2:r16 \
        | crc32 $dst:r32, $src2:r32 \
        | crc32 $dst:r32, $src2:r8 \
        | crc32 $dst:r64, $src2:r64 \
        | crc32 $dst:r64, $src2:r8 \
        | crc32 $dst:r32, $src2:r16 \
        | crc32 $dst:r32, $src2:r32 \
        | crc32 $dst:r32, $src2:r8 \
        | crc32 $dst:r64, $src2:r64 \
        | crc32 $dst:r64, $src2:r8",
    mcfmt = "66 F2 0F 38 F1 /r({dst, src1}, src2) o16 \
        | F2 0F 38 F1 /r({dst, src1}, src2) o32 \
        | F2 0F 38 F0 /r({dst, src1}, src2) \
        | F2 REX.W 0F 38 F1 /r({dst, src1}, src2) \
        | F2 REX.W 0F 38 F0 /r({dst, src1}, src2) \
        | EVEX.128.66.MAP4.W0 F1 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0 F1 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W0 F0 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W1 F1 /r({dst, src1}, src2) \
        | EVEX.128.MAP4.W1 F0 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct Crc32Rr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
