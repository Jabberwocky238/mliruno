//! 预取一族的共用实现：`prfm`（无符号偏移 / 寄存器偏移）、`prfum`（不缩放偏移）。不是 op。
//!
//! ```text
//! 无符号偏移  11 111 0 01 10 imm12            Rn prfop   `prfm pldl1keep, [x1, #8]`   偏移 = imm12 << 3
//! 不缩放      11 111 0 00 10 0 imm9 00        Rn prfop   `prfum pldl1keep, [x1, #-8]`
//! 寄存器      11 111 0 00 10 1 Rm option S 10 Rn prfop   `prfm pldl1keep, [x1, x2, lsl #3]`
//! ```
//!
//! - 预取操作 `prfop`（5 位）= 类型（pld / pli / pst）: 目标（l1 / l2 / l3 / slc）: 策略（keep / strm），按名字打印；类型为 3 时写 `#imm`。
//! - 只读 Rn（编号 31 为 SP）、Rm，不写寄存器。
//! - 汇编：`prfm` 写的偏移无符号形式放不下时归不缩放形式（同 llvm-mc），打印时写 `prfum`。
//! - IR 文字：` %n [prfop = 0, offset = 8] : !aarch64.x<1> -> ()`、` %n, %m [prfop = 0, option = 3, shift = 1] : .. -> ()`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState, ValueId};

use super::common::{IrParts, asm_gpr, gpr_read, int, int_attr, ir_parse, ir_print, name, phys};
use super::ldst_imm::{Addr, asm_addr};
use super::reg::{Gpr, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 寻址形式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Uimm,
    Unscaled,
    Reg,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mode: Mode,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    /// 寄存器偏移的 Rm
    pub(super) rm: ValueId,
    pub(super) prfop: u8,
    /// 字节偏移
    pub(super) offset: i64,
    /// 寄存器偏移的扩展方式：2 uxtw，3 lsl，6 sxtw，7 sxtx
    pub(super) option: u8,
    /// 寄存器偏移左移 3
    pub(super) shift: bool,
}

const TYPES: [&str; 3] = ["pld", "pli", "pst"];
const TARGETS: [&str; 4] = ["l1", "l2", "l3", "slc"];
const POLICIES: [&str; 2] = ["keep", "strm"];

/// 预取操作名：`pldl1keep` 或 `#24`
pub(super) fn prfop_name(op: u8) -> String {
    match TYPES.get(usize::from(op >> 3)) {
        Some(t) => format!("{t}{}{}", TARGETS[usize::from(op >> 1 & 3)], POLICIES[usize::from(op & 1)]),
        None => format!("#{op}"),
    }
}

/// 读预取操作：名字或 `#imm`
pub(super) fn asm_prfop(p: &mut AsmCursor<'_>) -> Result<u8, ParseError> {
    p.ws();
    let save = p.pos();
    if p.eat("#") {
        p.reset(save);
        let v = p.imm()?;
        return u8::try_from(v).ok().filter(|v| *v < 32).map_or_else(|| p.err("预取操作应在 0..32"), Ok);
    }
    let w = p.word()?.to_ascii_lowercase();
    for (t, tn) in TYPES.iter().enumerate() {
        for (g, gn) in TARGETS.iter().enumerate() {
            for (k, kn) in POLICIES.iter().enumerate() {
                if w == format!("{tn}{gn}{kn}") {
                    return Ok((t << 3 | g << 1 | k) as u8);
                }
            }
        }
    }
    p.err(format!("预取操作 `{w}` 无效"))
}

/// 寄存器偏移扩展方式的名字
const fn extend_name(option: u8) -> Option<&'static str> {
    match option {
        2 => Some("uxtw"),
        3 => Some("lsl"),
        6 => Some("sxtw"),
        7 => Some("sxtx"),
        _ => None,
    }
}

impl Form {
    const fn mask_bits(&self) -> (u32, u32) {
        match self.mode {
            Mode::Uimm => (0xFFC0_0000, 0xF980_0000),
            Mode::Unscaled => (0xFFE0_0C00, 0xF880_0000),
            Mode::Reg => (0xFFE0_0C00, 0xF8A0_0800),
        }
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        let (m, b) = self.mask_bits();
        (m as u64, b as u64)
    }

