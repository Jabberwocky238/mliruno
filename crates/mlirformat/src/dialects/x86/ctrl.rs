//! 调用与间接跳转一族的共用实现：`call`、`call_r`、`jmp_r`、`ret`。不是 op。
//!
//! ```text
//! call    E8 cd          目标是符号（fixup `plt32`）或已知位移（相对指令末尾）
//! call_r  FF /2（mod 11）读 64 位寄存器
//! jmp_r   FF /4（mod 11）间接跳转，终结 op，没有 successor
//! ret     C3             终结 op
//! ```
//!
//! - IR 文字：`call` ` @foo : -> ()` / ` [offset = 16] : -> ()`；`call_r` / `jmp_r` ` %r : !x86.r64<0> -> ()`；`ret` ` : -> ()`

use alloc::format;
use alloc::string::String;

use mlircontext::{Operation, OperationState, ValueId};

use super::common::{IrParts, Item, Slot, asm_gpr, at_gpr, gpr_read, ir_parse, ir_print, name, phys};
use super::enc::{Enc, Rm, modrm, patterns, prefix};
use super::fixups::PLT32;
use super::reg::{Gpr, Size};
use super::symbol::{PcRel, Symbol};
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// 一族中的成员
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Call,
    CallR,
    JmpR,
    Ret,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) kind: Kind,
}

/// 各成员共有的字段（不用的为默认值）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// `call` 的目标
    pub(super) target: PcRel,
    /// `call_r` / `jmp_r` 的目标寄存器
    pub(super) src: ValueId,
}

