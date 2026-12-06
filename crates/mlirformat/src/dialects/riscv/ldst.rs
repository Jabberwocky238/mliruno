//! 取数 / 存数一族的共用实现：`lb`、`lh`、`lw`、`ld`、`lbu`、`lhu`、`lwu`，`sb`、`sh`、`sw`、`sd`，
//! 浮点的 `flw`、`fld`、`fsw`、`fsd`（数据是浮点寄存器，[`Fields`] 的类型参数为 [`Fpr`](super::reg::Fpr)）。不是 op。
//!
//! ```text
//! 31        20 19 15 14  12 11       7 6      0
//!    imm[11:0]   rs1  funct3         rd  0000011      取数；funct3：000 b，001 h，010 w，011 d，100 bu，101 hu，110 wu
//! imm[11:5] rs2  rs1  funct3  imm[4:0]   0100011      存数；funct3：000 b，001 h，010 w，011 d
//!    imm[11:0]   rs1  funct3         rd  0000111      浮点取数；funct3：010 w，011 d
//! imm[11:5] rs2  rs1  funct3  imm[4:0]   0100111      浮点存数
//! ```
//!
//! - 偏移是 12 位有符号数，或 `%lo(foo)` 符号（[`Lo12`]；取数 fixup `lo12_i`，存数 `lo12_s`）。
//! - 汇编：`ld ra, 8(sp)`、`sw a0, %lo(foo)(a1)`。
//! - 压缩编码（C 扩展，见 `rvc.rs`）：`lw` / `ld` / `fld` → `c.lw` … 或以 sp 为基址的 `c.lwsp` …，存数同。符号偏移不压。
//! - IR 文字：取数 ` %rs1 [offset = 8] : !riscv.x<2> -> !riscv.x<1>`；
//!   存数 ` %rs2, %rs1 [offset = 8] : !riscv.x<1>, !riscv.x<2> -> ()`（数据在前，基址在后）；符号写在 operand 之后：`, @foo`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState, ValueId};

use super::fixups::{LO12_I, LO12_S};
use super::common::{IrParts, asm_gpr, asm_reg, enc_i, enc_s, gpr_of, imm_i, imm_s, int, int_attr, ir_parse, ir_print, name, phys, reg_name, reg_of, reg_phys, reg_result};
use super::reg::{Gpr, Reg};
use super::rvc::{self, Ops, Rvc};
use super::symbol::{Lo12, Symbol};
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    pub(super) funct3: u32,
    pub(super) store: bool,
    /// 浮点取数 / 存数（opcode 0000111 / 0100111）
    pub(super) fp: bool,
    /// 压缩形式（优先次序）
    pub(super) rvc: &'static [Rvc],
}

/// 各成员共有的字段（取数不用 `data`，存数不用 `rd`）；`R` 为数据寄存器的类
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields<R = Gpr> {
    /// 存数的数据 rs2
    pub(super) data: ValueId,
    /// 基址 rs1
    pub(super) rs1: ValueId,
    /// 取数的结果
    pub(super) rd: R,
    pub(super) offset: Lo12,
    /// 压缩编码：`None` 随方言，`Some(false)` 不压，`Some(true)` 必须压
    pub(super) c: Option<bool>,
}

const MASK: u32 = 0x0000_707F;

