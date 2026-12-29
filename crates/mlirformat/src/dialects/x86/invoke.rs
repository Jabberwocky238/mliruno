//! `x86.invoke`：可能展开的调用（终结 op，同 aarch64 的 `aarch64.invoke`）：`call <symbol>` 或 `call <r64>`，正常返回落到
//! 布局上的下一块（`dest`，须紧接在后），展开时由展开器跳到落地块（`unwind`，见 [`LandingPad`](super::LandingPad)）。
//!
//! - 是调用也是终结 op：调用之后、跳转之前没有别的指令。
//! - 隐式读写同 `x86.call`；隐式写总含 rax / rdx（展开到落地块时那里是异常指针 / 选择子）。
//! - operand 分组：函数指针（0 或 1 个）、调用时的 rsp（经寄存器调用时 1 个）、隐式读、`dest` 的块参数、`unwind` 的块参数。
//! - 机器码同 `call rel32`（`E8`，fixup `plt32`）/ `call r64`（`FF /2`）；反汇编读成它们（这里不登记匹配）。
//! - IR 文字：` @foo implicit(%a) to ^bb1 unwind ^bb2 : !x86.r64<7> -> !x86.r64<0>, !x86.r64<2>`；
//!   间接调用为 ` %f, %rsp implicit(..) to .. unwind ..`（`%f`、`%rsp` 的类型排在最前）

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{AttrData, BlockId, Context, Interners, Op, Operation, Part, StaticSingleAssignment, Traits, Ty, ValueId};

use super::fixups::PLT32;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, McCursor, McOut, MCParse, MCPrint, ParseError, Printer, PrintError, Reg, Target};

/// 可能展开的调用
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Invoke {
    /// 被调函数（`rn` 为 `None` 时）
    pub callee: String,
    /// 经寄存器调用时的函数指针
    pub rn: Option<ValueId>,
    /// 经寄存器调用时的 rsp（隐式读）
    pub rsp: Option<ValueId>,
    /// 隐式读（调用参数所在的物理寄存器）
    pub implicit_uses: Vec<ValueId>,
    /// 隐式写（返回值所在的物理寄存器，及 rax / rdx）
    pub implicit_defs: Vec<Ty>,
    /// 正常返回（布局上的下一块）
    pub dest: BlockId,
    pub dest_args: Vec<ValueId>,
    /// 落地块
    pub unwind: BlockId,
    pub unwind_args: Vec<ValueId>,
}

const OP: &str = "x86.invoke";

impl Op for Invoke {
    const NAME: &str = "invoke";
    const DIALECT: &str = "x86";
    const TRAITS: &[&str] = &[Traits::IS_TERMINATOR];

    fn to_op(&self, itn: &Interners) -> Operation {
        let mut s = Operation::new(itn.sym(OP));
        if self.rn.is_none() {
            s.push_attr(itn.sym("symbol"), itn.attr(AttrData::SymbolRef(Box::from([itn.sym(&self.callee)]))));
        }
        s = s
            .with_operands(self.rn)
            .with_operands(self.rsp)
            .with_operands(self.implicit_uses.iter().copied())
            .with_operands(self.dest_args.iter().copied())
            .with_operands(self.unwind_args.iter().copied())
            .with_successor(self.dest)
            .with_successor(self.unwind);
        for &t in &self.implicit_defs {
            s = s.with_result(t);
        }
        s
    }

    fn from_op(op: &Operation, itn: &Interners) -> Option<Self> {
        if itn.sym_str(op.name()) != OP || op.successors().len() != 2 || op.group_sizes(Part::Operands).len() != 5 || op.group_sizes(Part::Results).len() != 1 {
            return None;
        }
        let one = |g: usize| match op.operand_group(g) {
            [] => Some(None),
            &[v] => Some(Some(v)),
            _ => None,
        };
        let (rn, rsp) = (one(0)?, one(1)?);
        let callee = match (rn, op.attr(itn, "symbol").map(|a| itn.attr_data(a))) {
            (Some(_), _) => String::new(),
            (None, Some(AttrData::SymbolRef(s))) if s.len() == 1 => String::from(itn.sym_str(s[0])),
            _ => return None,
        };
        Some(Self {
            callee,
            rn,
            rsp,
            implicit_uses: op.operand_group(2).to_vec(),
            implicit_defs: op.result_types().to_vec(),
            dest: op.successors()[0],
            dest_args: op.operand_group(3).to_vec(),
            unwind: op.successors()[1],
            unwind_args: op.operand_group(4).to_vec(),
        })
    }
}

