//! 无操作数的系统指令一族的共用实现：`ecall`、`ebreak`、`fence`、`fence.i`。不是 op。
//!
//! ```text
//! ecall    000000000000 00000 000 00000 1110011
//! ebreak   000000000001 00000 000 00000 1110011
//! fence    0000 pred succ 00000 000 00000 0001111      pred / succ：i o r w 四位
//! fence.i  000000000000 00000 001 00000 0001111
//! ```
//!
//! - `fence` 的 pred、succ 是属性；两者都是 `iorw` 时汇编只写 `fence`，都为空时写 `fence 0, 0`（按 llvm-mc）。
//! - IR 文字：` [pred = 3, succ = 3] : -> ()`；其余 ` : -> ()`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState};

use super::common::{IrParts, int, int_attr, ir_parse, ir_print};
use super::rvc::{self, Ops, Rvc};
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    pub(super) bits: u32,
    /// `fence`：带 pred / succ
    pub(super) fence: bool,
    /// 压缩形式（`ebreak` → `c.ebreak`）
    pub(super) rvc: &'static [Rvc],
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) pred: u8,
    pub(super) succ: u8,
    /// 压缩编码：`None` 随方言，`Some(false)` 不压，`Some(true)` 必须压
    pub(super) c: Option<bool>,
}

/// `iorw` 的字母，从高位到低位
const SET: [(char, u8); 4] = [('i', 8), ('o', 4), ('r', 2), ('w', 1)];

fn set_name(s: u8) -> String {
    if s == 0 {
        return String::from("0");
    }
    SET.iter().filter(|(_, b)| s & b != 0).map(|(c, _)| *c).collect()
}

fn parse_set(p: &mut AsmCursor<'_>) -> Result<u8, ParseError> {
    let w = p.word()?;
    if w == "0" {
        return Ok(0);
    }
    let mut s = 0;
    let mut last = 16;
    for c in w.chars() {
        let Some(&(_, b)) = SET.iter().find(|(l, _)| *l == c) else { return p.err(format!("`{w}` 不是 iorw 的组合")) };
        // 须按 i o r w 的次序、不重复
        if b >= last {
            return p.err(format!("`{w}` 应按 iorw 的次序书写"));
        }
        last = b;
        s |= b;
    }
    Ok(s)
}

impl Form {
    const fn mask(&self) -> u32 {
        if self.fence { 0xF00F_FFFF } else { 0xFFFF_FFFF }
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (self.mask() as u64, self.bits as u64)
    }

    fn cands(&self) -> Vec<(Rvc, Ops)> {
        self.rvc.iter().map(|&r| (r, Ops::default())).collect()
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let mut attrs = if self.fence { alloc::vec![int("pred", f.pred.into()), int("succ", f.succ.into())] } else { Vec::new() };
        attrs.extend(rvc::c_attr(f.c));
        OperationState { attrs, ..OperationState::default() }
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op || !op.operands().is_empty() || !op.results().is_empty() {
            return Err(());
        }
        let c = rvc::c_from_attrs(op)?;
        if !self.fence {
            return Ok(Fields { c, ..Fields::default() });
        }
        let get = |k| u8::try_from(int_attr(op, k)?).ok().filter(|v| *v < 16).ok_or(());
        Ok(Fields { pred: get("pred")?, succ: get("succ")?, c })
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let names: &[&str] = if self.fence { &["pred", "succ", "c"] } else { &["c"] };
        let IrParts { attrs, results, .. } = ir_parse(ssa, p, 0, names)?;
        if !results.is_empty() {
            return p.err("没有结果");
        }
        let c = rvc::c_from_ir(attrs[names.len() - 1]).or_else(|e| p.err(e))?;
        if !self.fence {
            return Ok(Fields { c, ..Fields::default() });
        }
        let get = |v: Option<i64>| v.and_then(|v| u8::try_from(v).ok()).filter(|v| *v < 16);
        match (get(attrs[0]), get(attrs[1])) {
            (Some(pred), Some(succ)) => Ok(Fields { pred, succ, c }),
            _ => p.err("应为 `pred`、`succ`（0..16）"),
        }
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut attrs: Vec<(&str, i64)> = if self.fence { alloc::vec![("pred", f.pred.into()), ("succ", f.succ.into())] } else { Vec::new() };
        attrs.extend(rvc::c_ir(f.c));
        ir_print(ssa, p, &[], None, &attrs, &[])
    }

    pub(super) fn asm_parse(&self, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        if let Some(r) = rvc::by_mnemonic(self.rvc, m) {
            r.asm_parse(p)?;
            return Ok(Fields { c: Some(true), ..Fields::default() });
        }
        if m != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let mut f = Fields::default();
        if self.fence {
            p.ws();
            let save = p.pos();
            if p.end_line().is_ok() {
                f = Fields { pred: 15, succ: 15, c: None };
            } else {
                p.reset(save);
                f.pred = parse_set(p)?;
                p.expect(",")?;
                f.succ = parse_set(p)?;
            }
        }
        p.end_line()?;
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields) -> Result<String, PrintError> {
        if f.c == Some(true) {
            return rvc::asm_text(self.op, &self.cands());
        }
        Ok(if self.fence && (f.pred, f.succ) != (15, 15) {
            format!("{} {}, {}", self.mnemonic, set_name(f.pred), set_name(f.succ))
        } else {
            String::from(self.mnemonic)
        })
    }

    pub(super) fn mc_parse(&self, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let word = p.peek_u64_le();
        let auto = if rvc::has_c(p.features()) { self.cands().iter().find_map(|(r, o)| r.encode(o)) } else { None };
        if rvc::is_compressed(word) {
            if !rvc::has_c(p.features()) {
                return p.err("压缩指令：方言没开 C 扩展");
            }
            let w = word as u16;
            if rvc::decode_any(self.rvc, w).is_none() {
                return p.err(format!("不是 {} 的压缩编码", self.mnemonic));
            }
            p.advance(2);
            return Ok(Fields { c: rvc::c_of(auto, Some(w)), ..Fields::default() });
        }
        let Some(w) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if w & self.mask() != self.bits {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let c = rvc::c_of(auto, None);
        Ok(if self.fence { Fields { pred: ((w >> 24) & 15) as u8, succ: ((w >> 20) & 15) as u8, c } } else { Fields { c, ..Fields::default() } })
    }

    pub(super) fn mc_print(&self, f: &Fields, out: &mut McOut) -> Result<(), PrintError> {
        if f.pred > 15 || f.succ > 15 {
            return Err(PrintError::new(format!("{}: pred / succ 超出 4 位", self.op)));
        }
        match rvc::choose(f.c, out.features(), self.op, &self.cands())? {
            Some(h) => out.u16_le(h),
            None => out.u32_le(self.bits | u32::from(f.pred) << 24 | u32::from(f.succ) << 20),
        }
        Ok(())
    }
}
