//! 调用一族（`bl`、`blr`）的隐式读写，同 LLVM MIR 的 `implicit $x0` / `implicit-def $x0`。不是 op。
//!
//! - 隐式读：调用参数所在的物理寄存器，是 operand 的最后一组；IR 写在显式 operand 之后：` implicit(%a, %b)`，
//!   类型跟在显式 operand 的类型之后。
//! - 隐式写：返回值所在的物理寄存器，是结果的最后一组，跟在链接寄存器 x30 之后；类型须为物理寄存器（[`DataReg`]）。
//! - 汇编与机器码不打印，读汇编 / 机器码得到空。
//! - `ret` 的隐式读由 op 宏生成（`ret.rs` 的 `implicit` 字段），写法相同。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, Operation, Part, StaticSingleAssignment, Ty, ValueId};

use super::reg::{DataReg, Gpr};
use crate::{Cursor, ParseError, Printer, Reg};

/// 隐式读写
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Implicit {
    pub(super) uses: Vec<ValueId>,
    pub(super) defs: Vec<DataReg>,
}

/// 物理寄存器（有编号的通用 / 浮点寄存器）
pub(super) fn phys_reg(itn: &Interners, t: Ty) -> Option<DataReg> {
    DataReg::from_type(itn, t).ok().filter(|r| r.num().is_some())
}

impl Implicit {
    /// 在显式 operand / 结果之后各添一组
    pub(super) fn state(s: Operation, uses: &[ValueId], defs: &[DataReg], itn: &Interners) -> Operation {
        s.with_operands(uses.iter().copied()).with_results(defs.iter().map(|&r| r.ty(itn)))
    }

    /// 读回：显式 operand 有 `uses` 组、显式结果有 `defs` 组，各自后面恰好再有一组
    pub(super) fn from_op(op: &Operation, itn: &Interners, uses: usize, defs: usize) -> Option<Self> {
        if op.group_sizes(Part::Operands).len() != uses + 1 || op.group_sizes(Part::Results).len() != defs + 1 {
            return None;
        }
        Some(Self {
            uses: op.operand_group(uses).to_vec(),
            defs: op.result_type_group(defs).iter().map(|&t| phys_reg(itn, t)).collect::<Option<_>>()?,
        })
    }

    /// 读 ` implicit(%a, %b)`（可省）
    pub(super) fn ir_parse_uses<'a>(ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Vec<ValueId>, ParseError> {
        let mut uses = Vec::new();
        if p.eat("implicit") {
            p.expect("(")?;
            if !p.eat(")") {
                loop {
                    uses.push(p.value(ssa)?);
                    if !p.eat(",") {
                        break;
                    }
                }
                p.expect(")")?;
            }
        }
        Ok(uses)
    }

    /// 读 `: ta, tb -> tr, td..`：`operands` 依次标上类型，结果的前 `fixed` 个交给调用方，其余作为隐式写
    pub(super) fn ir_parse_types<'a>(
        ssa: &mut StaticSingleAssignment<'_>,
        p: &mut Cursor<'_, 'a>,
        operands: &[ValueId],
        fixed: usize,
    ) -> Result<(Vec<Ty>, Vec<DataReg>), ParseError> {
        p.expect(":")?;
        for (i, &v) in operands.iter().enumerate() {
            if i > 0 {
                p.expect(",")?;
            }
            let t = p.ty()?;
            p.typed(ssa, v, t);
        }
        p.expect("->")?;
        let mut results = if p.eat("(") {
            p.expect(")")?;
            Vec::new()
        } else {
            p.types()?
        };
        if results.len() < fixed {
            return p.err(format!("应至少有 {fixed} 个结果"));
        }
        let rest = results.split_off(fixed);
        let Some(defs) = rest.iter().map(|&t| phys_reg(ssa.cfg().interners(), t)).collect::<Option<Vec<_>>>() else {
            return p.err("隐式写的结果须为物理寄存器");
        };
        Ok((results, defs))
    }

    /// 打印 ` implicit(..)`（没有隐式读时为空）
    pub(super) fn ir_print_uses(uses: &[ValueId], p: &Printer<'_>) -> String {
        if uses.is_empty() {
            return String::new();
        }
        let vs: Vec<String> = uses.iter().map(|&v| p.value(v)).collect();
        format!(" implicit({})", vs.join(", "))
    }

    /// 打印 ` : ta, tb -> tr, td..`
    pub(super) fn ir_print_types(ssa: &StaticSingleAssignment<'_>, operands: &[ValueId], uses: &[ValueId], fixed: &[Gpr], defs: &[DataReg]) -> String {
        let itn = ssa.cfg().interners();
        let ts: Vec<String> = operands.iter().chain(uses).map(|&v| Printer::type_text(itn, ssa.value(v).ty())).collect();
        let mut rs: Vec<String> = fixed.iter().map(|&r| Printer::type_text(itn, r.ty(itn))).collect();
        rs.extend(defs.iter().map(|&r| Printer::type_text(itn, r.ty(itn))));
        let rs = if rs.is_empty() { String::from("()") } else { rs.join(", ") };
        if ts.is_empty() { format!(" : -> {rs}") } else { format!(" : {} -> {rs}", ts.join(", ")) }
    }
}
