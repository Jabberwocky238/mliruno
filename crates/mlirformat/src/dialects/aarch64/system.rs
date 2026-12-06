//! 无操作数的系统指令一族的共用实现：`hint`（`nop`/`yield`/`wfe`/`wfi`/`sev`/`sevl`/`dgh`/`csdb` 别名）、
//! 屏障 `dmb`/`dsb`/`isb`、异常类 `svc`/`hvc`/`smc`/`brk`/`hlt`、`udf`。不是 op。
//!
//! ```text
//! hint   11010101000000110010 CRm:op2(7) 11111
//! 屏障   11010101000000110011 CRm(4) op2(3) 11111      op2：4 dsb，5 dmb，6 isb
//! 异常   11010100 opc(3) imm16 000 LL(2)               svc 000/01，hvc 000/10，smc 000/11，brk 001/00，hlt 010/00
//! udf    0000000000000000 imm16
//! ```
//!
//! - 都有副作用，不读写通用寄存器。屏障选项按名字打印（`ish`、`sy` …），`isb sy` 打印成 `isb`；
//!   `dsb #0` / `dsb #4` 打印成 `ssbb` / `pssbb`（同 llvm-mc）。异常类的立即数打印十六进制（0 除外），`udf` 打印十进制。
//! - IR 文字：` [imm = 11] : -> ()`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState};

use super::common::{IrParts, int, int_attr, ir_parse, ir_print};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的成员
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Hint,
    /// 屏障的 op2
    Barrier(u32),
    /// 异常类的固定位
    Exception(u32),
    Udf,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    pub(super) kind: Kind,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// hint 编号（0..128）/ 屏障选项（0..16）/ 16 位立即数
    pub(super) imm: u16,
}

/// hint 的别名（编号，助记符）
const HINTS: [(u16, &str); 8] = [(0, "nop"), (1, "yield"), (2, "wfe"), (3, "wfi"), (4, "sev"), (5, "sevl"), (6, "dgh"), (20, "csdb")];

/// 屏障选项名（编号，名字）
const BARRIERS: [(u16, &str); 12] =
    [(1, "oshld"), (2, "oshst"), (3, "osh"), (5, "nshld"), (6, "nshst"), (7, "nsh"), (9, "ishld"), (10, "ishst"), (11, "ish"), (13, "ld"), (14, "st"), (15, "sy")];

/// `dsb` 的别名（选项，助记符）
const DSB_ALIASES: [(u16, &str); 2] = [(0, "ssbb"), (4, "pssbb")];

impl Form {
    /// （掩码，固定位）
    const fn mask_bits(&self) -> (u32, u32) {
        match self.kind {
            Kind::Hint => (0xFFFF_F01F, 0xD503_201F),
            Kind::Barrier(op2) => (0xFFFF_F0FF, 0xD503_301F | op2 << 5),
            Kind::Exception(b) => (0xFFE0_001F, b),
            Kind::Udf => (0xFFFF_0000, 0),
        }
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        let (m, b) = self.mask_bits();
        (m as u64, b as u64)
    }

    /// 立即数上限（不含）
    const fn limit(&self) -> u32 {
        match self.kind {
            Kind::Hint => 128,
            Kind::Barrier(_) => 16,
            _ => 1 << 16,
        }
    }

    const fn shift(&self) -> u32 {
        match self.kind {
            Kind::Hint | Kind::Exception(_) => 5,
            Kind::Barrier(_) => 8,
            Kind::Udf => 0,
        }
    }

    fn check(&self, f: &Fields) -> Result<(), &'static str> {
        if u32::from(f.imm) < self.limit() { Ok(()) } else { Err("立即数超出范围") }
    }

    /// 本 op 的别名助记符（不带操作数）
    fn aliases(&self) -> Vec<(u16, &'static str)> {
        match (self.kind, self.mnemonic) {
            (Kind::Hint, _) => HINTS.to_vec(),
            (Kind::Barrier(_), "dsb") => DSB_ALIASES.to_vec(),
            _ => Vec::new(),
        }
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        OperationState { attrs: vec![int("imm", f.imm.into())], ..OperationState::default() }
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op || !op.operands().is_empty() || !op.results().is_empty() {
            return Err(());
        }
        let f = Fields { imm: u16::try_from(int_attr(op, "imm")?).map_err(|_| ())? };
        self.check(&f).map_err(|_| ())?;
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { attrs, results, .. } = ir_parse(ssa, p, 0, &["imm"])?;
        if !results.is_empty() {
            return p.err("没有结果");
        }
        let Ok(imm) = u16::try_from(attrs[0]) else { return p.err("立即数超出范围") };
        let f = Fields { imm };
        self.check(&f).or_else(|e| p.err(e))?;
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &[], &[("imm", f.imm.into())], &[])
    }

    pub(super) fn asm_parse<'a>(&self, _ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let imm = if let Some(&(v, _)) = self.aliases().iter().find(|(_, a)| a.eq_ignore_ascii_case(m)) {
            v
        } else if m.eq_ignore_ascii_case(self.mnemonic) {
            p.ws();
            match self.kind {
                Kind::Barrier(_) if p.end_line().is_ok() && self.mnemonic == "isb" => 15,
                Kind::Barrier(_) if !p.eat("#") => {
                    let w = p.word()?;
                    match BARRIERS.iter().find(|(v, n)| n.eq_ignore_ascii_case(w) && (self.mnemonic != "isb" || *v == 15)) {
                        Some(&(v, _)) => v,
                        None => return p.err(format!("屏障选项 `{w}` 无效")),
                    }
                }
                Kind::Barrier(_) => {
                    let save = p.pos() - 1;
                    p.reset(save);
                    u16::try_from(p.imm()?).or_else(|_| p.err("立即数超出范围"))?
                }
                _ => u16::try_from(p.imm()?).or_else(|_| p.err("立即数超出范围"))?,
            }
        } else {
            return p.err(format!("不是 {}", self.mnemonic));
        };
        let f = Fields { imm };
        self.check(&f).or_else(|e| p.err(e))?;
        p.end_line()?;
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, _ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        if let Some(&(_, a)) = self.aliases().iter().find(|(v, _)| *v == f.imm) {
            return Ok(String::from(a));
        }
        let m = self.mnemonic;
        Ok(match self.kind {
            Kind::Barrier(_) if m == "isb" && f.imm == 15 => String::from("isb"),
            Kind::Barrier(_) if m != "isb" => match BARRIERS.iter().find(|(v, _)| *v == f.imm) {
                Some((_, n)) => format!("{m} {n}"),
                None => format!("{m} #{}", f.imm),
            },
            Kind::Exception(_) if f.imm != 0 => format!("{m} #{:#x}", f.imm),
            _ => format!("{m} #{}", f.imm),
        })
    }

    pub(super) fn mc_parse<'a>(&self, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let (mask, bits) = self.mask_bits();
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & mask != bits {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        Ok(Fields { imm: ((word >> self.shift()) & (self.limit() - 1)) as u16 })
    }

    pub(super) fn mc_print(&self, f: &Fields, _ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let (_, bits) = self.mask_bits();
        Ok((bits | u32::from(f.imm) << self.shift()).to_le_bytes().to_vec())
    }
}
