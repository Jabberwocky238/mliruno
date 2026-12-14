//! `aarch64.invoke`：可能展开的调用（终结 op，同 LLVM 的 `invoke` / Cranelift 的 `try_call`）：`bl <symbol>` 或
//! `blr <Xn>`，正常返回落到布局上的下一块（`dest`，须紧接在后），展开时由展开器跳到落地块（`unwind`，见
//! [`LandingPad`](super::LandingPad)）。
//!
//! - 是调用也是终结 op：调用之后、跳转之前没有别的指令，分配器的搬运不会落在两者之间（展开器从调用返回点直接到落地块）。
//! - 写 x30 与隐式写（返回值所在的物理寄存器，见 `implicit.rs`）；隐式读调用参数所在的物理寄存器。
//! - operand 分组：函数指针（0 或 1 个）、隐式读、`dest` 的块参数、`unwind` 的块参数。
//! - 机器码同 `bl` / `blr`；反汇编读成它们（这里不登记匹配）。目标文件的调用点表（`.gcc_except_table`）取这条指令的范围
//!   与落地块的偏移。
//! - IR 文字：` @foo implicit(%a) to ^bb1 unwind ^bb2 : !aarch64.x<0> -> !aarch64.x<30>, !aarch64.x<0>`；
//!   间接调用为 ` %f implicit(..) to .. unwind ..`（`%f` 的类型排在最前）

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, Op, Operation, OperationState, Part, Traits, Type, ValueId};

use super::branch::CALL26;
use super::common::phys;
use super::reg::{DataReg, Gpr};
use super::symbol::PcRel;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// 可能展开的调用
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Invoke {
    /// 被调函数（`rn` 为 `None` 时）
    pub callee: PcRel,
    /// 经寄存器调用（`blr`）时的函数指针
    pub rn: Option<ValueId>,
    /// 隐式读（调用参数所在的物理寄存器）
    pub implicit_uses: Vec<ValueId>,
    /// 隐式写（返回值所在的物理寄存器）
    pub implicit_defs: Vec<DataReg>,
    /// 正常返回（布局上的下一块）
    pub dest: BlockId,
    pub dest_args: Vec<ValueId>,
    /// 落地块
    pub unwind: BlockId,
    pub unwind_args: Vec<ValueId>,
}

const OP: &str = "aarch64.invoke";
const BL: u32 = 0x9400_0000;
const BLR: u32 = 0xD63F_0000;
/// 返回地址寄存器
const LR: Gpr = Gpr::x(30);

impl<'a> Op<'a> for Invoke {
    const NAME: &str = "invoke";
    const DIALECT: &str = "aarch64";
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
            .map(|t| DataReg::try_from(t).ok().filter(|r| r.num().is_some()).ok_or(()))
            .collect::<Result<Vec<_>, _>>()?;
        let callee = if rn.is_some() { PcRel::default() } else { PcRel::from_attrs(op)? };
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
        let (callee, rn) = if p.at(b'%') { (PcRel::default(), Some(p.value(ssa)?)) } else { (PcRel::ir_parse(p)?, None) };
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
        let Some((lr, rest)) = results.split_first() else { return p.err("第一个结果必须是 !aarch64.x<30>") };
        if Gpr::try_from(lr) != Ok(LR) {
            return p.err("第一个结果必须是 !aarch64.x<30>");
        }
        let Ok(defs) = rest.iter().map(|t| DataReg::try_from(t).ok().filter(|r| r.num().is_some()).ok_or(())).collect::<Result<Vec<_>, _>>() else {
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

/// 函数指针的寄存器
fn target_reg(ssa: &SsaCfg<'_>, f: ValueId) -> Result<Gpr, PrintError> {
    Gpr::try_from(ssa.value(f).ty() as &Type<'_>).map_err(|()| PrintError::new(format!("{OP}: 函数指针不是通用寄存器")))
}

impl<'a> AsmParse<'a> for Invoke {
    /// 汇编里读成 `bl` / `blr`
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.err("aarch64.invoke 不从汇编读")
    }
}

impl AsmPrint for Invoke {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        Ok(match self.rn {
            Some(f) => format!("blr x{}", phys(target_reg(ssa, f)?, OP)?),
            None => format!("bl {}", self.callee.asm()),
        })
    }
}

impl<'a> MCParse<'a> for Invoke {
    /// 机器码读成 `bl` / `blr`
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("aarch64.invoke 不从机器码读")
    }
}

impl MCPrint for Invoke {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        match (self.rn, &self.callee) {
            (Some(f), _) => out.u32_le(BLR | phys(target_reg(ssa, f)?, OP)? << 5),
            (None, PcRel::Symbol(s)) => {
                out.u32_le(BL);
                out.fixup(0, CALL26, Target::Symbol(s.name.clone()), s.addend);
            }
            (None, PcRel::Offset(_)) => return Err(PrintError::new(format!("{OP}: 被调函数应是符号"))),
        }
        out.falls_to(self.dest);
        Ok(())
    }
}

impl crate::IRVerify for Invoke {}

/// 调用：访存不明
impl crate::MemAccess for Invoke {}
