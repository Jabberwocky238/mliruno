use super::*;

/// `sub`（内存、寄存器）
#[mlir::op(
    "x86.sub_mr",
    asmfmt = "sub $addr:m16, $src1:r16 \
        | lock sub $addr:m16, $src1:r16 \
        | sub $addr:m32, $src1:r32 \
        | lock sub $addr:m32, $src1:r32 \
        | sub $addr:m64, $src1:r64 \
        | lock sub $addr:m64, $src1:r64 \
        | sub $addr:m8, $src1:r8 \
        | lock sub $addr:m8, $src1:r8",
    mcfmt = "w16: 66 29 /r(src1, addr) o16 \
        | w16: F0 66 29 /r(src1, addr) o16 \
        | w32: 29 /r(src1, addr) o32 \
        | w32: F0 29 /r(src1, addr) o32 \
        | w64: REX.W 29 /r(src1, addr) \
        | w64: F0 REX.W 29 /r(src1, addr) \
        | w8: 28 /r(src1, addr) \
        | w8: F0 28 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SubMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    /// 操作宽度（比较 / 测试 / 写内存没有结果寄存器定宽度）：读的通用寄存器按这个宽度取；必须给，`None` 编码时报错（不按值的类型猜）
    pub width: Option<OpWidth>,
    #[dtype]
    pub eflags: Eflags,
}
