//! `riscv.c_lw`：C.LW（C 扩展），`c.lw a0, 4(a1)`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::regin::GprC;
use crate::{ImmIn, mlir};

/// C.LW：取字，`lw rd', imm(rs1')`
#[mlir::op(
    "riscv.c_lw",
    format = "$rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`c.lw` $rd `,` $imm `(` $rs1 `)`",
    mcfmt = "010 imm[5:3] rs1:3 imm[2] imm[6] rd:3 00",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct CLw {
    /// 源寄存器 rs1
    #[dtype(reg = GprC)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: GprC,
    /// 立即数
    pub imm: ImmIn<0, 124, 4>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_c, rejects_asm, rejects_c};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CLw>(&[("c.lw a0, 4(a1)", &[0xC8, 0x41])]);
    }

    /// 不是 c.lw 的编码
    #[test]
    fn rejects() {
        rejects_c::<CLw>(&[0x0000, 0x6000]);
        rejects_asm::<CLw>(&["c.lw t0, 0(a1)", "c.lw a0, 2(a1)", "c.lw a0, 128(a1)"]);
    }
}
/// 读 rs1 + imm 处 4 字节
impl crate::MemAccess for CLw {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &mlircontext::StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.imm.0, ..crate::Access::read(self.rs1, crate::AccessSize::Fixed(Some(4))) }])
    }
}
