//! 系统寄存器读写一族的共用实现：`mrs`、`msr`（寄存器形式）。不是 op。
//!
//! ```text
//! 1101010100 L 1 o0 op1(3) CRn(4) CRm(4) op2(3) Rt     L：1 mrs，0 msr；op0 = 2 + o0
//! ```
//!
//! - 系统寄存器记为 15 位编号 `sysreg`（o0:op1:CRn:CRm:op2）。常用的按名字打印（大写，同 llvm-mc），其余为 `S3_7_C15_C2_1`。
//! - `NZCV` 进数据流：`mrs x0, nzcv` 读条件标志（operand `!aarch64.nzcv`），`msr nzcv, x1` 写条件标志（结果 `!aarch64.nzcv`）。
//!   其他系统寄存器不建模，读写当副作用。
//! - Rt 只能是 x 寄存器，编号 31 为零寄存器。
//! - IR 文字：` %f [sysreg = 23056] : !aarch64.nzcv -> !aarch64.x<0>`、` %t [sysreg = 26114] : !aarch64.x<3> -> ()`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState, Type, ValueId};

use super::common::{IrParts, asm_gpr, gpr_read, int, int_attr, ir_parse, ir_print, name, phys, read_nzcv};
use super::reg::{Gpr, NZCV_UNIT, Nzcv, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// `mrs`
    pub(super) read: bool,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// `mrs` 的结果寄存器
    pub(super) rd: Gpr,
    /// `msr` 写入的值
    pub(super) rt: ValueId,
    /// `mrs nzcv` 读的条件标志
    pub(super) flags: ValueId,
    /// 15 位系统寄存器编号
    pub(super) sysreg: u16,
}

/// 编号：o0:op1:CRn:CRm:op2
const fn sr(op0: u16, op1: u16, crn: u16, crm: u16, op2: u16) -> u16 {
    (op0 - 2) << 14 | op1 << 11 | crn << 7 | crm << 3 | op2
}

/// 条件标志寄存器的编号
pub(super) const NZCV_REG: u16 = sr(3, 3, 4, 2, 0);

/// 按名字打印的系统寄存器
const NAMED: [(&str, u16); 13] = [
    ("NZCV", NZCV_REG),
    ("DAIF", sr(3, 3, 4, 2, 1)),
    ("FPCR", sr(3, 3, 4, 4, 0)),
    ("FPSR", sr(3, 3, 4, 4, 1)),
    ("TPIDR_EL0", sr(3, 3, 13, 0, 2)),
    ("TPIDRRO_EL0", sr(3, 3, 13, 0, 3)),
    ("CNTFRQ_EL0", sr(3, 3, 14, 0, 0)),
    ("CNTVCT_EL0", sr(3, 3, 14, 0, 2)),
    ("CTR_EL0", sr(3, 3, 0, 0, 1)),
    ("DCZID_EL0", sr(3, 3, 0, 0, 7)),
    ("MIDR_EL1", sr(3, 0, 0, 0, 0)),
    ("MPIDR_EL1", sr(3, 0, 0, 0, 5)),
    ("CURRENTEL", sr(3, 0, 4, 2, 2)),
];

/// 系统寄存器名：`NZCV` 或 `S3_7_C15_C2_1`
fn sysreg_name(r: u16) -> String {
    match NAMED.iter().find(|(_, v)| *v == r) {
        Some((n, _)) => String::from(*n),
        None => format!("S{}_{}_C{}_C{}_{}", 2 + (r >> 14), r >> 11 & 7, r >> 7 & 15, r >> 3 & 15, r & 7),
    }
}

/// 读系统寄存器名（不分大小写）
fn parse_sysreg(w: &str) -> Option<u16> {
    if let Some((_, v)) = NAMED.iter().find(|(n, _)| n.eq_ignore_ascii_case(w)) {
        return Some(*v);
    }
    let w = w.to_ascii_lowercase();
    let mut it = w.strip_prefix('s')?.split('_');
    let op0: u16 = it.next()?.parse().ok()?;
    let op1: u16 = it.next()?.parse().ok()?;
    let crn: u16 = it.next()?.strip_prefix('c')?.parse().ok()?;
    let crm: u16 = it.next()?.strip_prefix('c')?.parse().ok()?;
    let op2: u16 = it.next()?.parse().ok()?;
    (it.next().is_none() && (2..=3).contains(&op0) && op1 < 8 && crn < 16 && crm < 16 && op2 < 8).then(|| sr(op0, op1, crn, crm, op2))
}

const MASK: u32 = 0xFFF0_0000;

impl Form {
    const fn bits(&self) -> u32 {
        0xD510_0000 | (self.read as u32) << 21
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    const fn nzcv(f: &Fields) -> bool {
        f.sysreg == NZCV_REG
    }

    fn check(&self, f: &Fields) -> Result<(), &'static str> {
        if f.sysreg >= 1 << 15 {
            return Err("系统寄存器编号超出 15 位");
        }
        if self.read && !f.rd.wide {
            return Err("必须是 x 寄存器");
        }
        Ok(())
    }

