//! 预取一族的共用实现：`prfm`（偏移）、`prfm_reg`（寄存器偏移）。不是 op。
//!
//! ```text
//! 偏移（缩放）  11 111 0 01 10 imm12            Rn prfop   `prfm pldl1keep, [x1, #8]`   偏移 = imm12 << 3
//! 偏移（不缩放）11 111 0 00 10 0 imm9 00        Rn prfop   `prfum pldl1keep, [x1, #-8]`
//! 寄存器        11 111 0 00 10 1 Rm option S 10 Rn prfop   `prfm pldl1keep, [x1, x2, lsl #3]`
//! ```
//!
//! - 预取操作 `prfop`（5 位）= 类型（pld / pli / pst）: 目标（l1 / l2 / l3 / slc）: 策略（keep / strm），按名字打印；类型为 3 时写 `#imm`。
//! - 只读 Rn（编号 31 为 SP）、Rm，不写寄存器。
//! - 偏移形式是一个 op（同 `ldst_imm.rs`）：缩放 / 不缩放按偏移自动选，`unscaled` 只在偏移也能缩放却用了 `prfum` 时为真；
//!   偏移可为 `:lo12:` 符号（缩放编码，fixup `ldst64_lo12`）。
//! - IR 文字：` %n [prfop = 0, offset = 8] : !aarch64.x<1> -> ()`（符号 ` %n, @foo [prfop = 0] : ..`，强制不缩放加 `unscaled = 1`）；
//!   ` %n, %m [prfop = 0, option = 3, shift = 1] : .. -> ()`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Interners, Operation, OperationState, ValueId, NamedAttr};

use super::branch::ldst_lo12;
use super::common::{IrOpt, asm_gpr, gpr_read, ir_parse_opt, ir_print_sym, name, phys};
use super::ldst_imm::{AddrLo12, asm_addr_lo12};
use super::reg::{Gpr, R31};
use super::symbol::{Lo12, Symbol};
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// 寻址形式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    /// 偏移（缩放 / 不缩放按偏移自动选）
    Offset,
    Reg,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mode: Mode,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    /// 寄存器偏移的 Rm
    pub(super) rm: ValueId,
    pub(super) prfop: u8,
    /// 字节偏移或 `:lo12:` 符号
    pub(super) offset: Lo12,
    /// 偏移也能缩放时强制用不缩放编码（`prfum`）
    pub(super) unscaled: bool,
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

const UIMM: (u32, u32) = (0xFFC0_0000, 0xF980_0000);
const IMM9: (u32, u32) = (0xFFE0_0C00, 0xF880_0000);
const REG: (u32, u32) = (0xFFE0_0C00, 0xF8A0_0800);

fn fits_uimm(off: i64) -> bool {
    off >= 0 && off & 7 == 0 && off >> 3 < 4096
}

fn fits_imm9(off: i64) -> bool {
    (-256..256).contains(&off)
}

const NAMES: [&str; 5] = ["prfop", "offset", "unscaled", "option", "shift"];

impl Form {
    /// 第 `i` 个判定表项：偏移形式 0 缩放、1 不缩放；寄存器偏移只有 0
    pub(super) const fn pattern(&self, i: usize) -> (u64, u64) {
        let (m, b) = match (self.mode, i) {
            (Mode::Reg, _) => REG,
            (Mode::Offset, 0) => UIMM,
            (Mode::Offset, _) => IMM9,
        };
        (m as u64, b as u64)
    }

