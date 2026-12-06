//! 加减（扩展寄存器）一族的共用实现：`add_ext`、`adds_ext`、`sub_ext`、`subs_ext`。不是 op。
//!
//! ```text
//! 31 30 29 28   24 23 22 21 20  16 15  13 12  10 9   5 4   0
//! sf op  S  01011  0  0  1    Rm   option  imm3    Rn    Rd
//! ```
//!
//! - option：Rm 的扩展方式 uxtb/uxth/uxtw/uxtx/sxtb/sxth/sxtw/sxtx（0..=7），扩展后再左移 imm3（0..=4）位。
//!   64 位时 `uxtx`/`sxtx` 的 Rm 是 X 寄存器，其余是 W 寄存器；32 位时 Rm 都是 W 寄存器。
//! - Rn 编号 31 是 SP；Rd 编号 31 在不设标志时是 SP，设标志时是零寄存器；Rm 编号 31 是零寄存器。
//! - 设标志的形式多一个结果 `!aarch64.nzcv`。
//! - 汇编：Rd 或 Rn 为 SP 且扩展是本位宽的 `uxtx`/`uxtw` 时写成 `lsl #n`（n = 0 时整段省略）。
//!   别名：`adds`/`subs` 写零寄存器为 `cmn`/`cmp`。
//! - IR 文字：` %n, %m [option = 2, amount = 2] : !aarch64.x<31>, !aarch64.w<1> -> !aarch64.x<0>[, !aarch64.nzcv]`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{OperationState, Type, ValueId};

use super::common::{IrParts, asm_gpr, gpr_of, gpr_result, int, int_attr, ir_parse, ir_print, name, phys, same_width};
use super::reg::{Gpr, NZCV_UNIT, Nzcv, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// 减法（op 位）
    pub(super) sub: bool,
    /// 设标志（S 位）
    pub(super) flags: bool,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rm: ValueId,
    pub(super) rd: Gpr,
    pub(super) option: u8,
    pub(super) amount: u8,
}

const MASK: u32 = 0x7FE0_0000;
/// 扩展方式名，下标即 option
const EXTENDS: [&str; 8] = ["uxtb", "uxth", "uxtw", "uxtx", "sxtb", "sxth", "sxtw", "sxtx"];

/// Rm 是否为 X 寄存器
const fn rm_wide(wide: bool, option: u8) -> bool {
    wide && option & 3 == 3
}

/// 本位宽下可写成 `lsl` 的扩展方式
const fn lsl_option(wide: bool) -> u8 {
    if wide { 3 } else { 2 }
}

impl Form {
    const fn bits(&self) -> u32 {
        0x0B20_0000 | (self.sub as u32) << 30 | (self.flags as u32) << 29
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    /// Rd 编号 31 的含义
    const fn rd31(&self) -> R31 {
        if self.flags { R31::Zr } else { R31::Sp }
    }

    fn check(&self, f: &Fields) -> Result<(), &'static str> {
        if f.option > 7 || f.amount > 4 { Err("option / 移位量超出范围") } else { Ok(()) }
    }

    fn results<'a>(&self, rd: Gpr) -> Vec<Type<'a>> {
        let mut r: Vec<Type<'a>> = vec![rd.into()];
        if self.flags {
            r.push(Nzcv.into());
        }
        r
    }

