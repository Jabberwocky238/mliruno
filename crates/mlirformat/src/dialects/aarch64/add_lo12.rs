//! `aarch64.add_lo12`：ADD (immediate) 的 `:lo12:` 符号形式，`add <Xd|SP>, <Xn|SP>, :lo12:<symbol>`。
//!
//! - 编码同 `add_imm`（`sf 0 0 100010 0 imm12 Rn Rd`），imm12 先填 0，登记 fixup `add_lo12`，由 mlirtarget 成为重定位。
//! - 字段是符号而不是数，所以与 `add_imm` 分成两个 op；机器码只会读成 `add_imm`，本 op 没有解码模式。
//! - Rd、Rn 编号 31 为 SP；Rn 按 Rd 的位宽读。
//! - IR 文字：` %n, @foo+16 : !aarch64.x<1> -> !aarch64.x<0>`

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, Type, ValueId};

use super::branch::ADD_LO12;
use super::common::{asm_gpr, gpr_read, name, phys};
use super::reg::{Gpr, R31};
use super::symbol::Symbol;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// ADD (immediate)，`:lo12:` 符号
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AddLo12 {
    /// 操作数 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为 SP）
    pub rd: Gpr,
    /// 取低 12 位的符号
    pub sym: Symbol,
}

const OP: &str = "aarch64.add_lo12";

impl<'a> Op<'a> for AddLo12 {
    const NAME: &str = "add_lo12";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        OperationState { attrs: self.sym.attrs(), ..OperationState::default() }.operand(self.rn).result(self.rd.into())
    }
}

impl<'a> TryFrom<&Operation<'a>> for AddLo12 {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        if &**op.name() != OP {
            return Err(());
        }
        let (&[rn], [t]) = (op.operands(), op.result_types()) else { return Err(()) };
        Ok(Self { rn, rd: Gpr::try_from(t)?, sym: Symbol::from_attrs(op)?.ok_or(())? })
    }
}

impl<'a> IRParse<'a> for AddLo12 {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let rn = p.value(ssa)?;
        p.expect(",")?;
        let sym = Symbol::ir_parse(p)?;
        p.expect(":")?;
        let t = p.ty()?;
        p.typed(ssa, rn, t);
        p.expect("->")?;
        let Ok(rd) = Gpr::try_from(&p.ty()?) else { return p.err("结果必须是 !aarch64.x / !aarch64.w") };
        Ok(Self { rn, rd, sym })
    }
}

impl IRPrint for AddLo12 {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        format!(" {}, {} : {} -> {}", p.value(self.rn), self.sym.ir(), ssa.value_type(self.rn), Type::from(self.rd))
    }
}

impl<'a> AsmParse<'a> for AddLo12 {
    const MNEMONICS: &'static [&'static str] = &["add"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        if p.word()? != "add" {
            return p.err("不是 add");
        }
        let rd = asm_gpr(p, R31::Sp)?;
        p.expect(",")?;
        let rn = asm_gpr(p, R31::Sp)?;
        p.expect(",")?;
        p.expect(":lo12:")?;
        let sym = Symbol::asm_parse(p)?;
        if rd.wide != rn.wide {
            return p.err("寄存器位宽不一致");
        }
        p.end_line()?;
        let rn = p.read_reg(ssa, rn.unit(R31::Sp), rn.into());
        p.def_reg(rd.def_unit(R31::Sp));
        Ok(Self { rn, rd, sym })
    }
}

impl AsmPrint for AddLo12 {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        let rn = gpr_read(ssa, self.rn, self.rd.wide, OP)?;
        Ok(format!("add {}, {}, :lo12:{}", name(self.rd, R31::Sp, OP)?, name(rn, R31::Sp, OP)?, self.sym.asm()))
    }
}

impl<'a> MCParse<'a> for AddLo12 {
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("add_lo12 没有解码模式：机器码读作 add_imm")
    }
}

impl MCPrint for AddLo12 {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let rn = gpr_read(ssa, self.rn, self.rd.wide, OP)?;
        out.u32_le((self.rd.wide as u32) << 31 | 0x1100_0000 | phys(rn, OP)? << 5 | phys(self.rd, OP)?);
        out.fixup(0, ADD_LO12, Target::Symbol(self.sym.name.clone()), self.sym.addend);
        Ok(())
    }
}
