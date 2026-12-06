//! 块跳转一族的共用实现：`fallthrough`（伪 op）、`jmp_rel8` / `jmp_rel32`、`jcc_rel8` / `jcc_rel32`。不是 op。
//!
//! ```text
//! jmp_rel8   EB cb          jmp_rel32  E9 cd
//! jcc_rel8   70+cc cb       jcc_rel32  0F 80+cc cd
//! ```
//!
//! - 远近跳转是不同的 op（SPEC 6.9）：汇编里不带长度的 `jmp .L` 读成 rel32，`jmp short .L` 读成 rel8；
//!   改写由 mlirpass 的 branch-relax 做。目标块经 fixup（`rel8` / `rel32`，PC 为指令末尾）回填。
//! - `jcc` 的条件是属性 `cond`（0..16，同编码：o no b ae e ne be a s ns p np l ge le g），读一个 `!x86.eflags`；
//!   它有两个 successor：跳转目标、落空目标（必须是布局上的下一块）。
//! - successor operand：最后两个（`jmp` / `fallthrough` 为一个）operand 分组依次是各 successor 的块参数。
//! - IR 文字：` %flags [cond = 4] ^bb1(%a), ^bb2 : !x86.eflags, !x86.r64<0> -> ()`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, Operation, OperationState, Part, ValueId};

use super::common::{CONDS, check_flags, cond_from, int, int_attr};
use super::fixups::{REL8, REL32};
use super::reg::{EFLAGS_UNIT, Eflags};
use crate::{AsmCursor, AsmPrinter, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// 一族中的成员
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Fallthrough,
    Jmp,
    Jcc,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) kind: Kind,
    /// 位移 1 字节（否则 4 字节）
    pub(super) short: bool,
}

/// 各成员共有的字段（不用的为默认值）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// `jcc` 读的条件标志
    pub(super) flags: ValueId,
    pub(super) cond: u8,
    pub(super) dest: BlockId,
    pub(super) dest_args: Vec<ValueId>,
    /// 落空目标（`jmp` / `fallthrough` 没有）
    pub(super) fall: BlockId,
    pub(super) fall_args: Vec<ValueId>,
}

/// `j<cc>` 的全部助记符（含别名）
pub(super) const JCC_MNEMONICS: &[&str] = &[
    "jo", "jno", "jb", "jae", "je", "jne", "jbe", "ja", "js", "jns", "jp", "jnp", "jl", "jge", "jle", "jg", "jc", "jnae", "jnb", "jnc", "jz", "jnz",
    "jna", "jnbe", "jpe", "jpo", "jnge", "jnl", "jng", "jnle",
];

impl Form {
    /// 机器码读入的模式
    pub(super) const fn pattern(&self) -> (u64, u64) {
        match (self.kind, self.short) {
            (Kind::Fallthrough, _) => (0, 0),
            (Kind::Jmp, true) => (0xFF, 0xEB),
            (Kind::Jmp, false) => (0xFF, 0xE9),
            (Kind::Jcc, true) => (0xF0, 0x70),
            (Kind::Jcc, false) => (0xF0FF, 0x800F),
        }
    }

    const fn conditional(&self) -> bool {
        matches!(self.kind, Kind::Jcc)
    }

