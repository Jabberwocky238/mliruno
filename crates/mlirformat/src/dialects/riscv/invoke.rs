//! `riscv.invoke`：可能展开的调用（终结 op，同 `aarch64.invoke`）：`call <symbol>`（`auipc` + `jalr`）或 `jalr ra, 0(<rs1>)`，
//! 正常返回落到布局上的下一块（`dest`，须紧接在后），展开时由展开器跳到落地块（`unwind`，见 [`LandingPad`](super::LandingPad)）。
//!
//! - 是调用也是终结 op：调用之后、跳转之前没有别的指令。
//! - 写 ra 与隐式写（返回值所在的物理寄存器，总含 a0 / a1：展开到落地块时那里是异常指针 / 选择子）；隐式读调用参数所在的物理寄存器。
//! - operand 分组：函数指针（0 或 1 个）、隐式读、`dest` 的块参数、`unwind` 的块参数。
//! - 机器码同 `riscv.call` / `riscv.jalr`（这里直接用它们的编码）；反汇编读成它们（这里不登记匹配）。
//! - IR 文字：` @foo implicit(%a) to ^bb1 unwind ^bb2 : !riscv.x<10> -> !riscv.x<1>, !riscv.x<10>, !riscv.x<11>`；
//!   间接调用为 ` %f implicit(..) to .. unwind ..`（`%f` 的类型排在最前）

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, Op, Operation, OperationState, Part, Traits, Type, ValueId};

use super::reg::{AnyReg, Gpr};
use super::symbol::{Lo12, Symbol};
use super::{Call, Jalr};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// 可能展开的调用
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Invoke {
    /// 被调函数（`rn` 为 `None` 时）
    pub callee: Symbol,
    /// 经寄存器调用（`blr`）时的函数指针
    pub rn: Option<ValueId>,
    /// 隐式读（调用参数所在的物理寄存器）
    pub implicit_uses: Vec<ValueId>,
    /// 隐式写（返回值所在的物理寄存器）
    pub implicit_defs: Vec<AnyReg>,
    /// 正常返回（布局上的下一块）
    pub dest: BlockId,
    pub dest_args: Vec<ValueId>,
    /// 落地块
    pub unwind: BlockId,
    pub unwind_args: Vec<ValueId>,
}

const OP: &str = "riscv.invoke";
/// 返回地址寄存器
const LR: Gpr = Gpr::RA;

impl<'a> Op<'a> for Invoke {
    const NAME: &str = "invoke";
    const DIALECT: &str = "riscv";
    const TRAITS: &[&str] = &[Traits::IS_TERMINATOR];

    fn state(&self) -> OperationState<'a> {
        let attrs = if self.rn.is_some() { Vec::new() } else { self.callee.attrs() };
        OperationState { attrs, ..OperationState::default() }
            .operands(self.rn)
            .operands(self.implicit_uses.iter().copied())
            .operands(self.dest_args.iter().copied())
            .operands(self.unwind_args.iter().copied())
            .result(LR.into())
            .results(self.implicit_defs.iter().map(|&r| Type::from(r)))
            .successor(self.dest)
            .successor(self.unwind)
    }
}

impl<'a> TryFrom<&Operation<'a>> for Invoke {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        if &**op.name() != OP || op.successors().len() != 2 || op.group_sizes(Part::Operands).len() != 4 || op.group_sizes(Part::Results).len() != 2 {
            return Err(());
        }
        let rn = match op.operand_group(0) {
            [] => None,
            &[f] => Some(f),
            _ => return Err(()),
        };
        if Gpr::try_from(&op.result_types()[0]) != Ok(LR) {
            return Err(());
        }
        let defs = op.result_types()[op.group_range(Part::Results, 1)]
            .iter()
            .map(AnyReg::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        let callee = if rn.is_some() { Symbol::default() } else { Symbol::from_attrs(op)?.ok_or(())? };
        Ok(Self {
            callee,
            rn,
            implicit_uses: op.operand_group(1).to_vec(),
            implicit_defs: defs,
            dest: op.successors()[0],
            dest_args: op.operand_group(2).to_vec(),
            unwind: op.successors()[1],
            unwind_args: op.operand_group(3).to_vec(),
        })
    }
}

/// 读 `^bb(%a, ..)`（块参数可省）
fn parse_succ<'a>(ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<(BlockId, Vec<ValueId>), ParseError> {
    let b = p.successor(ssa)?;
    let mut args = Vec::new();
    if p.eat("(") && !p.eat(")") {
        loop {
            args.push(p.value(ssa)?);
            if !p.eat(",") {
                break;
            }
        }
        p.expect(")")?;
    }
    Ok((b, args))
}

