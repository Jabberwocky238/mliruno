use super::*;

/// `test`（寄存器、寄存器）
#[mlir::op(
    "x86.test_rr",
    asmfmt = "test $src1:r16, $src2:r16 \
        | test $src1:r32, $src2:r32 \
        | test $src1:r64, $src2:r64 \
        | test $src1:r8, $src2:r8",
    mcfmt = "w16: 66 85 /r(src2, src1) o16 \
        | w32: 85 /r(src2, src1) o32 \
        | w64: REX.W 85 /r(src2, src1) \
        | w8: 84 /r(src2, src1)"
)]
#[derive(PartialEq)]
pub struct TestRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    /// 操作宽度（比较 / 测试 / 写内存没有结果寄存器定宽度）：读的通用寄存器按这个宽度取；必须给，`None` 编码时报错（不按值的类型猜）
    pub width: Option<OpWidth>,
    #[dtype]
    pub eflags: Eflags,
}