    /// 检查；偏移形式返回是否用缩放编码
    fn check(&self, f: &Fields) -> Result<bool, &'static str> {
        if f.prfop >= 32 {
            return Err("预取操作应在 0..32");
        }
        match (self.mode, &f.offset) {
            (Mode::Reg, _) if extend_name(f.option).is_none() => Err("扩展方式无效"),
            (Mode::Reg, Lo12::Imm(0)) if !f.unscaled => Ok(false),
            (Mode::Reg, _) => Err("寄存器偏移没有立即数偏移"),
            (Mode::Offset, Lo12::Symbol(_)) if f.unscaled => Err(":lo12: 符号只能用缩放编码"),
            (Mode::Offset, Lo12::Symbol(_)) => Ok(true),
            (Mode::Offset, &Lo12::Imm(o)) => match (fits_uimm(o), f.unscaled) {
                (true, u) => Ok(!u),
                (false, true) => Err("unscaled 只在偏移也能缩放时写"),
                (false, false) if fits_imm9(o) => Ok(false),
                (false, false) => Err("偏移放不下"),
            },
        }
    }

    fn operands(&self, f: &Fields) -> Vec<ValueId> {
        if self.mode == Mode::Reg { vec![f.rn, f.rm] } else { vec![f.rn] }
    }

    fn attrs(&self, f: &Fields) -> Vec<(&'static str, i128)> {
        let mut a = vec![("prfop", f.prfop.into())];
        if self.mode == Mode::Reg {
            a.push(("option", f.option.into()));
            a.push(("shift", f.shift.into()));
            return a;
        }
        if let Lo12::Imm(o) = f.offset {
            a.push(("offset", o.into()));
        }
        if f.unscaled {
            a.push(("unscaled", 1));
        }
        a
    }

    /// 由 operand、符号与属性（次序同 [`NAMES`]）拼出字段
    fn assemble(&self, operands: &[ValueId], symbol: Option<Symbol>, a: &[Option<i128>]) -> Result<Fields, &'static str> {
        let prfop = a[0].and_then(|v| u8::try_from(v).ok()).ok_or("缺少 prfop 或无效")?;
        let flag = |v: Option<i128>, what: &'static str| match v {
            None | Some(0) => Ok(false),
            Some(1) => Ok(true),
            Some(_) => Err(what),
        };
        let f = match (self.mode, operands) {
            (Mode::Reg, &[rn, rm]) => {
                if symbol.is_some() || a[1].is_some() || a[2].is_some() {
                    return Err("寄存器偏移只有 prfop、option、shift");
                }
                let option = a[3].and_then(|v| u8::try_from(v).ok()).ok_or("缺少 option 或无效")?;
                Fields { rn, rm, prfop, option, shift: flag(a[4], "shift 只能是 0 / 1")?, ..Fields::default() }
            }
            (Mode::Offset, &[rn]) => {
                if a[3].is_some() || a[4].is_some() {
                    return Err("偏移形式没有 option、shift");
                }
                let offset = match (symbol, a[1]) {
                    (Some(s), None) => Lo12::Symbol(s),
                    (None, Some(o)) => Lo12::Imm(i64::try_from(o).map_err(|_| "偏移无效")?),
                    (None, None) => return Err("缺少 offset"),
                    (Some(_), Some(_)) => return Err("符号与 offset 只能有一个"),
                };
                Fields { rn, prfop, offset, unscaled: flag(a[2], "unscaled 只能是 1（或省略）")?, ..Fields::default() }
            }
            _ => return Err("operand 个数不对"),
        };
        self.check(&f)?;
        Ok(f)
    }

    pub(super) fn state<'a>(&self, f: &Fields, itn: &mlircontext::Interners) -> OperationState<'a> {
        let mut attrs: Vec<_> = self.attrs(f).into_iter().map(|(k, v)| NamedAttr::int(k, v as i64)).collect();
        if let Lo12::Symbol(s) = &f.offset {
            attrs.extend(s.attrs());
        }
        let mut s = OperationState::default().with_attrs(itn, attrs);
        for v in self.operands(f) {
            s = s.operand(v);
        }
        s
    }

    pub(super) fn from_op(&self, op: &Operation<'_>, itn: &Interners) -> Result<Fields, ()> {
        if &**op.name() != self.op || !op.results().is_empty() {
            return Err(());
        }
        let mut a = [None; 5];
        for (i, k) in NAMES.iter().enumerate() {
            if op.attr(itn, k).is_some() {
                a[i] = Some(i128::from(op.int_attr(itn, k).ok_or(())?));
            }
        }
        self.assemble(op.operands(), Symbol::from_attrs(op, itn)?, &a).map_err(|_| ())
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let n = if self.mode == Mode::Reg { 2 } else { 1 };
        let IrOpt { operands, symbol, attrs, results } = ir_parse_opt(ssa, p, n, &NAMES)?;
        if !results.is_empty() {
            return p.err("没有结果");
        }
        self.assemble(&operands, symbol, &attrs).or_else(|e| p.err(e))
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print_sym(ssa, p, &self.operands(f), f.offset.symbol(), &self.attrs(f), &[])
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
        let ur = match (self.mode, m) {
            (_, "prfm") => false,
            (Mode::Offset, "prfum") => true,
            _ => return p.err("不是 prfm"),
        };
        let mut f = Fields { prfop: asm_prfop(p)?, ..Fields::default() };
        p.expect(",")?;
        if self.mode == Mode::Reg {
            return self.asm_reg_addr(ssa, p, f);
        }
        let (rn, addr) = asm_addr_lo12(p)?;
        let AddrLo12::Plain(off) = addr else { return p.err("寻址形式不符") };
        match (&off, ur) {
            (Lo12::Symbol(_), true) => return p.err(":lo12: 符号要写 prfm"),
            (&Lo12::Imm(o), true) if !fits_imm9(o) => return p.err("偏移超出 -256..=255"),
            (&Lo12::Imm(o), true) => f.unscaled = fits_uimm(o),
            _ => {}
        }
        f.offset = off;
        self.check(&f).or_else(|e| p.err(e))?;
        p.end_line()?;
        f.rn = p.read_reg(ssa, rn.unit(R31::Sp), rn.into());
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let scaled = self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let rn = name(gpr_read(ssa, f.rn, true, self.op)?, R31::Sp, self.op)?;
        let (m, addr) = match (self.mode, &f.offset) {
            (Mode::Reg, _) => {
                let rm = name(gpr_read(ssa, f.rm, f.option & 1 == 1, self.op)?, R31::Zr, self.op)?;
                let e = extend_name(f.option).unwrap_or("?");
                let a = match (f.option, f.shift) {
                    (3, false) => format!("[{rn}, {rm}]"),
                    (_, false) => format!("[{rn}, {rm}, {e}]"),
                    (_, true) => format!("[{rn}, {rm}, {e} #3]"),
                };
                ("prfm", a)
            }
            (_, Lo12::Symbol(s)) => ("prfm", format!("[{rn}, {}]", Lo12::asm_symbol(s))),
            (_, &Lo12::Imm(o)) => (if scaled { "prfm" } else { "prfum" }, if o == 0 { format!("[{rn}]") } else { format!("[{rn}, #{o}]") }),
        };
        Ok(format!("{m} {}, {addr}", prfop_name(f.prfop)))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        let at = |(m, b): (u32, u32)| word & m == b;
        let mut f = Fields { prfop: (word & 31) as u8, ..Fields::default() };
        match self.mode {
            Mode::Offset if at(UIMM) => f.offset = Lo12::Imm(i64::from(word >> 10 & 0xFFF) << 3),
            Mode::Offset if at(IMM9) => {
                let o = i64::from(((word >> 12 & 0x1FF) << 23) as i32 >> 23);
                f.offset = Lo12::Imm(o);
                f.unscaled = fits_uimm(o);
            }
            Mode::Reg if at(REG) => {
                f.option = (word >> 13 & 7) as u8;
                f.shift = word >> 12 & 1 != 0;
                if extend_name(f.option).is_none() {
                    return p.err("扩展方式无效");
                }
            }
            _ => return p.err(format!("不是 {} 的编码", self.op)),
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

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let scaled = self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let rn = phys(gpr_read(ssa, f.rn, true, self.op)?, self.op)?;
        let off = f.offset.imm().unwrap_or(0);
        let word = match self.mode {
            Mode::Reg => REG.1 | phys(gpr_read(ssa, f.rm, f.option & 1 == 1, self.op)?, self.op)? << 16 | u32::from(f.option) << 13 | (f.shift as u32) << 12,
            Mode::Offset if scaled => UIMM.1 | ((off >> 3) as u32) << 10,
            Mode::Offset => IMM9.1 | ((off as u32) & 0x1FF) << 12,
        };
        out.u32_le(word | rn << 5 | u32::from(f.prfop));
        if let Lo12::Symbol(s) = &f.offset {
            out.fixup(0, ldst_lo12(3), Target::Symbol(s.name.clone()), s.addend);
        }
        Ok(())
    }
}