impl<'a> IRParse<'a> for Invoke {
    fn ir_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let (callee, rn, rsp) = if p.at(b'%') {
            let f = p.value(ssa)?;
            p.expect(",")?;
            (String::new(), Some(f), Some(p.value(ssa)?))
        } else {
            (String::from(p.symbol()?), None, None)
        };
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
        let (dest, dest_args) = p.successor_args(ssa)?;
        if !p.eat_kw("unwind") {
            return p.err("应为 `unwind`");
        }
        let (unwind, unwind_args) = p.successor_args(ssa)?;
        p.expect(":")?;
        let operands: Vec<ValueId> = rn.into_iter().chain(rsp).chain(uses.iter().copied()).chain(dest_args.iter().copied()).chain(unwind_args.iter().copied()).collect();
        for (i, &v) in operands.iter().enumerate() {
            if i > 0 {
                p.expect(",")?;
            }
            let t = p.ty()?;
            p.typed(ssa, v, t);
        }
        p.expect("->")?;
        let defs = if p.eat("(") {
            p.expect(")")?;
            Vec::new()
        } else {
            p.types()?
        };
        Ok(Self { callee, rn, rsp, implicit_uses: uses, implicit_defs: defs, dest, dest_args, unwind, unwind_args })
    }
}

impl IRPrint for Invoke {
    fn ir_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let mut out = match (self.rn, self.rsp) {
            (Some(f), Some(sp)) => format!(" {}, {}", p.value(f), p.value(sp)),
            _ => format!(" @{}", self.callee),
        };
        if !self.implicit_uses.is_empty() {
            out.push_str(&format!(" implicit({})", p.values(&self.implicit_uses)));
        }
        out.push_str(&format!(" to {} unwind {}", p.successor_args(self.dest, &self.dest_args), p.successor_args(self.unwind, &self.unwind_args)));
        let itn = ssa.cfg().interners();
        let ts: Vec<String> =
            self.rn.iter().chain(&self.rsp).chain(&self.implicit_uses).chain(&self.dest_args).chain(&self.unwind_args).map(|&v| Printer::type_text(itn, ssa.value(v).ty())).collect();
        let rs: Vec<String> = self.implicit_defs.iter().map(|&t| Printer::type_text(itn, t)).collect();
        let rs = if rs.is_empty() { String::from("()") } else { rs.join(", ") };
        if ts.is_empty() {
            out.push_str(&format!(" : -> {rs}"));
        } else {
            out.push_str(&format!(" : {} -> {rs}", ts.join(", ")));
        }
        out
    }
}

/// 函数指针的物理寄存器号
fn target_reg(ssa: &StaticSingleAssignment<'_>, f: ValueId) -> Result<u8, PrintError> {
    Gpr::from_type(ssa.cfg().interners(), ssa.value(f).ty()).ok().and_then(|g| g.num).filter(|&n| n < 16).ok_or_else(|| PrintError::new(format!("{OP}: 函数指针不是已分配的通用寄存器")))
}

impl<'a> AsmParse<'a> for Invoke {
    /// 汇编里读成 `call`
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.err("x86.invoke 不从汇编读")
    }
}

impl AsmPrint for Invoke {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        const NAMES: [&str; 16] = ["rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi", "r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15"];
        Ok(match self.rn {
            Some(f) => format!("call {}", NAMES[usize::from(target_reg(ssa, f)?)]),
            None => format!("call {}", self.callee),
        })
    }
}

impl<'a> MCParse<'a> for Invoke {
    /// 机器码读成 `call`
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("x86.invoke 不从机器码读")
    }
}

impl MCPrint for Invoke {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        match self.rn {
            Some(f) => {
                let r = target_reg(ssa, f)?;
                if r >= 8 {
                    out.bytes(&[0x41]);
                }
                out.bytes(&[0xFF, 0xD0 | (r & 7)]);
            }
            None => {
                out.bytes(&[0xE8, 0, 0, 0, 0]);
                out.fixup(1, PLT32, Target::Symbol(self.callee.as_str().into()), 0);
            }
        }
        out.falls_to(self.dest);
        Ok(())
    }
}

impl crate::IRVerify for Invoke {}

/// 调用：访存不明
impl crate::MemAccess for Invoke {}
