//! 跳转并链接一族的共用实现：`jal`、`jalr`、`jr`（含 `ret`）、`call`、`tail`（伪 op）。不是 op。
//!
//! ```text
//! jal    imm[20|10:1|11|19:12] rd 1101111                  rd ≠ x0（rd = x0 是块跳转 `j`，见 `jump.rs`）
//! jalr   imm[11:0] rs1 000 rd 1100111                       rd ≠ x0
//! jr     imm[11:0] rs1 000 00000 1100111                    jalr x0：间接跳转，终结 op，没有 successor
//! call   auipc ra, 0 ; jalr ra, 0(ra)                       8 字节，fixup `call`（登记在 auipc 上）；只从汇编 / IR 来
//! tail   auipc t1, 0 ; jalr zero, 0(t1)                     尾调用：同上，终结 op，没有 successor（借用 t1，不作结果）
//! ```
//!
//! - `jal` 的目标是符号（fixup `jal`）或已知偏移（[`PcRel`]）；`jalr` 的偏移可为 `%lo(foo)`（[`Lo12`]）。
//! - 汇编（按 llvm-mc）：rd 为 `ra` 时省略（`jalr` 偏移是符号时不省）：`jal foo`、`jalr a0`、`jalr 4(a0)`；否则 `jal t0, foo`、`jalr t0, a0`、`jalr t0, 8(a0)`；
//!   `jr a0`、`jr 4(a0)`、`ret`（`jr ra`）。`call foo` / `tail foo` 读回机器码得到 `auipc` + `jalr` / `jr` 两个 op。
//! - IR 文字：`jal` ` @foo : -> !riscv.x<1>` / ` [offset = 8] : -> ..`；`jalr` ` %rs1 [offset = 4] : !riscv.x<10> -> !riscv.x<1>`；
//! - 压缩编码（C 扩展，见 `rvc.rs`）：偏移为 0 的 `jr` → `c.jr`、`jalr ra` → `c.jalr`。
//!   `jr` ` %rs1 [offset = 0] : !riscv.x<1> -> ()`；`call` ` @foo : -> !riscv.x<1>`；`tail` ` @foo : -> ()`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState, Type, ValueId};

use super::common::{IrParts, asm_gpr, enc_i, gpr_of, gpr_result, imm_i, int, int_attr, ir_parse, ir_print, name, phys, rd_of, rs1_of};
use super::fixups::{CALL, JAL, LO12_I, check_offset, dec_j, enc_j};
use super::reg::Gpr;
use super::rvc::{self, Ops, Rvc};
use super::symbol::{Lo12, PcRel, Symbol};
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// 一族中的成员
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Jal,
    Jalr,
    Jr,
    Call,
    Tail,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) kind: Kind,
    /// 压缩形式
    pub(super) rvc: &'static [Rvc],
}

/// 各成员共有的字段（不用的为默认值）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// `jalr` / `jr` 的基址
    pub(super) rs1: ValueId,
    /// 链接寄存器（`jr` 没有）
    pub(super) rd: Gpr,
    /// `jal` / `call` 的目标
    pub(super) target: PcRel,
    /// `jalr` / `jr` 的偏移
    pub(super) offset: Lo12,
    /// 压缩编码：`None` 随方言，`Some(false)` 不压，`Some(true)` 必须压
    pub(super) c: Option<bool>,
}

/// `auipc ra, 0`
const AUIPC_RA: u32 = 0x0000_0097;
/// `jalr ra, 0(ra)`
const JALR_RA: u32 = 0x0000_80E7;
/// `auipc t1, 0`
const AUIPC_T1: u32 = 0x0000_0317;
/// `jalr zero, 0(t1)`
const JR_T1: u32 = 0x0003_0067;

impl Form {
    /// （掩码，固定位）
    const fn mask_bits(&self) -> (u32, u32) {
        match self.kind {
            Kind::Jal => (0x7F, 0x6F),
            Kind::Jalr => (0x707F, 0x67),
            Kind::Jr => (0x7FFF, 0x67),
            Kind::Call | Kind::Tail => (0, 0),
        }
    }

