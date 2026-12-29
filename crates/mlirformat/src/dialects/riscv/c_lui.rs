//! `riscv.c_lui`：C.LUI（C 扩展），`c.lui a1, 2`。注册了它，C 扩展里这种形式就算启用。

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::common::asm_int;
use super::regin::GprNzSp;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, ImmIn, McBits, mlir, ParseError, PrintError, Reg};

/// C.LUI：装入高位立即数，`lui rd, imm`
#[mlir::op(
    "riscv.c_lui",
    format = "` ` `[` `imm` `=` $imm `]` attr-dict `:` `->` type($rd)",
    mcfmt = "011 imm[5] rd:5 imm[4:0] 01",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CLui {
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: GprNzSp,
    /// 立即数
    pub imm: ImmIn<-32, 31, 1, true>,
}

impl<'a> AsmParse<'a> for CLui {
    const MNEMONICS: &'static [&'static str] = &["c.lui"];

    /// 立即数按 20 位无符号写（同 `lui`）：`0xFFFE0..=0xFFFFF` 即负数
    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.expect_lit("c.lui")?;
        let rd: GprNzSp = p.reg()?;
        p.expect(",")?;
        let v = asm_int(p)?;
        let v = if v >= 0x8_0000 { v - 0x10_0000 } else { v };
        let Some(imm) = McBits::from_bits(v) else { return p.err(format!("c.lui 编不出立即数 {v}")) };
        p.end_line()?;
        p.def_reg(rd.def_unit());
        Ok(Self { rd, imm, ..Self::default() })
    }
}

impl AsmPrint for CLui {
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        Ok(format!("c.lui {}, {}", self.rd.name_in("riscv.c_lui")?, self.imm.0 & 0xF_FFFF))
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_c, rejects_asm, rejects_c};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CLui>(&[("c.lui a1, 2", &[0x89, 0x65])]);
    }

    /// rd 为 x0 / sp、立即数为 0 不是 c.lui
    #[test]
    fn rejects() {
        rejects_c::<CLui>(&[0x6001, 0x6105]);
        rejects_asm::<CLui>(&["c.lui zero, 1", "c.lui sp, 1", "c.lui a0, 0", "c.lui a0, 32"]);
    }
}