    const fn mnemonic(&self) -> &'static str {
        match self.mode {
            Mode::Unscaled => "prfum",
            _ => "prfm",
        }
    }

    fn fits(mode: Mode, off: i64) -> bool {
        match mode {
            Mode::Uimm => off >= 0 && off & 7 == 0 && off >> 3 < 4096,
            Mode::Unscaled => (-256..256).contains(&off),
            Mode::Reg => off == 0,
        }
    }

    fn check(&self, f: &Fields) -> Result<(), &'static str> {
        if f.prfop >= 32 {
            return Err("预取操作应在 0..32");
        }
        if !Self::fits(self.mode, f.offset) {
            return Err("偏移放不下");
        }
        if self.mode == Mode::Reg && extend_name(f.option).is_none() {
            return Err("扩展方式无效");
        }
        Ok(())
    }

    fn operands(&self, f: &Fields) -> Vec<ValueId> {
        if self.mode == Mode::Reg { vec![f.rn, f.rm] } else { vec![f.rn] }
    }

    fn attrs(&self, f: &Fields) -> Vec<(&'static str, i128)> {
        if self.mode == Mode::Reg {
            vec![("prfop", f.prfop.into()), ("option", f.option.into()), ("shift", f.shift.into())]
        } else {
            vec![("prfop", f.prfop.into()), ("offset", f.offset.into())]
        }
    }

    fn names(&self) -> &'static [&'static str] {
        if self.mode == Mode::Reg { &["prfop", "option", "shift"] } else { &["prfop", "offset"] }
    }

    fn assemble(&self, operands: &[ValueId], a: &[i128]) -> Result<Fields, &'static str> {
        let prfop = u8::try_from(a[0]).map_err(|_| "预取操作无效")?;
        let f = match (self.mode, operands) {
            (Mode::Reg, &[rn, rm]) => Fields {
                rn,
                rm,
                prfop,
                option: u8::try_from(a[1]).map_err(|_| "扩展方式无效")?,
                shift: match a[2] {
                    0 => false,
                    1 => true,
                    _ => return Err("shift 只能是 0 / 1"),
                },
                ..Fields::default()
            },
            (Mode::Uimm | Mode::Unscaled, &[rn]) => Fields { rn, prfop, offset: i64::try_from(a[1]).map_err(|_| "偏移无效")?, ..Fields::default() },
            _ => return Err("operand 个数不对"),
        };
        self.check(&f)?;
        Ok(f)
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let mut s = OperationState { attrs: self.attrs(f).into_iter().map(|(k, v)| int(k, v as i64)).collect(), ..OperationState::default() };
        for v in self.operands(f) {
            s = s.operand(v);
        }
        s
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op || !op.results().is_empty() {
            return Err(());
        }
        let a: Vec<i128> = self.names().iter().map(|k| int_attr(op, k).map(i128::from)).collect::<Result<_, _>>()?;
        self.assemble(op.operands(), &a).map_err(|_| ())
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let n = if self.mode == Mode::Reg { 2 } else { 1 };
        let IrParts { operands, attrs, results } = ir_parse(ssa, p, n, self.names())?;
        if !results.is_empty() {
            return p.err("没有结果");
        }
        self.assemble(&operands, &attrs).or_else(|e| p.err(e))
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &self.operands(f), &self.attrs(f), &[])
    }

    /// 寄存器偏移 `[Xn|SP, Rm{, extend {#3}}]`（`prfop,` 已读）
    fn asm_reg_addr<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>, mut f: Fields) -> Result<Fields, ParseError> {
        p.expect("[")?;
        let rn = asm_gpr(p, R31::Sp)?;
        p.expect(",")?;
        let rm = asm_gpr(p, R31::Zr)?;
        let (option, shift) = if p.eat(",") {
            let e = p.word()?;
            let option = [2u8, 3, 6, 7].into_iter().find(|&o| extend_name(o) == Some(e)).map_or_else(|| p.err(format!("扩展方式 `{e}` 无效")), Ok)?;
            p.ws();
            let save = p.pos();
            let has = p.eat("#");
            p.reset(save);
            let shift = if option == 3 || has {
                match p.imm()? {
                    0 => false,
                    3 => true,
                    _ => return p.err("移位只能是 #0 或 #3"),
                }
            } else {
                false
            };
            (option, shift)
        } else {
            (3, false)
        };
        if rm.wide != (option & 1 == 1) {
            return p.err("偏移寄存器的位宽与扩展方式不符");
        }
        if !rn.wide {
            return p.err("基址必须是 x 寄存器或 sp");
        }
        p.expect("]")?;
        p.end_line()?;
        f.option = option;
        f.shift = shift;
        f.rn = p.read_reg(ssa, rn.unit(R31::Sp), rn.into());
        f.rm = p.read_reg(ssa, rm.unit(R31::Zr), rm.into());
        Ok(f)
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        if m != self.mnemonic() && !(self.mode == Mode::Unscaled && m == "prfm") {
            return p.err(format!("不是 {}", self.mnemonic()));
        }
        let mut f = Fields { prfop: asm_prfop(p)?, ..Fields::default() };
        p.expect(",")?;
        if self.mode == Mode::Reg {
            return self.asm_reg_addr(ssa, p, f);
        }
        let (rn, addr) = asm_addr(p)?;
        let Addr::Plain(off) = addr else { return p.err("寻址形式不符") };
        if !Self::fits(self.mode, off) {
            return p.err("偏移放不下");
        }
        if self.mode == Mode::Unscaled && m == "prfm" && Self::fits(Mode::Uimm, off) {
            return p.err("该偏移用无符号偏移形式");
        }
        if !rn.wide {
            return p.err("基址必须是 x 寄存器或 sp");
        }
        p.end_line()?;
        f.offset = off;
        f.rn = p.read_reg(ssa, rn.unit(R31::Sp), rn.into());
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let rn = name(gpr_read(ssa, f.rn, true, self.op)?, R31::Sp, self.op)?;
        let addr = match self.mode {
            Mode::Reg => {
                let rm = name(gpr_read(ssa, f.rm, f.option & 1 == 1, self.op)?, R31::Zr, self.op)?;
                let e = extend_name(f.option).unwrap_or("?");
                match (f.option, f.shift) {
                    (3, false) => format!("[{rn}, {rm}]"),
                    (_, false) => format!("[{rn}, {rm}, {e}]"),
                    (_, true) => format!("[{rn}, {rm}, {e} #3]"),
                }
            }
            _ if f.offset == 0 => format!("[{rn}]"),
            _ => format!("[{rn}, #{}]", f.offset),
        };
        Ok(format!("{} {}, {addr}", self.mnemonic(), prfop_name(f.prfop)))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let (mask, bits) = self.mask_bits();
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & mask != bits {
            return p.err(format!("不是 {} 的编码", self.mnemonic()));
        }
        let mut f = Fields { prfop: (word & 31) as u8, ..Fields::default() };
        match self.mode {
            Mode::Uimm => f.offset = i64::from(word >> 10 & 0xFFF) << 3,
            Mode::Unscaled => f.offset = i64::from(((word >> 12 & 0x1FF) << 23) as i32 >> 23),
            Mode::Reg => {
                f.option = (word >> 13 & 7) as u8;
                f.shift = word >> 12 & 1 != 0;
                if extend_name(f.option).is_none() {
                    return p.err("扩展方式无效");
                }
            }
        }
        p.advance(4);
        let rn = Gpr { wide: true, num: Some((word >> 5 & 31) as u8) };
        f.rn = p.read_reg(ssa, rn.unit(R31::Sp), rn.into());
        if self.mode == Mode::Reg {
            let rm = Gpr { wide: f.option & 1 == 1, num: Some((word >> 16 & 31) as u8) };
            f.rm = p.read_reg(ssa, rm.unit(R31::Zr), rm.into());
        }
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let (_, bits) = self.mask_bits();
        let rn = phys(gpr_read(ssa, f.rn, true, self.op)?, self.op)?;
        let field = match self.mode {
            Mode::Uimm => ((f.offset >> 3) as u32) << 10,
            Mode::Unscaled => ((f.offset as u32) & 0x1FF) << 12,
            Mode::Reg => phys(gpr_read(ssa, f.rm, f.option & 1 == 1, self.op)?, self.op)? << 16 | u32::from(f.option) << 13 | (f.shift as u32) << 12,
        };
        Ok((bits | field | rn << 5 | u32::from(f.prfop)).to_le_bytes().to_vec())
    }
}