impl Form {
    const fn bits(&self) -> u32 {
        self.funct3 << 12 | if self.store { 0x23 } else { 0x03 } | if self.fp { 0x04 } else { 0 }
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    fn attrs<'a, R>(f: &Fields<R>) -> Vec<mlircontext::NamedAttr<'a>> {
        let mut a = match &f.offset {
            Lo12::Imm(v) => alloc::vec![int("offset", *v)],
            Lo12::Symbol(s) => s.attrs(),
        };
        a.extend(rvc::c_attr(f.c));
        a
    }

    /// 压缩候选：数据寄存器 `data`（取数为 rd，存数为 rs2）、基址 `base`
    fn cands(&self, data: u8, base: u8, offset: &Lo12) -> Vec<(Rvc, Ops)> {
        let Lo12::Imm(imm) = *offset else { return Vec::new() };
        let o = if self.store { Ops { rs1: base, rs2: data, imm, ..Ops::default() } } else { Ops { rd: data, rs1: base, imm, ..Ops::default() } };
        self.rvc.iter().map(|&r| (r, o)).collect()
    }

    /// 物理编号（数据，基址）
    fn nums<R: Reg>(&self, f: &Fields<R>, ssa: &SsaCfg<'_>) -> Result<(u32, u32), PrintError> {
        let data = if self.store { reg_phys(reg_of::<R>(ssa, f.data, self.op)?, self.op)? } else { reg_phys(f.rd, self.op)? };
        Ok((data, phys(gpr_of(ssa, f.rs1, self.op)?, self.op)?))
    }

    /// 读到的数据寄存器 `data`、基址 `base` 建成字段（读寄存器、登记写）
    fn build<'a, R: Reg>(&self, ssa: &mut SsaCfg<'a>, read: &mut dyn FnMut(&mut SsaCfg<'a>, u32, mlircontext::Type<'a>) -> ValueId, data: R, base: Gpr, offset: Lo12, c: Option<bool>) -> Fields<R> {
        let mut f = Fields { offset, c, ..Fields::default() };
        if self.store {
            f.data = read(ssa, data.unit(), data.ty());
            f.rs1 = read(ssa, base.unit(), base.into());
        } else {
            f.rs1 = read(ssa, base.unit(), base.into());
            f.rd = data;
        }
        f
    }

    pub(super) fn state<'a, R: Reg>(&self, f: &Fields<R>) -> OperationState<'a> {
        let s = if self.store {
            OperationState::default().operand(f.data).operand(f.rs1)
        } else {
            OperationState::default().operand(f.rs1).result(f.rd.ty())
        };
        OperationState { attrs: Self::attrs(f), ..s }
    }

