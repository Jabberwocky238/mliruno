//! `riscv.c_addiw`：C.ADDIW（C 扩展），`c.addiw a0, -1`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::cimm::CImm;
use super::regin::GprNz;
use crate::mlir;

/// C.ADDIW：低 32 位加立即数，`addiw rd, rd, imm`
#[mlir::op(
    "riscv.c_addiw",
    format = "$rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`c.addiw` $rd `,` $imm",
    mcfmt = "001 imm[5] {rd, rs1}:5 imm[4:0] 01",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CAddiw {
    /// 源寄存器 rs1
    #[dtype(reg = GprNz)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: GprNz,
    /// 立即数
    pub imm: CImm<-32, 31>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CAddiw>(&[("c.addiw a0, -1", &[0x7D, 0x35])]);
    }
}
