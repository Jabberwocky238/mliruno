use super::*;

/// `cmp`（寄存器、立即数）
#[mlir::op(
    "x86.cmp_ri",
    asmfmt = "cmp $src1:r16, $imm:imm16 \
        | cmp $src1:r16, $imm:imm16 \
        | cmp $src1:r16, $imm:imm16 \
        | cmp $src1:r32, $imm:imm32 \
        | cmp $src1:r32, $imm:imm32 \
        | cmp $src1:r32, $imm:imm32 \
        | cmp $src1:r64, $imm:imm64 \
        | cmp $src1:r64, $imm:imm64 \
        | cmp $src1:r64, $imm:imm64 \
        | cmp $src1:r8, $imm:imm8 \
        | cmp $src1:r8, $imm:imm8",
    mcfmt = "w16: 66 3D iw(imm) o16 acc(src1) \
        | w16: 66 81 /7(src1) iw(imm) o16 \
        | w16: 66 83 /7(src1) ib(imm) o16 \
        | w32: 3D id(imm) o32 acc(src1) \
        | w32: 81 /7(src1) id(imm) o32 \
        | w32: 83 /7(src1) ib(imm) o32 \
        | w64: REX.W 3D id(imm) acc(src1) \
        | w64: REX.W 81 /7(src1) id(imm) \
        | w64: REX.W 83 /7(src1) ib(imm) \
        | w8: 3C ib(imm) acc(src1) \
        | w8: 80 /7(src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct CmpRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    /// 操作宽度（比较 / 测试 / 写内存没有结果寄存器定宽度）：读的通用寄存器按这个宽度取；必须给，`None` 编码时报错（不按值的类型猜）
    pub width: Option<OpWidth>,
    #[dtype]
    pub eflags: Eflags,
}
