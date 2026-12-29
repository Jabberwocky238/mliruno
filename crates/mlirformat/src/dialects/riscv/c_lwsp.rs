//! `riscv.c_lwsp`：C.LWSP（C 扩展），`c.lwsp ra, 8(sp)`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::regin::{GprNz, Sp};
use crate::{ImmIn, mlir};

/// C.LWSP：以 sp 为基址取字，`lw rd, imm(sp)`
#[mlir::op(
    "riscv.c_lwsp",
    format = "$rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`c.lwsp` $rd `,` $imm `(` $rs1 `)`",
    mcfmt = "010 imm[5] rd:5 imm[4:2] imm[7:6] 10",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct CLwsp {
    /// 源寄存器 rs1
    #[dtype(reg = Sp)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: GprNz,
    /// 立即数
    pub imm: ImmIn<0, 252, 4>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_c, rejects_asm, rejects_c};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CLwsp>(&[("c.lwsp ra, 8(sp)", &[0xA2, 0x40])]);
    }

    /// rd 为 x0 是保留编码
    #[test]
    fn rejects() {
        rejects_c::<CLwsp>(&[0x4002]);
        rejects_asm::<CLwsp>(&["c.lwsp zero, 0(sp)", "c.lwsp a0, 0(a1)", "c.lwsp a0, 256(sp)"]);
    }
}
/// 读 rs1 + imm 处 4 字节
impl crate::MemAccess for CLwsp {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &mlircontext::StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.imm.0, ..crate::Access::read(self.rs1, crate::AccessSize::Fixed(Some(4))) }])
    }
}
