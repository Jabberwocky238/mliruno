//! `riscv.c_ld`：C.LD（C 扩展），`c.ld s0, 8(a5)`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::regin::GprC;
use crate::{ImmIn, mlir};

/// C.LD：取双字，`ld rd', imm(rs1')`
#[mlir::op(
    "riscv.c_ld",
    format = "$rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`c.ld` $rd `,` $imm `(` $rs1 `)`",
    mcfmt = "011 imm[5:3] rs1:3 imm[7:6] rd:3 00",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct CLd {
    /// 源寄存器 rs1
    #[dtype(reg = GprC)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: GprC,
    /// 立即数
    pub imm: ImmIn<0, 248, 8>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CLd>(&[("c.ld s0, 8(a5)", &[0x80, 0x67])]);
    }
}
/// 读 rs1 + imm 处 8 字节
impl crate::MemAccess for CLd {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &mlircontext::StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.imm.0, ..crate::Access::read(self.rs1, crate::AccessSize::Fixed(Some(8))) }])
    }
}
