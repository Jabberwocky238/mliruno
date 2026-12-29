//! `riscv.c_fswsp`：C.FSWSP（C 扩展，RV32），`c.fswsp fa0, 8(sp)`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::reg::Fpr;
use super::regin::Sp;
use crate::{ImmIn, mlir};

/// C.FSWSP：以 sp 为基址存单精度（RV32），`fsw rs2, imm(sp)`
#[mlir::op(
    "riscv.c_fswsp",
    format = "$data `,` $rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($data) `,` type($rs1) `->` `(` `)`",
    asmfmt = "`c.fswsp` $data `,` $imm `(` $rs1 `)`",
    mcfmt = "111 imm[5:2] imm[7:6] data:5 10",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct CFswsp {
    /// 存的数据
    #[dtype(reg = Fpr)]
    pub data: ValueId,
    /// 基址 rs1
    #[dtype(reg = Sp)]
    pub rs1: ValueId,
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
        check_c::<CFswsp>(&[("c.fswsp fa0, 8(sp)", &[0x2A, 0xE4])]);
    }
}
/// 写 rs1 + imm 处 4 字节
impl crate::MemAccess for CFswsp {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &mlircontext::StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.imm.0, ..crate::Access::write(self.rs1, crate::AccessSize::Fixed(Some(4))) }])
    }
}
