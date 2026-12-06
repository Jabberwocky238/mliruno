//! 栈操作一族的共用实现：`push`、`pop`（64 位寄存器）。不是 op。
//!
//! ```text
//! push  50+r（REX.B 选 r8..r15）     pop  58+r
//! ```
//!
//! - rsp 显式进出：`push` 读源寄存器与 rsp，结果是新的 rsp；`pop` 读 rsp，结果是目的寄存器与新的 rsp。
//! - IR 文字：`push` ` %src, %rsp : !x86.r64<5>, !x86.r64<4> -> !x86.r64<4>`；`pop` ` %rsp : !x86.r64<4> -> !x86.r64<5>, !x86.r64<4>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState, Type, ValueId};

use super::common::{IrParts, Item, Slot, asm_gpr, gpr_of, gpr_read, ir_parse, ir_print, name, phys};
use super::enc::Enc;
use super::reg::{Gpr, RSP, Size};
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) pop: bool,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// `push` 的源寄存器
    pub(super) src: ValueId,
    /// 进来的 rsp
    pub(super) rsp: ValueId,
    /// `pop` 的目的寄存器
    pub(super) rd: Gpr,
}

/// 新的 rsp 的类型
const SP: Gpr = Gpr::q(RSP);

impl Form {
    const fn mnemonic(&self) -> &'static str {
        if self.pop { "pop" } else { "push" }
    }

    const fn base(&self) -> u8 {
        if self.pop { 0x58 } else { 0x50 }
    }

    pub(super) const fn patterns(&self) -> [(u64, u64); 2] {
        [(0xF8, self.base() as u64), (0xF8FF, (self.base() as u64) << 8 | 0x41)]
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        if self.pop {
            OperationState::default().operand(f.rsp).result(f.rd.into()).result(SP.into())
        } else {
            OperationState::default().operand(f.src).operand(f.rsp).result(SP.into())
        }
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let sp_ok = |t: &Type<'_>| Gpr::try_from(t).is_ok_and(|g| g == SP);
        match (self.pop, op.operands(), op.result_types()) {
            (true, &[rsp], [rd, sp]) if sp_ok(sp) => Ok(Fields { rsp, rd: Gpr::try_from(rd)?, ..Fields::default() }),
            (false, &[src, rsp], [sp]) if sp_ok(sp) => Ok(Fields { src, rsp, ..Fields::default() }),
            _ => Err(()),
        }
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let slots: &[Slot] = if self.pop { &[Slot::Value] } else { &[Slot::Value, Slot::Value] };
        let IrParts { values, results, .. } = ir_parse(ssa, p, slots, &[])?;
        let v: Vec<ValueId> = values.into_iter().flatten().collect();
        let sp_ok = |t: &Type<'_>| Gpr::try_from(t).is_ok_and(|g| g == SP);
        match (self.pop, v.as_slice(), results.as_slice()) {
            (true, &[rsp], [rd, sp]) if sp_ok(sp) => match Gpr::try_from(rd) {
                Ok(rd) => Ok(Fields { rsp, rd, ..Fields::default() }),
                Err(()) => p.err("结果应为通用寄存器与 rsp"),
            },
            (false, &[src, rsp], [sp]) if sp_ok(sp) => Ok(Fields { src, rsp, ..Fields::default() }),
            _ => p.err("结果应含新的 rsp（!x86.r64<4>）"),
        }
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        if self.pop {
            ir_print(ssa, p, &[Item::Value(f.rsp)], &[], &[f.rd.into(), SP.into()])
        } else {
            ir_print(ssa, p, &[Item::Value(f.src), Item::Value(f.rsp)], &[], &[SP.into()])
        }
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic() {
            return p.err(format!("不是 {}", self.mnemonic()));
        }
        let r = asm_gpr(p)?;
        if r.size != Size::Q {
            return p.err("只做 64 位寄存器");
        }
        if self.pop && r.num == Some(RSP) {
            return p.err("pop rsp 暂不支持");
        }
        p.end_line()?;
        let mut f = Fields::default();
        if !self.pop {
            f.src = p.read_reg(ssa, r.unit(), r.into());
        }
        f.rsp = p.read_reg(ssa, SP.unit(), SP.into());
        if self.pop {
            f.rd = r;
            p.def_reg(Some(r.unit()));
        }
        p.def_reg(Some(SP.unit()));
        Ok(f)
    }

    fn reg(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Gpr, PrintError> {
        if gpr_of(ssa, f.rsp, self.op)?.num != Some(RSP) {
            return Err(PrintError::new(format!("{}: 第二个 operand 须是 rsp", self.op)));
        }
        if self.pop { Ok(f.rd) } else { gpr_read(ssa, f.src, Size::Q, self.op) }
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        Ok(format!("{} {}", self.mnemonic(), name(self.reg(f, ssa)?, self.op)?))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let b = p.peek_bytes();
        let (rex, at) = if b.first() == Some(&0x41) { (8, 1) } else { (0, 0) };
        let Some(&o) = b.get(at) else { return p.err("字节不足") };
        if o & 0xF8 != self.base() {
            return p.err(format!("不是 {} 的编码", self.mnemonic()));
        }
        let r = Gpr::q((o & 7) | rex);
        if self.pop && r.num == Some(RSP) {
            return p.err("pop rsp 暂不支持");
        }
        p.advance(at + 1);
        let mut f = Fields::default();
        if !self.pop {
            f.src = p.read_reg(ssa, r.unit(), r.into());
        }
        f.rsp = p.read_reg(ssa, SP.unit(), SP.into());
        if self.pop {
            f.rd = r;
            p.def_reg(Some(r.unit()));
        }
        p.def_reg(Some(SP.unit()));
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let r = phys(self.reg(f, ssa)?, self.op)?;
        let opcode = [self.base()];
        Enc { opcode: &opcode, plus: Some(r), ..Enc::default() }.emit(out, self.op)
    }
}
