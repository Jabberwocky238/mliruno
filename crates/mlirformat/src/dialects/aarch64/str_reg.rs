//! `aarch64.str_reg`：存数（寄存器偏移），`str <Rt>, [<Xn|SP>, <Rm>{, <extend> {#amount}}]`。
//!
//! 编码与共用实现见 `ldst_reg.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::ldst_imm::Access;
use super::ldst_reg::{Fields, Form};
use super::reg::{DataKind, FpSize};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::{Checked, Encodable};

/// STR（寄存器偏移）
#[mlir::op(
    "aarch64.str_reg",
    format = "$rt `,` $rn `,` $rm ` ` `[` `kind` `=` $kind `,` `option` `=` $option `]` (`shift` $shift^)? attr-dict `:` type($rt) `,` type($rn) `,` type($rm) `->` `(` `)`",
    traits(CustomMemAccess, Fits())
)]
#[derive(PartialEq)]
pub struct StrReg {
    /// 存入的数据 Rt（通用寄存器编号 31 为零寄存器），按 `kind` 读
    #[dtype(reg = DataReg)]
    pub rt: ValueId,
    /// 数据寄存器的种类与宽度
    pub kind: DataKind,
    /// 基址 Rn（编号 31 为 SP）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 偏移 Rm（编号 31 为零寄存器），按 option 以 W 或 X 读
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    /// 扩展方式：2 uxtw、3 lsl、6 sxtw、7 sxtx
    pub option: u8,
    /// 偏移再左移访问大小的 log2 位（S）
    pub shift: bool,
}

const FORM: Form = Form {
    op: "aarch64.str_reg",
    mnemonic: "str",
    store: true,
    variants: &[Access { size: 2, opc: 0, kind: DataKind::W }, Access { size: 3, opc: 0, kind: DataKind::X }, Access { size: 2, opc: 0, kind: DataKind::Fp(FpSize::S) }, Access { size: 3, opc: 0, kind: DataKind::Fp(FpSize::D) }, Access { size: 0, opc: 2, kind: DataKind::Fp(FpSize::Q) }, Access { size: 1, opc: 0, kind: DataKind::Fp(FpSize::H) }],
};

impl From<Fields> for StrReg {
    fn from(f: Fields) -> Self {
        Self {
            rt: f.data,
            kind: f.kind,
            rn: f.rn,
            rm: f.rm,
            option: f.option,
            shift: f.shift,
            ..Self::default()
        }
    }
}

impl StrReg {
    fn fields(&self) -> Fields {
        Fields {
            data: self.rt,
            kind: self.kind,
            rn: self.rn,
            rm: self.rm,
            option: self.option,
            shift: self.shift,
            ..Fields::default()
        }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<StrReg>;

impl Checked for StrReg {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for StrReg {
    const MNEMONICS: &'static [&'static str] = &["str"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for StrReg {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for StrReg {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1), FORM.pattern(2), FORM.pattern(3), FORM.pattern(4), FORM.pattern(5)];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for StrReg {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<StrReg>(&[("str x0, [x1, x2, lsl #3]", 0xF822_7820), ("str w0, [x1, w2, uxtw #2]", 0xB822_5820), ("str s0, [x1, x2, lsl #2]", 0xBC22_7820), ("str d0, [x1, x2]", 0xFC22_6820), ("str h0, [x1, x2, lsl #1]", 0x7C22_7820), ("str q0, [x1, x2, lsl #4]", 0x3CA2_7820)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<StrReg>(&["str x0, [x1, x2, uxtx #0]", "str x0, [x1, w2]", "str x0, [x1, x2, lsl #5]", "str x0, [w1, x2]"]);
    }
}
impl crate::MemAccess for StrReg {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.mem_access(&self.fields()))
    }
}