    /// （opcode 字节数，位移字节数）
    const fn layout(&self) -> (usize, usize) {
        match (self.kind, self.short) {
            (Kind::Jcc, false) => (2, 4),
            (_, true) => (1, 1),
            _ => (1, 4),
        }
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let mut s = OperationState::default();
        if self.conditional() {
            s = OperationState { attrs: vec![int("cond", f.cond.into())], ..s }.operand(f.flags);
        }
        s = s.operands(f.dest_args.iter().copied()).successor(f.dest);
        if self.conditional() {
            s = s.operands(f.fall_args.iter().copied()).successor(f.fall);
        }
        s
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op || !op.results().is_empty() {
            return Err(());
        }
        let n = if self.conditional() { 2 } else { 1 };
        let src = usize::from(self.conditional());
        if op.group_sizes(Part::Operands).len() != src + n || op.successors().len() != n {
            return Err(());
        }
        let mut f = Fields::default();
        if self.conditional() {
            let &[v] = op.operand_group(0) else { return Err(()) };
            f.flags = v;
            f.cond = u8::try_from(int_attr(op, "cond")?).ok().filter(|c| *c < 16).ok_or(())?;
        }
        f.dest = op.successors()[0];
        f.dest_args = op.operand_group(src).to_vec();
        if self.conditional() {
            f.fall = op.successors()[1];
            f.fall_args = op.operand_group(src + 1).to_vec();
        }
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let mut f = Fields::default();
        let mut values = Vec::new();
        if self.conditional() {
            f.flags = p.value(ssa)?;
            values.push(f.flags);
            p.expect("[")?;
            if !p.eat_kw("cond") {
                return p.err("应为属性 `cond`");
            }
            p.expect("=")?;
            let c = p.number::<u8>()?;
            if c >= 16 {
                return p.err("条件无效");
            }
            f.cond = c;
            p.expect("]")?;
        }
        let n = if self.conditional() { 2 } else { 1 };
        for i in 0..n {
            if i > 0 {
                p.expect(",")?;
            }
            let b = p.successor(ssa)?;
            let mut args = Vec::new();
            if p.eat("(") && !p.eat(")") {
                loop {
                    args.push(p.value(ssa)?);
                    if p.eat(")") {
                        break;
                    }
                    p.expect(",")?;
                }
            }
            values.extend_from_slice(&args);
            if i == 0 {
                (f.dest, f.dest_args) = (b, args);
            } else {
                (f.fall, f.fall_args) = (b, args);
            }
        }
        p.expect(":")?;
        for (i, &v) in values.iter().enumerate() {
            if i > 0 {
                p.expect(",")?;
            }
            let t = p.ty()?;
            p.typed(ssa, v, t);
        }
        p.expect("->")?;
        p.expect("(")?;
        p.expect(")")?;
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = String::new();
        let mut values = Vec::new();
        if self.conditional() {
            out.push_str(&format!(" {} [cond = {}]", p.value(f.flags), f.cond));
            values.push(f.flags);
        }
        let mut succ = vec![(f.dest, &f.dest_args)];
        if self.conditional() {
            succ.push((f.fall, &f.fall_args));
        }
        for (i, (b, args)) in succ.into_iter().enumerate() {
            out.push_str(if i == 0 { " " } else { ", " });
            out.push_str(&p.label(b));
            if !args.is_empty() {
                out.push_str(&format!("({})", p.values(args)));
            }
            values.extend_from_slice(args);
        }
        out.push_str(" :");
        for (i, v) in values.iter().enumerate() {
            out.push_str(if i == 0 { " " } else { ", " });
            out.push_str(&format!("{}", ssa.value_type(*v)));
        }
        out.push_str(" -> ()");
        out
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let mut f = Fields::default();
        match self.kind {
            Kind::Fallthrough => return p.err("fallthrough 不出现在汇编里"),
            Kind::Jmp if m == "jmp" => {}
            Kind::Jcc => {
                let Some(c) = m.strip_prefix('j').and_then(cond_from) else { return p.err(format!("不是 {}", self.op)) };
                f.cond = c;
                f.flags = p.read_reg(ssa, EFLAGS_UNIT, Eflags.into());
            }
            _ => return p.err(format!("不是 {}", self.op)),
        }
        p.ws();
        let save = p.pos();
        let short = p.word().is_ok_and(|w| w == "short");
        if !short {
            p.reset(save);
        }
        if short != self.short {
            return p.err(if self.short { "rel8 要写 short" } else { "带 short 的是 rel8" });
        }
        f.dest = p.label(ssa)?;
        if self.conditional() {
            f.fall = p.next_block(ssa);
        }
        p.end_line()?;
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>, pr: &AsmPrinter) -> Result<String, PrintError> {
        let short = if self.short { "short " } else { "" };
        Ok(match self.kind {
            Kind::Fallthrough => String::new(),
            Kind::Jmp => format!("jmp {short}{}", pr.label(f.dest)?),
            Kind::Jcc => {
                check_flags(ssa, f.flags, self.op)?;
                format!("j{} {short}{}", CONDS[usize::from(f.cond & 15)], pr.label(f.dest)?)
            }
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        if self.kind == Kind::Fallthrough {
            return p.err("fallthrough 没有编码");
        }
        let (m, v) = self.pattern();
        let b = p.peek_bytes();
        let (nop, ndisp) = self.layout();
        let len = nop + ndisp;
        if b.len() < len {
            return p.err("字节不足");
        }
        let mut w = [0u8; 8];
        w[..len.min(8)].copy_from_slice(&b[..len.min(8)]);
        if u64::from_le_bytes(w) & m != v {
            return p.err(format!("不是 {} 的编码", self.op));
        }
        let mut f = Fields::default();
        if self.conditional() {
            f.cond = b[nop - 1] & 15;
            f.flags = p.read_reg(ssa, EFLAGS_UNIT, Eflags.into());
        }
        let rel = super::enc::imm(&b[nop..], ndisp).unwrap_or(0);
        p.advance(len);
        f.dest = p.target(ssa, len as i64 + rel)?;
        if self.conditional() {
            f.fall = p.target(ssa, len as i64)?;
        }
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let (nop, ndisp) = self.layout();
        let bytes: Vec<u8> = match self.kind {
            Kind::Fallthrough => {
                out.falls_to(f.dest);
                return Ok(());
            }
            Kind::Jmp => vec![if self.short { 0xEB } else { 0xE9 }],
            Kind::Jcc => {
                check_flags(ssa, f.flags, self.op)?;
                let c = f.cond & 15;
                if self.short { vec![0x70 | c] } else { vec![0x0F, 0x80 | c] }
            }
        };
        out.bytes(&bytes);
        out.bytes(&vec![0; ndisp]);
        out.fixup(nop, if self.short { REL8 } else { REL32 }, Target::Block(f.dest), 0);
        if self.conditional() {
            out.falls_to(f.fall);
        }
        Ok(())
    }
}