    /// 操作数寄存器：Rn 位宽同 Rd，Rm 位宽由 option 定
    fn sources(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<(Gpr, Gpr), PrintError> {
        let (rn, rm) = (gpr_of(ssa, f.rn, self.op)?, gpr_of(ssa, f.rm, self.op)?);
        same_width(f.rd, rn, self.op)?;
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        if rm.wide != rm_wide(f.rd.wide, f.option) {
            return Err(PrintError::new(format!("{}: Rm 位宽与扩展方式不符", self.op)));
        }
        Ok((rn, rm))
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        OperationState {
            attrs: vec![int("option", f.option.into()), int("amount", f.amount.into())],
            ..OperationState::default()
        }
        .operand(f.rn)
        .operand(f.rm)
        .results(self.results(f.rd))
    }

    pub(super) fn try_from(&self, op: &mlircontext::Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let &[rn, rm] = op.operands() else { return Err(()) };
        let rd = gpr_result(op.result_types(), self.flags)?;
        let num = |k| int_attr(op, k).and_then(|v| u8::try_from(v).map_err(|_| ()));
        let f = Fields {
            rn,
            rm,
            rd,
            option: num("option")?,
            amount: num("amount")?,
        };
        self.check(&f).map_err(|_| ())?;
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, attrs, results } = ir_parse(ssa, p, 2, &["option", "amount"])?;
        let Ok(rd) = gpr_result(&results, self.flags) else { return p.err("结果类型不对") };
        let (Ok(option), Ok(amount)) = (u8::try_from(attrs[0]), u8::try_from(attrs[1])) else {
            return p.err("option / amount 超出范围");
        };
        let f = Fields {
            rn: operands[0],
            rm: operands[1],
            rd,
            option,
            amount,
        };
        if let Err(e) = self.check(&f) {
            return p.err(e);
        }
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &[f.rn, f.rm], &[("option", f.option.into()), ("amount", f.amount.into())], &self.results(f.rd))
    }

    /// 读入后登记寄存器：读 Rn、Rm，写 Rd（与标志）
    fn regs<'a>(&self, ssa: &mut SsaCfg<'a>, rd: Gpr, rn: Gpr, rm: Gpr, mut read: impl FnMut(&mut SsaCfg<'a>, u32, Type<'a>) -> ValueId, mut def: impl FnMut(Option<u32>)) -> (ValueId, ValueId) {
        let n = read(ssa, rn.unit(R31::Sp), rn.into());
        let m = read(ssa, rm.unit(R31::Zr), rm.into());
        def(rd.def_unit(self.rd31()));
        if self.flags {
            def(Some(NZCV_UNIT));
        }
        (n, m)
    }

    /// Rd 或 Rn 是 SP（可写成 `lsl`）
    fn involves_sp(&self, rd: Gpr, rn: Gpr) -> bool {
        rn.num == Some(31) || (!self.flags && rd.num == Some(31))
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let (rd, rn) = match (m, self.sub, self.flags) {
            _ if m == self.mnemonic => {
                let rd = asm_gpr(p, self.rd31())?;
                p.expect(",")?;
                (rd, asm_gpr(p, R31::Sp)?)
            }
            ("cmn", false, true) | ("cmp", true, true) => {
                let rn = asm_gpr(p, R31::Sp)?;
                (Gpr { wide: rn.wide, num: Some(31) }, rn)
            }
            _ => return p.err(format!("不是 {}", self.mnemonic)),
        };
        p.expect(",")?;
        let rm = asm_gpr(p, R31::Zr)?;
        if rd.wide != rn.wide {
            return p.err("寄存器位宽不一致");
        }
        let sp = self.involves_sp(rd, rn);
        let (option, amount) = if p.eat(",") {
            let w = p.word()?;
            let option = if w == "lsl" && sp {
                lsl_option(rd.wide)
            } else if let Some(o) = EXTENDS.iter().position(|e| *e == w) {
                o as u8
            } else {
                return p.err(format!("扩展方式 `{w}` 无效"));
            };
            // `#n` 可省（扩展方式后）；`lsl` 必须写
            let amount = if w == "lsl" {
                p.imm()?
            } else {
                let at = p.pos();
                p.imm().unwrap_or_else(|_| {
                    p.reset(at);
                    0
                })
            };
            if !(0..=4).contains(&amount) {
                return p.err("移位量只能是 0..=4");
            }
            (option, amount as u8)
        } else if sp {
            (lsl_option(rd.wide), 0)
        } else {
            return p.err("缺少扩展方式");
        };
        if rm.wide != rm_wide(rd.wide, option) {
            return p.err("Rm 位宽与扩展方式不符");
        }
        p.end_line()?;
        let mut defs = Vec::new();
        let (n, mv) = self.regs(ssa, rd, rn, rm, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(Fields { rn: n, rm: mv, rd, option, amount })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let (rn, rm) = self.sources(f, ssa)?;
        let d = name(f.rd, self.rd31(), self.op)?;
        let n = name(rn, R31::Sp, self.op)?;
        let mm = name(rm, R31::Zr, self.op)?;
        let ext = match (self.involves_sp(f.rd, rn) && f.option == lsl_option(f.rd.wide), f.amount) {
            (true, 0) => String::new(),
            (true, a) => format!(", lsl #{a}"),
            (false, 0) => format!(", {}", EXTENDS[usize::from(f.option)]),
            (false, a) => format!(", {} #{a}", EXTENDS[usize::from(f.option)]),
        };
        Ok(match (self.sub, self.flags) {
            (false, true) if f.rd.num == Some(31) => format!("cmn {n}, {mm}{ext}"),
            (true, true) if f.rd.num == Some(31) => format!("cmp {n}, {mm}{ext}"),
            _ => format!("{} {d}, {n}, {mm}{ext}", self.mnemonic),
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        let wide = word >> 31 != 0;
        let f = Fields {
            rd: Gpr { wide, num: Some((word & 0x1F) as u8) },
            option: ((word >> 13) & 7) as u8,
            amount: ((word >> 10) & 7) as u8,
            ..Fields::default()
        };
        if let Err(e) = self.check(&f) {
            return p.err(e);
        }
        p.advance(4);
        let rn = Gpr {
            wide,
            num: Some(((word >> 5) & 0x1F) as u8),
        };
        let rm = Gpr {
            wide: rm_wide(wide, f.option),
            num: Some(((word >> 16) & 0x1F) as u8),
        };
        let mut defs = Vec::new();
        let (n, mv) = self.regs(ssa, f.rd, rn, rm, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(Fields { rn: n, rm: mv, ..f })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let (rn, rm) = self.sources(f, ssa)?;
        let word = (f.rd.wide as u32) << 31 | self.bits() | phys(rm, self.op)? << 16 | u32::from(f.option) << 13 | u32::from(f.amount) << 10 | phys(rn, self.op)? << 5 | phys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
