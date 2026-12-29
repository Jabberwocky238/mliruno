//! `riscv.c_fsd`：C.FSD（C 扩展），`c.fsd fa0, 8(a1)`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::regin::{FprC, GprC};
use crate::{ImmIn, mlir};

/// C.FSD：存双精度，`fsd rs2', imm(rs1')`
#[mlir::op(
    "riscv.c_fsd",
    format = "$data `,` $rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($data) `,` type($rs1) `->` `(` `)`",
    asmfmt = "`c.fsd` $data `,` $imm `(` $rs1 `)`",
    mcfmt = "101 imm[5:3] rs1:3 imm[7:6] data:3 00",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct CFsd {
    /// 存的数据
    #[dtype(reg = FprC)]
    pub data: ValueId,
    /// 基址 rs1
    #[dtype(reg = GprC)]
    pub rs1: ValueId,
    /// 偏移
    pub imm: ImmIn<0, 248, 8>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CFsd>(&[("c.fsd fa0, 8(a1)", &[0x88, 0xA5])]);
    }
}
/// 写 rs1 + imm 处 8 字节
impl crate::MemAccess for CFsd {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &mlircontext::StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.imm.0, ..crate::Access::write(self.rs1, crate::AccessSize::Fixed(Some(8))) }])
    }
}