    fn operands(&self, f: &Fields) -> Vec<ValueId> {
        match (self.read, Self::nzcv(f)) {
            (true, true) => vec![f.flags],
            (true, false) => Vec::new(),
            (false, _) => vec![f.rt],
        }
    }

    fn results<'a>(&self, f: &Fields) -> Vec<Type<'a>> {
        match (self.read, Self::nzcv(f)) {
            (true, _) => vec![f.rd.into()],
            (false, true) => vec![Nzcv.into()],
            (false, false) => Vec::new(),
        }
    }

    /// 由 operand、编号、结果类型拼出字段
    fn assemble(&self, operands: &[ValueId], sysreg: i128, results: &[Type<'_>]) -> Result<Fields, &'static str> {
        let sysreg = u16::try_from(sysreg).map_err(|_| "系统寄存器编号无效")?;
        let mut f = Fields { sysreg, ..Fields::default() };
        let nzcv = Self::nzcv(&f);
        match (self.read, nzcv, operands, results) {
            (true, true, &[fl], [t]) => (f.flags, f.rd) = (fl, Gpr::try_from(t).map_err(|()| "结果必须是 !aarch64.x")?),
            (true, false, [], [t]) => f.rd = Gpr::try_from(t).map_err(|()| "结果必须是 !aarch64.x")?,
            (false, true, &[rt], [t]) if Nzcv::try_from(t).is_ok() => f.rt = rt,
            (false, false, &[rt], []) => f.rt = rt,
            _ => return Err("operand / 结果与系统寄存器不符"),
        }
        self.check(&f)?;
        Ok(f)
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let mut s = OperationState { attrs: vec![int("sysreg", f.sysreg.into())], ..OperationState::default() };
        for v in self.operands(f) {
            s = s.operand(v);
        }
        s.results(self.results(f))
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        self.assemble(op.operands(), int_attr(op, "sysreg")?.into(), op.result_types()).map_err(|_| ())
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        // operand 个数取决于编号：先看有没有 `%`
        let n = usize::from(p.at(b'%'));
        let IrParts { operands, attrs, results } = ir_parse(ssa, p, n, &["sysreg"])?;
        self.assemble(&operands, attrs[0], &results).or_else(|e| p.err(e))
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &self.operands(f), &[("sysreg", f.sysreg.into())], &self.results(f))
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let mut f = Fields::default();
        let reg = |p: &mut AsmCursor<'_>| -> Result<u16, ParseError> {
            let w = p.word()?;
            parse_sysreg(w).map_or_else(|| p.err(format!("系统寄存器 `{w}` 无效")), Ok)
        };
        if self.read {
            f.rd = asm_gpr(p, R31::Zr)?;
            p.expect(",")?;
            f.sysreg = reg(p)?;
            self.check(&f).or_else(|e| p.err(e))?;
            p.end_line()?;
            if Self::nzcv(&f) {
                f.flags = read_nzcv(ssa, &mut |ssa, u, t| p.read_reg(ssa, u, t));
            }
            p.def_reg(f.rd.def_unit(R31::Zr));
        } else {
            f.sysreg = reg(p)?;
            p.expect(",")?;
            let rt = asm_gpr(p, R31::Zr)?;
            if !rt.wide {
                return p.err("必须是 x 寄存器");
            }
            p.end_line()?;
            f.rt = p.read_reg(ssa, rt.unit(R31::Zr), rt.into());
            if Self::nzcv(&f) {
                p.def_reg(Some(NZCV_UNIT));
            }
        }
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let r = sysreg_name(f.sysreg);
        Ok(if self.read {
            format!("mrs {}, {r}", name(f.rd, R31::Zr, self.op)?)
        } else {
            format!("msr {r}, {}", name(gpr_read(ssa, f.rt, true, self.op)?, R31::Zr, self.op)?)
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let mut f = Fields { sysreg: (word >> 5 & 0x7FFF) as u16, ..Fields::default() };
        let rt = Gpr { wide: true, num: Some((word & 31) as u8) };
        if self.read {
            f.rd = rt;
            if Self::nzcv(&f) {
                f.flags = read_nzcv(ssa, &mut |ssa, u, t| p.read_reg(ssa, u, t));
            }
            p.def_reg(rt.def_unit(R31::Zr));
        } else {
            f.rt = p.read_reg(ssa, rt.unit(R31::Zr), rt.into());
            if Self::nzcv(&f) {
                p.def_reg(Some(NZCV_UNIT));
            }
        }
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let rt = if self.read { f.rd } else { gpr_read(ssa, f.rt, true, self.op)? };
        Ok((self.bits() | u32::from(f.sysreg) << 5 | phys(rt, self.op)?).to_le_bytes().to_vec())
    }
}
