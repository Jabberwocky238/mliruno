//! 浮点运算一族（F / D 扩展）的共用实现：算术、开方、乘加、符号注入、最值、比较、分类、转换、位搬运。不是 op。
//!
//! ```text
//! 31     25 24 20 19 15 14 12 11  7 6      0
//!   funct7    rs2   rs1  rm/f3   rd  1010011      OP-FP；funct7 低 2 位是格式（00 s，01 d）
//!  rs3 fmt    rs2   rs1  rm      rd  10xx011      乘加（fmadd 1000011，fmsub 1000111，fnmsub 1001011，fnmadd 1001111）
//! ```
//!
//! - 单精度与双精度、各种转换是不同语义，分开成 op；舍入模式是参数（属性 `rm`，SPEC 6.9）。
//!   每个成员有自己的缺省舍入模式（多数为 `dyn`；精确转换如 `fcvt.d.w` 为 `rne`），等于缺省时汇编与 IR 都不写。
//! - 源寄存器与结果寄存器的类按成员而定：比较、分类、`fcvt.w.s`、`fmv.x.w` 结果在通用寄存器，
//!   `fcvt.s.w`、`fmv.w.x` 源在通用寄存器（[`Fields`] 的类型参数是结果寄存器的类）。
//! - 别名（按 llvm-mc）：两源相同的 `fsgnj` / `fsgnjn` / `fsgnjx` 打印成 `fmv` / `fneg` / `fabs`；
//!   读入时 `fgt` / `fge` 换成源次序对调的 `flt` / `fle`。
//! - 浮点状态（`fflags`、`frm`）尚未作为值建模。
//! - IR 文字：` %rs1, %rs2 [rm = 1] : !riscv.f<11>, !riscv.f<12> -> !riscv.f<10>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, Operation, OperationState, ValueId, NamedAttr};

use super::common::{IrParts, ir_parse, ir_print, reg_name, reg_of, reg_phys, reg_result};
use super::reg::{Fpr, Gpr, Reg};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 别名
#[derive(Debug, Clone, Copy)]
pub(super) enum Alias {
    /// 两源相同时打印成 `mnemonic rd, rs`（读入亦然）
    Same(&'static str),
    /// 只读入：`mnemonic rd, a, b` 即本 op 的 `rd, b, a`
    Swap(&'static str),
}

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// 固定的位：opcode、funct7（乘加为 fmt）、不是舍入模式时的 funct3、单源时的 rs2
    pub(super) bits: u32,
    /// 源的个数（1..=3）
    pub(super) srcs: u8,
    /// 源是浮点寄存器（否则通用寄存器）
    pub(super) src_fp: bool,
    /// `Some(缺省)`：funct3 是舍入模式
    pub(super) rm: Option<u8>,
    pub(super) alias: Alias,
}

/// 各成员共有的字段；`D` 为结果寄存器的类。用不到的源为默认值
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields<D = Fpr> {
    /// rs1、rs2、rs3
    pub(super) rs: [ValueId; 3],
    pub(super) rd: D,
    /// 舍入模式（没有时为 0）
    pub(super) rm: u8,
}

/// 舍入模式的汇编名，下标为编码（5、6 保留）
const RM: [&str; 8] = ["rne", "rtz", "rdn", "rup", "rmm", "", "", "dyn"];

const fn valid_rm(rm: u8) -> bool {
    rm <= 4 || rm == 7
}

impl Form {
    const fn mask(&self) -> u32 {
        let funct = if self.srcs == 3 { 0x0600_0000 } else { 0xFE00_0000 };
        let rs2 = if self.srcs == 1 { 0x01F0_0000 } else { 0 };
        let f3 = if self.rm.is_none() { 0x7000 } else { 0 };
        funct | rs2 | f3 | 0x7F
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (self.mask() as u64, self.bits as u64)
    }

