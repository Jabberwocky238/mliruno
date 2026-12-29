//! `aarch64.blr`：BLR，`blr <Xn>`（写 x30）。
//!
//! 编码与汇编 / 机器码的共用实现见 `branch_reg.rs`；可带隐式读写（调用参数 / 返回值所在的物理寄存器），见 `implicit.rs`。
//! IR 文字：` %n implicit(%a) : !aarch64.x<17>, !aarch64.x<0> -> !aarch64.x<30>, !aarch64.x<0>`

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Interners, Op, Operation, StaticSingleAssignment, ValueId};

use super::branch_reg::{Fields, Form};
use super::implicit::Implicit;
use super::reg::{DataReg, Gpr};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, McCursor, McOut, MCParse, MCPrint, ParseError, Printer, PrintError, Reg};

/// BLR
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Blr {
    /// 调用地址
    pub rn: ValueId,
    /// 隐式读（调用参数所在的物理寄存器）
    pub implicit_uses: Vec<ValueId>,
    /// 隐式写（返回值所在的物理寄存器）
    pub implicit_defs: Vec<DataReg>,
}

/// 返回地址寄存器
const LR: Gpr = Gpr::x(30);

const FORM: Form = Form { op: "aarch64.blr", mnemonic: "blr", opc: 1 };

impl From<Fields> for Blr {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, ..Self::default() }
    }
}

impl Blr {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn }
    }
}

impl Op for Blr {
    const NAME: &str = "blr";
    const DIALECT: &str = "aarch64";

    fn to_op(&self, itn: &Interners) -> Operation {
        Implicit::state(FORM.state(&self.fields(), itn), &self.implicit_uses, &self.implicit_defs, itn)
    }

    fn from_op(op: &Operation, itn: &Interners) -> Option<Self> {
        if itn.sym_str(op.name()) != FORM.op || !op.successors().is_empty() {
            return None;
        }
        let Implicit { uses, defs } = Implicit::from_op(op, itn, 1, 1)?;
        let (&[rn], &[lr]) = (op.operand_group(0), op.result_type_group(0)) else { return None };
        if Gpr::from_type(itn, lr) != Ok(LR) {
            return None;
        }
        Some(Self { rn, implicit_uses: uses, implicit_defs: defs })
    }
}

impl<'a> IRParse<'a> for Blr {
    fn ir_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let rn = p.value(ssa)?;
        let uses = Implicit::ir_parse_uses(ssa, p)?;
        let all: Vec<ValueId> = core::iter::once(rn).chain(uses.iter().copied()).collect();
        let (fixed, defs) = Implicit::ir_parse_types(ssa, p, &all, 1)?;
        if Gpr::from_type(ssa.cfg().interners(), fixed[0]) != Ok(LR) {
            return p.err("第一个结果必须是 !aarch64.x<30>");
        }
        Ok(Self { rn, implicit_uses: uses, implicit_defs: defs })
    }
}

impl IRPrint for Blr {
    fn ir_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let uses = Implicit::ir_print_uses(&self.implicit_uses, p);
        let types = Implicit::ir_print_types(ssa, &[self.rn], &self.implicit_uses, &[LR], &self.implicit_defs);
        alloc::format!(" {}{uses}{types}", p.value(self.rn))
    }
}

impl<'a> AsmParse<'a> for Blr {
    const MNEMONICS: &'static [&'static str] = &["blr"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Blr {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Blr {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Blr {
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
        check_asm_mc::<Blr>(&[("blr x17", 0xD63F_0220)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Blr>(&["blr w1", "blr sp"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Blr {}
impl crate::MemAccess for Blr {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(super::effects::call())
    }
}
