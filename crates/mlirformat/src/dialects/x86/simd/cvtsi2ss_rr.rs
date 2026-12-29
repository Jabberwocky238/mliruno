use super::*;

/// `cvtsi2ss`（寄存器、寄存器）
#[mlir::op(
    "x86.cvtsi2ss_rr",
    asmfmt = "cvtsi2ss $dst:xmm1, $src2:r32 \
        | cvtsi2ss $dst:xmm1, $src2:r64",
    mcfmt = "w32: F3 0F 2A /r({dst, src1}, src2) \
        | w64: F3 REX.W 0F 2A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct Cvtsi2ssRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    /// 源（整数）的宽度，结果寄存器定不了；必须给，`None` 编码时报错（不按值的类型猜：64 位的源可能是零扩展出来的 32 位值）
    pub width: Option<OpWidth>,
    #[dtype]
    pub dst: Vreg,
}