    fn srcs<'f, D>(&self, f: &'f Fields<D>) -> &'f [ValueId] {
        &f.rs[..usize::from(self.srcs)]
    }

    pub(super) fn state<'a, D: Reg>(&self, f: &Fields<D>, itn: &mlircontext::Interners) -> OperationState<'a> {
        let mut s = OperationState::default();
        for &v in self.srcs(f) {
            s = s.operand(v);
        }
        if let Some(d) = self.rm
            && f.rm != d
        {
            s.push_attr(itn, NamedAttr::int("rm", i64::from(f.rm)));
        }
        s.result_ty(itn.legacy_ty(&f.rd.ty()))
    }

    pub(super) fn from_op<D: Reg>(&self, op: &Operation<'_>, itn: &Interners) -> Result<Fields<D>, ()> {
        if &**op.name() != self.op || op.operands().len() != usize::from(self.srcs) {
            return Err(());
        }
        let rm = match (self.rm, op.attr(itn, "rm")) {
            (None, None) => 0,
            (None, Some(_)) => return Err(()),
            (Some(d), None) => d,
            (Some(_), Some(_)) => u8::try_from(op.int_attr(itn, "rm").ok_or(())?).ok().filter(|r| valid_rm(*r)).ok_or(())?,
        };
        let mut rs = [ValueId::default(); 3];
        rs[..op.operands().len()].copy_from_slice(op.operands());
        Ok(Fields { rs, rd: reg_result(op.result_types(), itn)?, rm })
    }

    pub(super) fn ir_parse<'a, D: Reg>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields<D>, ParseError> {
        let names: &[&str] = if self.rm.is_some() { &["rm"] } else { &[] };
        let IrParts { operands, attrs, results, .. } = ir_parse(ssa, p, usize::from(self.srcs), names)?;
        let rm = match (self.rm, attrs.first().copied().flatten()) {
            (None, _) => 0,
            (Some(d), None) => d,
            (Some(_), Some(v)) => match u8::try_from(v) {
                Ok(r) if valid_rm(r) => r,
                _ => return p.err(format!("舍入模式 {v} 无效")),
            },
        };
        let Ok(rd) = reg_result(&results, ssa.interners()) else {
            return p.err(format!("结果必须是 !{}", D::TYPE));
        };
        let mut rs = [ValueId::default(); 3];
        rs[..operands.len()].copy_from_slice(&operands);
        Ok(Fields { rs, rd, rm })
    }

    pub(super) fn ir_print<D: Reg>(&self, f: &Fields<D>, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let attrs: Vec<(&str, i64)> = match self.rm {
            Some(d) if f.rm != d => alloc::vec![("rm", i64::from(f.rm))],
            _ => Vec::new(),
        };
        ir_print(ssa, p, self.srcs(f), None, &attrs, &[f.rd.ty()])
    }

    /// 读一个源寄存器名，返回它的单元与类型
    fn asm_src<'a>(&self, p: &mut AsmCursor<'_>) -> Result<(u32, mlircontext::Type<'a>), ParseError> {
        if self.src_fp {
            let r: Fpr = super::common::asm_reg(p)?;
            Ok((r.unit(), r.ty()))
        } else {
            let r: Gpr = super::common::asm_reg(p)?;
            Ok((Reg::unit(&r), r.ty()))
        }
    }

    pub(super) fn asm_parse<'a, D: Reg>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields<D>, ParseError> {
        let m = p.word()?;
        let alias = match self.alias {
            Alias::Same(a) | Alias::Swap(a) if a == m => Some(self.alias),
            _ if m == self.mnemonic => None,
            _ => return p.err(format!("不是 {}", self.mnemonic)),
        };
        let rd: D = super::common::asm_reg(p)?;
        let n = if matches!(alias, Some(Alias::Same(_))) { 1 } else { usize::from(self.srcs) };
        let mut srcs = Vec::with_capacity(n);
        for _ in 0..n {
            p.expect(",")?;
            srcs.push(self.asm_src(p)?);
        }
        let rm = match self.rm {
            Some(_) if p.eat(",") => {
                let w = p.word()?;
                match RM.iter().position(|r| !r.is_empty() && *r == w) {
                    Some(r) => r as u8,
                    None => return p.err(format!("舍入模式 `{w}` 无效")),
                }
            }
            Some(d) => d,
            None => 0,
        };
        p.end_line()?;
        match alias {
            Some(Alias::Same(_)) => srcs.push(srcs[0].clone()),
            Some(Alias::Swap(_)) => srcs.swap(0, 1),
            _ => {}
        }
        let mut rs = [ValueId::default(); 3];
        for (i, (unit, ty)) in srcs.into_iter().enumerate() {
            rs[i] = p.read_reg(ssa, unit, ty);
        }
        p.def_reg(rd.def_unit());
        Ok(Fields { rs, rd, rm })
    }

    /// 源寄存器 `v` 的汇编名
    fn src_name(&self, ssa: &SsaCfg<'_>, v: ValueId) -> Result<&'static str, PrintError> {
        if self.src_fp { reg_name(reg_of::<Fpr>(ssa, v, self.op)?, self.op) } else { reg_name(reg_of::<Gpr>(ssa, v, self.op)?, self.op) }
    }

    /// 源寄存器 `v` 的物理编号
    fn src_num(&self, ssa: &SsaCfg<'_>, v: ValueId) -> Result<u32, PrintError> {
        if self.src_fp { reg_phys(reg_of::<Fpr>(ssa, v, self.op)?, self.op) } else { reg_phys(reg_of::<Gpr>(ssa, v, self.op)?, self.op) }
    }

    pub(super) fn asm_print<D: Reg>(&self, f: &Fields<D>, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let rd = reg_name(f.rd, self.op)?;
        let mut names = Vec::new();
        for &v in self.srcs(f) {
            names.push(self.src_name(ssa, v)?);
        }
        let rm = match self.rm {
            Some(d) if f.rm != d => format!(", {}", RM[usize::from(f.rm & 7)]),
            _ => String::new(),
        };
        if let Alias::Same(a) = self.alias
            && names[0] == names[1]
        {
            return Ok(format!("{a} {rd}, {}{rm}", names[0]));
        }
        Ok(format!("{} {rd}, {}{rm}", self.mnemonic, names.join(", ")))
    }

    pub(super) fn mc_parse<'a, D: Reg>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields<D>, ParseError> {
        let Some(w) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if w & self.mask() != self.bits {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        let rm = if self.rm.is_some() { ((w >> 12) & 7) as u8 } else { 0 };
        if !valid_rm(rm) {
            return p.err(format!("{}：保留的舍入模式 {rm}", self.mnemonic));
        }
        p.advance(4);
        let mut rs = [ValueId::default(); 3];
        for (i, lsb) in [15, 20, 27].into_iter().take(usize::from(self.srcs)).enumerate() {
            let n = ((w >> lsb) & 31) as u8;
            rs[i] = if self.src_fp {
                let r = Fpr::f(n);
                p.read_reg(ssa, r.unit(), r.ty())
            } else {
                let r = Gpr::x(n);
                p.read_reg(ssa, Reg::unit(&r), r.ty())
            };
        }
        let rd = D::phys(((w >> 7) & 31) as u8);
        p.def_reg(rd.def_unit());
        Ok(Fields { rs, rd, rm })
    }

    pub(super) fn mc_print<D: Reg>(&self, f: &Fields<D>, ssa: &SsaCfg<'_>) -> Result<u32, PrintError> {
        let mut w = self.bits | u32::from(f.rm) << 12 | reg_phys(f.rd, self.op)? << 7;
        for (&v, lsb) in self.srcs(f).iter().zip([15, 20, 27]) {
            w |= self.src_num(ssa, v)? << lsb;
        }
        Ok(w)
    }
}
