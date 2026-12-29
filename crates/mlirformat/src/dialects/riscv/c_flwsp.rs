//! `riscv.c_flwsp`：C.FLWSP（C 扩展，RV32），`c.flwsp fa0, 8(sp)`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::reg::Fpr;
use super::regin::Sp;
use crate::{ImmIn, mlir};

/// C.FLWSP：以 sp 为基址取单精度（RV32），`flw rd, imm(sp)`
#[mlir::op(
    "riscv.c_flwsp",
    format = "$rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`c.flwsp` $rd `,` $imm `(` $rs1 `)`",
    mcfmt = "011 imm[5] rd:5 imm[4:2] imm[7:6] 10",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct CFlwsp {
    /// 基址 rs1
    #[dtype(reg = Sp)]
    pub rs1: ValueId,
    /// 结果 rd 的浮点寄存器
    #[dtype]
    pub rd: Fpr,
    /// 偏移
    pub imm: ImmIn<0, 252, 4>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv32 -mattr=+c,+f -show-encoding
    #[test]
    fn encodings() {
        check_c::<CFlwsp>(&[("c.flwsp fa0, 8(sp)", &[0x22, 0x65])]);
    }
}
/// 读 rs1 + imm 处 4 字节
impl crate::MemAccess for CFlwsp {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &mlircontext::StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.imm.0, ..crate::Access::read(self.rs1, crate::AccessSize::Fixed(Some(4))) }])
    }
}
