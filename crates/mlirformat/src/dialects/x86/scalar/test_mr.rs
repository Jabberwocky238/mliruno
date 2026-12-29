use super::*;

/// `test`（内存、寄存器）
#[mlir::op(
    "x86.test_mr",
    asmfmt = "test $addr:m16, $src1:r16 \
        | test $addr:m32, $src1:r32 \
        | test $addr:m64, $src1:r64 \
        | test $addr:m8, $src1:r8",
    mcfmt = "w16: 66 85 /r(src1, addr) o16 \
        | w32: 85 /r(src1, addr) o32 \
        | w64: REX.W 85 /r(src1, addr) \
        | w8: 84 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct TestMr {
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
