use super::*;

/// `cmp`（寄存器、内存）
#[mlir::op(
    "x86.cmp_rm",
    asmfmt = "cmp $src1:r16, $addr:m16 \
        | cmp $src1:r32, $addr:m32 \
        | cmp $src1:r64, $addr:m64 \
        | cmp $src1:r8, $addr:m8",
    mcfmt = "w16: 66 3B /r(src1, addr) o16 \
        | w32: 3B /r(src1, addr) o32 \
        | w64: REX.W 3B /r(src1, addr) \
        | w8: 3A /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CmpRm {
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