    pub(super) fn try_from<R: Reg>(&self, op: &Operation<'_>) -> Result<Fields<R>, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let offset = match Symbol::from_attrs(op)? {
            Some(s) => Lo12::Symbol(s),
            None => Lo12::Imm(int_attr(op, "offset")?),
        };
        if self.store {
            let &[data, rs1] = op.operands() else { return Err(()) };
            if !op.results().is_empty() {
                return Err(());
            }
            Ok(Fields { data, rs1, offset, c: rvc::c_from_attrs(op)?, ..Fields::default() })
        } else {
            let &[rs1] = op.operands() else { return Err(()) };
            Ok(Fields { rs1, rd: reg_result(op.result_types())?, offset, c: rvc::c_from_attrs(op)?, ..Fields::default() })
        }
    }

    pub(super) fn ir_parse<'a, R: Reg>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields<R>, ParseError> {
        let IrParts { operands, symbol, attrs, results } = ir_parse(ssa, p, if self.store { 2 } else { 1 }, &["offset", "c"])?;
        let offset = match (symbol, attrs[0]) {
            (Some(s), None) => Lo12::Symbol(s),
            (None, Some(v)) if (-2048..2048).contains(&v) => Lo12::Imm(v),
            _ => return p.err("应为 12 位有符号的 `offset` 或一个符号"),
        };
        let c = rvc::c_from_ir(attrs[1]).or_else(|e| p.err(e))?;
        if self.store {
            if !results.is_empty() {
                return p.err("存数没有结果");
            }
            Ok(Fields { data: operands[0], rs1: operands[1], offset, c, ..Fields::default() })
        } else {
            let Ok(rd) = reg_result(&results) else {
                return p.err(format!("结果必须是 !{}", R::TYPE));
            };
            Ok(Fields { rs1: operands[0], rd, offset, c, ..Fields::default() })
        }
    }

    pub(super) fn ir_print<R: Reg>(&self, f: &Fields<R>, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let attrs: Vec<(&str, i64)> = f.offset.imm().map(|v| ("offset", v)).into_iter().chain(rvc::c_ir(f.c)).collect();
        if self.store {
            ir_print(ssa, p, &[f.data, f.rs1], f.offset.symbol(), &attrs, &[])
        } else {
            ir_print(ssa, p, &[f.rs1], f.offset.symbol(), &attrs, &[f.rd.ty()])
        }
    }

    pub(super) fn asm_parse<'a, R: Reg>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields<R>, ParseError> {
        let m = p.word()?;
        let (data, base, offset, c) = if let Some(r) = rvc::by_mnemonic(self.rvc, m) {
            let o = r.asm_parse(p)?;
            (R::phys(if self.store { o.rs2 } else { o.rd }), Gpr::x(o.rs1), Lo12::Imm(o.imm), Some(true))
        } else {
            if m != self.mnemonic {
                return p.err(format!("不是 {}", self.mnemonic));
            }
            let r: R = asm_reg(p)?;
            p.expect(",")?;
            let offset = Lo12::asm_parse(p)?;
            p.expect("(")?;
            let base = asm_gpr(p)?;
            p.expect(")")?;
            p.end_line()?;
            (r, base, offset, None)
        };
        let f = self.build(ssa, &mut |s, u, t| p.read_reg(s, u, t), data, base, offset, c);
        if !self.store {
            p.def_reg(data.def_unit());
        }
        Ok(f)
    }

    pub(super) fn asm_print<R: Reg>(&self, f: &Fields<R>, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        if f.c == Some(true) {
            let (data, base) = self.nums(f, ssa)?;
            return rvc::asm_text(self.op, &self.cands(data as u8, base as u8, &f.offset));
        }
        let base = gpr_of(ssa, f.rs1, self.op)?;
        let r: R = if self.store { reg_of(ssa, f.data, self.op)? } else { f.rd };
        Ok(format!("{} {}, {}({})", self.mnemonic, reg_name(r, self.op)?, f.offset.asm(), name(base, self.op)?))
    }

    pub(super) fn mc_parse<'a, R: Reg>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields<R>, ParseError> {
        let word = p.peek_u64_le();
        let (data, base, offset, got) = if rvc::is_compressed(word) {
            if !rvc::has_c(p.features()) {
                return p.err("压缩指令：方言没开 C 扩展");
            }
            let w = word as u16;
            let Some((_, o)) = rvc::decode_any(self.rvc, w) else { return p.err(format!("不是 {} 的压缩编码", self.mnemonic)) };
            p.advance(2);
            (if self.store { o.rs2 } else { o.rd }, o.rs1, Lo12::Imm(o.imm), Some(w))
        } else {
            let Some(w) = p.peek_u32_le() else { return p.err("不足 4 字节") };
            if w & MASK != self.bits() {
                return p.err(format!("不是 {} 的编码", self.mnemonic));
            }
            p.advance(4);
            let data = if self.store { (w >> 20) & 31 } else { (w >> 7) & 31 };
            let imm = if self.store { imm_s(w) } else { imm_i(w) };
            (data as u8, ((w >> 15) & 31) as u8, Lo12::Imm(imm), None)
        };
        let auto = if rvc::has_c(p.features()) { self.cands(data, base, &offset).iter().find_map(|(r, o)| r.encode(o)) } else { None };
        let data = R::phys(data);
        let f = self.build(ssa, &mut |s, u, t| p.read_reg(s, u, t), data, Gpr::x(base), offset, rvc::c_of(auto, got));
        if !self.store {
            p.def_reg(data.def_unit());
        }
        Ok(f)
    }

    pub(super) fn mc_print<R: Reg>(&self, f: &Fields<R>, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let (data, base) = self.nums(f, ssa)?;
        if let Some(h) = rvc::choose(f.c, out.features(), self.op, &self.cands(data as u8, base as u8, &f.offset))? {
            out.u16_le(h);
            return Ok(());
        }
        let imm = match &f.offset {
            Lo12::Imm(v) if (-2048..2048).contains(v) => *v,
            Lo12::Imm(v) => return Err(PrintError::new(format!("{}: 偏移 {v} 超出 12 位", self.op))),
            Lo12::Symbol(_) => 0,
        };
        let word = if self.store {
            self.bits() | enc_s(imm) | data << 20 | base << 15
        } else {
            self.bits() | enc_i(imm) | base << 15 | data << 7
        };
        out.u32_le(word);
        if let Lo12::Symbol(s) = &f.offset {
            out.fixup(0, if self.store { LO12_S } else { LO12_I }, Target::Symbol(s.name.clone()), s.addend);
        }
        Ok(())
    }
}
