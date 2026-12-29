//! `riscv.c_flw`：C.FLW（C 扩展，RV32），`c.flw fa0, 8(a1)`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::regin::{FprC, GprC};
use crate::{ImmIn, mlir};

/// C.FLW：取单精度（RV32），`flw rd', imm(rs1')`
#[mlir::op(
    "riscv.c_flw",
    format = "$rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`c.flw` $rd `,` $imm `(` $rs1 `)`",
    mcfmt = "011 imm[5:3] rs1:3 imm[2] imm[6] rd:3 00",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct CFlw {
    /// 基址 rs1
    #[dtype(reg = GprC)]
    pub rs1: ValueId,
    /// 结果 rd 的浮点寄存器
    #[dtype]
    pub rd: FprC,
    /// 偏移
    pub imm: ImmIn<0, 124, 4>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv32 -mattr=+c,+f -show-encoding
    #[test]
    fn encodings() {
        check_c::<CFlw>(&[("c.flw fa0, 8(a1)", &[0x88, 0x65])]);
    }
}
/// 读 rs1 + imm 处 4 字节
impl crate::MemAccess for CFlw {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &mlircontext::StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.imm.0, ..crate::Access::read(self.rs1, crate::AccessSize::Fixed(Some(4))) }])
    }
}