    /// 机器码读入的模式（`call` / `tail` 没有）
    pub(super) const fn patterns(&self) -> &'static [(u64, u64)] {
        match self.kind {
            Kind::Jal => &[(0x7F, 0x6F)],
            Kind::Jalr => &[(0x707F, 0x67)],
            Kind::Jr => &[(0x7FFF, 0x67)],
            Kind::Call | Kind::Tail => &[],
        }
    }

    /// `call` / `tail`：两条指令的伪 op，目标只能是符号
    const fn pseudo(&self) -> bool {
        matches!(self.kind, Kind::Call | Kind::Tail)
    }

    /// 压缩候选（`jalr` / `jr`）
    fn cands(&self, rd: u8, rs1: u8, offset: &Lo12) -> Vec<(Rvc, Ops)> {
        let Lo12::Imm(imm) = *offset else { return Vec::new() };
        self.rvc.iter().map(|&r| (r, Ops { rd, rs1, rs2: 0, imm })).collect()
    }

    fn rd_num(&self, f: &Fields) -> Result<u8, PrintError> {
        if self.links() { phys(f.rd, self.op).map(|n| n as u8) } else { Ok(0) }
    }

    const fn has_base(&self) -> bool {
        matches!(self.kind, Kind::Jalr | Kind::Jr)
    }

    const fn links(&self) -> bool {
        !matches!(self.kind, Kind::Jr | Kind::Tail)
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let mut s = OperationState::default();
        if self.has_base() {
            s = s.operand(f.rs1);
        }
        if self.links() {
            s = s.result(f.rd.into());
        }
        let attrs = if self.has_base() {
            match &f.offset {
                Lo12::Imm(v) => alloc::vec![int("offset", *v)],
                Lo12::Symbol(sym) => sym.attrs(),
            }
        } else {
            f.target.attrs()
        };
        OperationState { attrs: attrs.into_iter().chain(rvc::c_attr(f.c)).collect(), ..s }
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let mut f = Fields::default();
        if self.has_base() {
            let &[rs1] = op.operands() else { return Err(()) };
            f.rs1 = rs1;
            f.offset = match Symbol::from_attrs(op)? {
                Some(s) => Lo12::Symbol(s),
                None => Lo12::Imm(int_attr(op, "offset")?),
            };
        } else {
            if !op.operands().is_empty() {
                return Err(());
            }
            f.target = PcRel::from_attrs(op)?;
            if self.pseudo() && !matches!(f.target, PcRel::Symbol(_)) {
                return Err(());
            }
        }
        if self.links() {
            f.rd = gpr_result(op.result_types())?;
        } else if !op.results().is_empty() {
            return Err(());
        }
        f.c = rvc::c_from_attrs(op)?;
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, symbol, attrs, results } = ir_parse(ssa, p, usize::from(self.has_base()), &["offset", "c"])?;
        let mut f = Fields::default();
        if self.has_base() {
            f.rs1 = operands[0];
            f.offset = match (symbol, attrs[0]) {
                (Some(s), None) => Lo12::Symbol(s),
                (None, Some(v)) if (-2048..2048).contains(&v) => Lo12::Imm(v),
                _ => return p.err("应为 12 位有符号的 `offset` 或一个符号"),
            };
        } else {
            f.target = match (symbol, attrs[0]) {
                (Some(s), None) => PcRel::Symbol(s),
                (None, Some(v)) if self.kind == Kind::Jal => PcRel::Offset(v),
                _ => return p.err(if self.pseudo() { "应为一个符号" } else { "应为 `offset` 或一个符号" }),
            };
        }
        if self.links() {
            let Ok(rd) = gpr_result(&results) else { return p.err("结果必须是 !riscv.x") };
            f.rd = rd;
        } else if !results.is_empty() {
            return p.err(format!("{} 没有结果", self.op));
        }
        f.c = rvc::c_from_ir(attrs[1]).or_else(|e| p.err(e))?;
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let results: Vec<Type<'_>> = if self.links() { alloc::vec![f.rd.into()] } else { Vec::new() };
        if self.has_base() {
            let attrs: Vec<(&str, i64)> = f.offset.imm().map(|v| ("offset", v)).into_iter().chain(rvc::c_ir(f.c)).collect();
            ir_print(ssa, p, &[f.rs1], f.offset.symbol(), &attrs, &results)
        } else {
            match &f.target {
                PcRel::Symbol(s) => ir_print(ssa, p, &[], Some(s), &[], &results),
                PcRel::Offset(o) => ir_print(ssa, p, &[], None, &[("offset", *o)], &results),
            }
        }
    }

    /// 汇编里下一个操作数是偏移（数或 `%lo`）而不是寄存器
    fn at_offset(p: &mut AsmCursor<'_>) -> bool {
        p.ws();
        let save = p.pos();
        let yes = p.eat("-") || p.eat("%") || p.word().is_ok_and(|w| w.starts_with(|c: char| c.is_ascii_digit()));
        p.reset(save);
        yes
    }

    /// 读 `rs` 或 `imm(rs)`
    fn asm_base(p: &mut AsmCursor<'_>) -> Result<(Gpr, Lo12), ParseError> {
        if Self::at_offset(p) {
            let off = Lo12::asm_parse(p)?;
            p.expect("(")?;
            let rs = asm_gpr(p)?;
            p.expect(")")?;
            Ok((rs, off))
        } else {
            Ok((asm_gpr(p)?, Lo12::Imm(0)))
        }
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        if let Some(r) = rvc::by_mnemonic(self.rvc, m) {
            let o = r.asm_parse(p)?;
            let rs = Gpr::x(o.rs1);
            let mut f = Fields { rs1: p.read_reg(ssa, rs.unit(), rs.into()), offset: Lo12::Imm(0), c: Some(true), ..Fields::default() };
            if self.links() {
                f.rd = Gpr::x(o.rd);
                p.def_reg(f.rd.def_unit());
            }
            return Ok(f);
        }
        let mut f = Fields { rd: Gpr::RA, ..Fields::default() };
        let base = match (self.kind, m) {
            (Kind::Jal, "jal") => {
                let save = p.pos();
                match asm_gpr(p) {
                    Ok(rd) if p.eat(",") => f.rd = rd,
                    _ => p.reset(save),
                }
                if f.rd == Gpr::ZERO {
                    return p.err("jal zero 是 j");
                }
                f.target = PcRel::asm_parse(p)?;
                if let PcRel::Offset(o) = f.target
                    && let Err(e) = check_offset(o, 21)
                {
                    return p.err(e);
                }
                None
            }
            (Kind::Call, "call") | (Kind::Tail, "tail") => {
                f.target = PcRel::Symbol(Symbol::asm_parse(p)?);
                None
            }
            (Kind::Jalr, "jalr") => {
                let (first, off) = Self::asm_base(p)?;
                let (rd, base) = if matches!(off, Lo12::Imm(0)) && p.eat(",") { (first, Self::asm_base(p)?) } else { (Gpr::RA, (first, off)) };
                if rd == Gpr::ZERO {
                    return p.err("jalr zero 是 jr");
                }
                f.rd = rd;
                Some(base)
            }
            (Kind::Jr, "ret") => Some((Gpr::RA, Lo12::Imm(0))),
            (Kind::Jr, "jr") => Some(Self::asm_base(p)?),
            (Kind::Jr, "jalr") => {
                if asm_gpr(p)? != Gpr::ZERO {
                    return p.err("不是 jalr zero");
                }
                p.expect(",")?;
                Some(Self::asm_base(p)?)
            }
            _ => return p.err(format!("不是 {}", self.op)),
        };
        p.end_line()?;
        if let Some((rs, off)) = base {
            f.rs1 = p.read_reg(ssa, rs.unit(), rs.into());
            f.offset = off;
        }
        if self.links() {
            p.def_reg(f.rd.def_unit());
        } else {
            f.rd = Gpr::default();
        }
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        if f.c == Some(true) {
            let rs1 = phys(gpr_of(ssa, f.rs1, self.op)?, self.op)? as u8;
            return rvc::asm_text(self.op, &self.cands(self.rd_num(f)?, rs1, &f.offset));
        }
        // rd 为 ra 时省略（偏移是 `%lo` 符号时不省，同 llvm-mc）
        let rd = if !self.links() || (f.rd == Gpr::RA && f.offset.symbol().is_none()) { String::new() } else { format!("{}, ", name(f.rd, self.op)?) };
        let base = |f: &Fields| -> Result<String, PrintError> {
            let rs = name(gpr_of(ssa, f.rs1, self.op)?, self.op)?;
            Ok(match &f.offset {
                Lo12::Imm(0) => String::from(rs),
                o => format!("{}({rs})", o.asm()),
            })
        };
        Ok(match self.kind {
            Kind::Jal => format!("jal {rd}{}", self.jal_target(f)?),
            Kind::Call => format!("call {}", f.target.asm()),
            Kind::Tail => format!("tail {}", f.target.asm()),
            Kind::Jalr => format!("jalr {rd}{}", base(f)?),
            Kind::Jr if gpr_of(ssa, f.rs1, self.op)? == Gpr::RA && f.offset == Lo12::Imm(0) => String::from("ret"),
            Kind::Jr => format!("jr {}", base(f)?),
        })
    }

    fn jal_target(&self, f: &Fields) -> Result<String, PrintError> {
        if let PcRel::Offset(o) = f.target {
            check_offset(o, 21).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        }
        Ok(f.target.asm())
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let (mask, bits) = self.mask_bits();
        if self.pseudo() {
            return p.err("call / tail 读回机器码是 auipc + jalr / jr");
        }
        let word = p.peek_u64_le();
        if rvc::is_compressed(word) {
            if !rvc::has_c(p.features()) {
                return p.err("压缩指令：方言没开 C 扩展");
            }
            let w = word as u16;
            let Some((_, o)) = rvc::decode_any(self.rvc, w) else { return p.err(format!("不是 {} 的压缩编码", self.op)) };
            p.advance(2);
            let rs = Gpr::x(o.rs1);
            let mut f = Fields { rs1: p.read_reg(ssa, rs.unit(), rs.into()), offset: Lo12::Imm(0), ..Fields::default() };
            let auto = self.cands(o.rd, o.rs1, &f.offset).iter().find_map(|(r, o)| r.encode(o));
            f.c = rvc::c_of(auto, Some(w));
            if self.links() {
                f.rd = Gpr::x(o.rd);
                p.def_reg(f.rd.def_unit());
            }
            return Ok(f);
        }
        let Some(w) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if w & mask != bits {
            return p.err(format!("不是 {} 的编码", self.op));
        }
        let rd = rd_of(w);
        if self.links() && rd == Gpr::ZERO {
            return p.err("rd 为 x0：是 j / jr");
        }
        p.advance(4);
        let mut f = Fields::default();
        if self.kind == Kind::Jal {
            f.target = PcRel::Offset(dec_j(w));
        } else {
            let rs = rs1_of(w);
            f.rs1 = p.read_reg(ssa, rs.unit(), rs.into());
            f.offset = Lo12::Imm(imm_i(w));
            let rd = if self.links() { rd.num.unwrap_or(0) } else { 0 };
            if rvc::has_c(p.features()) {
                let auto = self.cands(rd, rs.num.unwrap_or(0), &f.offset).iter().find_map(|(r, o)| r.encode(o));
                f.c = rvc::c_of(auto, None);
            }
        }
        if self.links() {
            f.rd = rd;
            p.def_reg(rd.def_unit());
        }
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let (_, bits) = self.mask_bits();
        match self.kind {
            Kind::Call => {
                if f.rd != Gpr::RA {
                    return Err(PrintError::new(format!("{}: 链接寄存器只能是 ra", self.op)));
                }
                let PcRel::Symbol(s) = &f.target else { return Err(PrintError::new(format!("{}: 目标应为符号", self.op))) };
                out.u32_le(AUIPC_RA);
                out.u32_le(JALR_RA);
                out.fixup(0, CALL, Target::Symbol(s.name.clone()), s.addend);
            }
            Kind::Tail => {
                let PcRel::Symbol(s) = &f.target else { return Err(PrintError::new(format!("{}: 目标应为符号", self.op))) };
                out.u32_le(AUIPC_T1);
                out.u32_le(JR_T1);
                out.fixup(0, CALL, Target::Symbol(s.name.clone()), s.addend);
            }
            Kind::Jal => {
                let rd = phys(f.rd, self.op)?;
                if rd == 0 {
                    return Err(PrintError::new(format!("{}: rd 不能是 x0", self.op)));
                }
                match &f.target {
                    PcRel::Offset(o) => {
                        self.jal_target(f)?;
                        out.u32_le(bits | rd << 7 | enc_j(*o));
                    }
                    PcRel::Symbol(s) => {
                        out.u32_le(bits | rd << 7);
                        out.fixup(0, JAL, Target::Symbol(s.name.clone()), s.addend);
                    }
                }
            }
            Kind::Jalr | Kind::Jr => {
                let rs1 = phys(gpr_of(ssa, f.rs1, self.op)?, self.op)?;
                if let Some(h) = rvc::choose(f.c, out.features(), self.op, &self.cands(self.rd_num(f)?, rs1 as u8, &f.offset))? {
                    out.u16_le(h);
                    return Ok(());
                }
                let rd = if self.links() { phys(f.rd, self.op)? } else { 0 };
                if self.links() && rd == 0 {
                    return Err(PrintError::new(format!("{}: rd 不能是 x0", self.op)));
                }
                let rs = phys(gpr_of(ssa, f.rs1, self.op)?, self.op)?;
                let imm = match &f.offset {
                    Lo12::Imm(v) if (-2048..2048).contains(v) => *v,
                    Lo12::Imm(v) => return Err(PrintError::new(format!("{}: 偏移 {v} 超出 12 位", self.op))),
                    Lo12::Symbol(_) => 0,
                };
                out.u32_le(bits | enc_i(imm) | rs << 15 | rd << 7);
                if let Lo12::Symbol(s) = &f.offset {
                    out.fixup(0, LO12_I, Target::Symbol(s.name.clone()), s.addend);
                }
            }
        }
        Ok(())
    }
}
