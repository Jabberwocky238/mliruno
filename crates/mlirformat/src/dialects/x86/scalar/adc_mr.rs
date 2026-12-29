use super::*;

/// `adc`（内存、寄存器）
#[mlir::op(
    "x86.adc_mr",
    asmfmt = "adc $addr:m16, $src1:r16 \
        | lock adc $addr:m16, $src1:r16 \
        | adc $addr:m32, $src1:r32 \
        | lock adc $addr:m32, $src1:r32 \
        | adc $addr:m64, $src1:r64 \
        | lock adc $addr:m64, $src1:r64 \
        | adc $addr:m8, $src1:r8 \
        | lock adc $addr:m8, $src1:r8",
    mcfmt = "w16: 66 11 /r(src1, addr) o16 \
        | w16: F0 66 11 /r(src1, addr) o16 \
        | w32: 11 /r(src1, addr) o32 \
        | w32: F0 11 /r(src1, addr) o32 \
        | w64: REX.W 11 /r(src1, addr) \
        | w64: F0 REX.W 11 /r(src1, addr) \
        | w8: 10 /r(src1, addr) \
        | w8: F0 10 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AdcMr {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    /// 操作宽度（比较 / 测试 / 写内存没有结果寄存器定宽度）：读的通用寄存器按这个宽度取；必须给，`None` 编码时报错（不按值的类型猜）
    pub width: Option<OpWidth>,
    #[dtype]
    pub eflags: Eflags,
}