impl<'a> IRParse<'a> for Invoke {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let (callee, rn) = if p.at(b'%') { (Symbol::default(), Some(p.value(ssa)?)) } else { (Symbol::ir_parse(p)?, None) };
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
        if !p.eat_kw("to") {
            return p.err("应为 `to`");
        }
        let (dest, dest_args) = parse_succ(ssa, p)?;
        if !p.eat_kw("unwind") {
            return p.err("应为 `unwind`");
        }
        let (unwind, unwind_args) = parse_succ(ssa, p)?;
        p.expect(":")?;
        let operands: Vec<ValueId> = rn.into_iter().chain(uses.iter().copied()).chain(dest_args.iter().copied()).chain(unwind_args.iter().copied()).collect();
        for (i, &v) in operands.iter().enumerate() {
            if i > 0 {
                p.expect(",")?;
            }
            let t = p.ty()?;
            p.typed(ssa, v, t);
        }
        p.expect("->")?;
        let results = p.types()?;
        let Some((lr, rest)) = results.split_first() else { return p.err("第一个结果必须是 !riscv.x<1>") };
        if Gpr::try_from(lr) != Ok(LR) {
            return p.err("第一个结果必须是 !riscv.x<1>");
        }
        let Ok(defs) = rest.iter().map(AnyReg::try_from).collect::<Result<Vec<_>, _>>() else {
            return p.err("隐式写的结果须为物理寄存器");
        };
        Ok(Self { callee, rn, implicit_uses: uses, implicit_defs: defs, dest, dest_args, unwind, unwind_args })
    }
}

impl IRPrint for Invoke {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = match self.rn {
            Some(f) => format!(" {}", p.value(f)),
            None => format!(" {}", self.callee.ir()),
        };
        if !self.implicit_uses.is_empty() {
            out.push_str(&format!(" implicit({})", p.values(&self.implicit_uses)));
        }
        let succ = |b: BlockId, args: &[ValueId]| if args.is_empty() { p.label(b) } else { format!("{}({})", p.label(b), p.values(args)) };
        out.push_str(&format!(" to {} unwind {}", succ(self.dest, &self.dest_args), succ(self.unwind, &self.unwind_args)));
        let ts: Vec<String> = self.rn.iter().chain(&self.implicit_uses).chain(&self.dest_args).chain(&self.unwind_args).map(|&v| format!("{}", ssa.value(v).ty())).collect();
        let mut rs = alloc::vec![format!("{}", Type::from(LR))];
        rs.extend(self.implicit_defs.iter().map(|&r| format!("{}", Type::from(r))));
        if ts.is_empty() {
            out.push_str(&format!(" : -> {}", rs.join(", ")));
        } else {
            out.push_str(&format!(" : {} -> {}", ts.join(", "), rs.join(", ")));
        }
        out
    }
}

/// 同样编码的普通调用（`riscv.call` / `riscv.jalr`）
fn as_call(i: &Invoke) -> Result<Call, Jalr> {
    match i.rn {
        None => Ok(Call { target: i.callee.clone(), implicit_uses: i.implicit_uses.clone(), implicit_defs: i.implicit_defs.clone() }),
        Some(rs1) => Err(Jalr { rs1, rd: LR, offset: Lo12::Imm(0), implicit_uses: i.implicit_uses.clone(), implicit_defs: i.implicit_defs.clone() }),
    }
}

impl<'a> AsmParse<'a> for Invoke {
    /// 汇编里读成 `call` / `jalr`
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.err("riscv.invoke 不从汇编读")
    }
}

impl AsmPrint for Invoke {
    fn asm_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        match as_call(self) {
            Ok(c) => c.asm_print(ctx, ssa, p),
            Err(j) => j.asm_print(ctx, ssa, p),
        }
    }
}

impl<'a> MCParse<'a> for Invoke {
    /// 机器码读成 `call` / `jalr`
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("riscv.invoke 不从机器码读")
    }
}

impl MCPrint for Invoke {
    fn mc_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        match as_call(self) {
            Ok(c) => c.mc_print(ctx, ssa, out)?,
            Err(j) => j.mc_print(ctx, ssa, out)?,
        }
        out.falls_to(self.dest);
        Ok(())
    }
}

impl crate::IRVerify for Invoke {}

/// 调用：访存不明
impl crate::MemAccess for Invoke {}
