use super::*;

/// `cmp`（寄存器、寄存器）
#[mlir::op(
    "x86.cmp_rr",
    asmfmt = "cmp $src1:r16, $src2:r16 \
        | cmp $src1:r32, $src2:r32 \
        | cmp $src1:r64, $src2:r64 \
        | cmp $src1:r8, $src2:r8 \
        | cmp $src1:r16, $src2:r16 \
        | cmp $src1:r32, $src2:r32 \
        | cmp $src1:r64, $src2:r64 \
        | cmp $src1:r8, $src2:r8",
    mcfmt = "w16: 66 39 /r(src2, src1) o16 \
        | w32: 39 /r(src2, src1) o32 \
        | w64: REX.W 39 /r(src2, src1) \
        | w8: 38 /r(src2, src1) \
        | w16: 66 3B /r(src1, src2) o16 \
        | w32: 3B /r(src1, src2) o32 \
        | w64: REX.W 3B /r(src1, src2) \
        | w8: 3A /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct CmpRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    /// 操作宽度（比较 / 测试 / 写内存没有结果寄存器定宽度）：读的通用寄存器按这个宽度取；必须给，`None` 编码时报错（不按值的类型猜）
    pub width: Option<OpWidth>,
    #[dtype]
    pub eflags: Eflags,
}
