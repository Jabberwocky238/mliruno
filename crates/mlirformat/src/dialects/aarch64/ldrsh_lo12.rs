//! `aarch64.ldrsh_lo12`：LDRSH (immediate) 的 `:lo12:` 符号偏移形式，`ldrsh <Rt>, [<Xn|SP>, :lo12:<symbol>]`。
//!
//! 编码与共用实现见 `ldst_lo12.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::ldst_lo12::{Fields, Form};
use super::ldst_imm::Variant;
use super::reg::Gpr;
use super::symbol::Symbol;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// LDRSH，`:lo12:` 符号偏移
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LdrshLo12 {
    /// 结果 Rt 的寄存器（编号 31 为零寄存器）
    pub rt: Gpr,
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 偏移取低 12 位的符号
    pub sym: Symbol,
}

const FORM: Form = Form { op: "aarch64.ldrsh_lo12", mnemonic: "ldrsh", store: false, variants: &[Variant { size: 1, opc: 2, wide: true }, Variant { size: 1, opc: 3, wide: false }] };

impl From<Fields> for LdrshLo12 {
    fn from(f: Fields) -> Self {
        Self { rt: f.rt, rn: f.rn, sym: f.sym }
    }
}

impl LdrshLo12 {
    fn fields(&self) -> Fields {
        Fields { rt: self.rt, rn: self.rn, sym: self.sym.clone(), ..Fields::default() }
    }
}

impl<'a> Op<'a> for LdrshLo12 {
    const NAME: &str = "ldrsh_lo12";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for LdrshLo12 {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for LdrshLo12 {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for LdrshLo12 {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for LdrshLo12 {
    const MNEMONICS: &'static [&'static str] = &["ldrsh"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for LdrshLo12 {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for LdrshLo12 {
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("没有解码模式：机器码读作数值偏移形式")
    }
}

impl MCPrint for LdrshLo12 {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}
