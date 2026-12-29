//! `riscv.c_swsp`：C.SWSP（C 扩展），`c.swsp ra, 8(sp)`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::reg::Gpr;
use super::regin::Sp;
use crate::{ImmIn, mlir};

/// C.SWSP：以 sp 为基址存字，`sw rs2, imm(sp)`
#[mlir::op(
    "riscv.c_swsp",
    format = "$data `,` $rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($data) `,` type($rs1) `->` `(` `)`",
    asmfmt = "`c.swsp` $data `,` $imm `(` $rs1 `)`",
    mcfmt = "110 imm[5:2] imm[7:6] data:5 10",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct CSwsp {
    /// 存的数据
    #[dtype(reg = Gpr)]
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CSwsp>(&[("c.swsp ra, 8(sp)", &[0x06, 0xC4])]);
    }
}
/// 写 rs1 + imm 处 4 字节
impl crate::MemAccess for CSwsp {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &mlircontext::StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.imm.0, ..crate::Access::write(self.rs1, crate::AccessSize::Fixed(Some(4))) }])
    }
}