impl Form {
    const fn mnemonic(&self) -> &'static str {
        match self.kind {
            Kind::Call | Kind::CallR => "call",
            Kind::JmpR => "jmp",
            Kind::Ret => "ret",
        }
    }

    const fn digit(&self) -> u8 {
        if matches!(self.kind, Kind::CallR) { 2 } else { 4 }
    }

    pub(super) const fn patterns(&self) -> [(u64, u64); 4] {
        match self.kind {
            Kind::Call => [(0xFF, 0xE8); 4],
            Kind::Ret => [(0xFF, 0xC3); 4],
            _ => patterns(&[0xFF], true, Some(true), Some(self.digit())),
        }
    }

    const fn has_src(&self) -> bool {
        matches!(self.kind, Kind::CallR | Kind::JmpR)
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        match self.kind {
            Kind::Call => OperationState { attrs: f.target.attrs(), ..OperationState::default() },
            Kind::CallR | Kind::JmpR => OperationState::default().operand(f.src),
            Kind::Ret => OperationState::default(),
        }
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op || !op.results().is_empty() {
            return Err(());
        }
        let mut f = Fields::default();
        match (self.kind, op.operands()) {
            (Kind::Call, []) => f.target = PcRel::from_attrs(op)?,
            (Kind::CallR | Kind::JmpR, &[v]) => f.src = v,
            (Kind::Ret, []) => {}
            _ => return Err(()),
        }
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let mut f = Fields::default();
        if self.kind == Kind::Call {
            // ` @foo+8 : -> ()` 或 ` [offset = 16] : -> ()`
            if p.at(b'@') {
                f.target = PcRel::Symbol(Symbol::ir_parse(p)?);
                let IrParts { results, .. } = ir_parse(ssa, p, &[], &[])?;
                if !results.is_empty() {
                    return p.err("没有结果");
                }
            } else {
                let IrParts { attrs, results, .. } = ir_parse(ssa, p, &[], &["offset"])?;
                let (Some(o), true) = (attrs[0], results.is_empty()) else { return p.err("应为符号或属性 `offset`") };
                f.target = PcRel::Offset(o);
            }
            return Ok(f);
        }
        let slots: &[Slot] = if self.has_src() { &[Slot::Value] } else { &[] };
        let IrParts { values, results, .. } = ir_parse(ssa, p, slots, &[])?;
        if !results.is_empty() {
            return p.err("没有结果");
        }
        f.src = values.first().copied().flatten().unwrap_or_default();
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        match (self.kind, &f.target) {
            (Kind::Call, PcRel::Symbol(s)) => format!(" {}{}", s.ir(), ir_print(ssa, p, &[], &[], &[])),
            (Kind::Call, PcRel::Offset(o)) => ir_print(ssa, p, &[], &[("offset", *o)], &[]),
            (Kind::CallR | Kind::JmpR, _) => ir_print(ssa, p, &[Item::Value(f.src)], &[], &[]),
            (Kind::Ret, _) => ir_print(ssa, p, &[], &[], &[]),
        }
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic() {
            return p.err(format!("不是 {}", self.op));
        }
        let mut f = Fields::default();
        match self.kind {
            Kind::Call => {
                if at_gpr(p) {
                    return p.err("寄存器目标是 call_r");
                }
                f.target = PcRel::asm_parse(p)?;
                if let PcRel::Offset(o) = f.target
                    && i32::try_from(o).is_err()
                {
                    return p.err("位移超出 32 位");
                }
            }
            Kind::CallR | Kind::JmpR => {
                if !at_gpr(p) {
                    return p.err("应为寄存器");
                }
                let r = asm_gpr(p)?;
                if r.size != Size::Q {
                    return p.err("应为 64 位寄存器");
                }
                f.src = p.read_reg(ssa, r.unit(), r.into());
            }
            Kind::Ret => {}
        }
        p.end_line()?;
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        Ok(match self.kind {
            Kind::Call => format!("call {}", f.target.asm()),
            Kind::CallR | Kind::JmpR => format!("{} {}", self.mnemonic(), name(gpr_read(ssa, f.src, Size::Q, self.op)?, self.op)?),
            Kind::Ret => String::from("ret"),
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let b = p.peek_bytes();
        let mut f = Fields::default();
        match self.kind {
            Kind::Call => {
                if b.first() != Some(&0xE8) {
                    return p.err("不是 call 的编码");
                }
                let Some(rel) = super::enc::imm(&b[1..], 4) else { return p.err("字节不足") };
                f.target = PcRel::Offset(rel);
                p.advance(5);
            }
            Kind::Ret => {
                if b.first() != Some(&0xC3) {
                    return p.err("不是 ret 的编码");
                }
                p.advance(1);
            }
            Kind::CallR | Kind::JmpR => {
                let pre = prefix(b);
                if pre.p66 || pre.rex & 0xFE != 0x40 && pre.rex != 0 || b.get(pre.len) != Some(&0xFF) {
                    return p.err(format!("不是 {} 的编码", self.op));
                }
                let Some((digit, Rm::Reg(r), n)) = modrm(&b[pre.len + 1..], pre.rex) else { return p.err(format!("不是 {} 的编码", self.op)) };
                if digit != self.digit() {
                    return p.err(format!("不是 {} 的编码", self.op));
                }
                // REX 只能带 B 位，且只在 r8..r15 时出现
                if (pre.rex != 0) != (r >= 8) {
                    return p.err("多余的 REX 前缀");
                }
                p.advance(pre.len + 1 + n);
                let g = Gpr::q(r);
                f.src = p.read_reg(ssa, g.unit(), g.into());
            }
        }
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        match self.kind {
            Kind::Call => {
                out.bytes(&[0xE8]);
                match &f.target {
                    PcRel::Offset(o) => {
                        let v = i32::try_from(*o).map_err(|_| PrintError::new(format!("{}: 位移超出 32 位", self.op)))?;
                        out.bytes(&v.to_le_bytes());
                    }
                    PcRel::Symbol(s) => {
                        out.bytes(&[0; 4]);
                        out.fixup(1, PLT32, Target::Symbol(s.name.clone()), s.addend);
                    }
                }
                Ok(())
            }
            Kind::Ret => {
                out.bytes(&[0xC3]);
                Ok(())
            }
            Kind::CallR | Kind::JmpR => {
                let r = phys(gpr_read(ssa, f.src, Size::Q, self.op)?, self.op)?;
                let rm = Rm::Reg(r);
                Enc { opcode: &[0xFF], modrm: Some((self.digit(), &rm)), ..Enc::default() }.emit(out, self.op)
            }
        }
    }
}
