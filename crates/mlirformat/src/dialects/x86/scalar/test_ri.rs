use super::*;

/// `test`（寄存器、立即数）
#[mlir::op(
    "x86.test_ri",
    asmfmt = "test $src1:r16, $imm:imm16 \
        | test $src1:r16, $imm:imm16 \
        | test $src1:r32, $imm:imm32 \
        | test $src1:r32, $imm:imm32 \
        | test $src1:r64, $imm:imm64 \
        | test $src1:r64, $imm:imm64 \
        | test $src1:r8, $imm:imm8 \
        | test $src1:r8, $imm:imm8",
    mcfmt = "w16: 66 A9 iw(imm) o16 acc(src1) \
        | w16: 66 F7 /0(src1) iw(imm) o16 \
        | w32: A9 id(imm) o32 acc(src1) \
        | w32: F7 /0(src1) id(imm) o32 \
        | w64: REX.W A9 id(imm) acc(src1) \
        | w64: REX.W F7 /0(src1) id(imm) \
        | w8: A8 ib(imm) acc(src1) \
        | w8: F6 /0(src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct TestRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    /// 操作宽度（比较 / 测试 / 写内存没有结果寄存器定宽度）：读的通用寄存器按这个宽度取；必须给，`None` 编码时报错（不按值的类型猜）
    pub width: Option<OpWidth>,
    #[dtype]
    pub eflags: Eflags,
}
