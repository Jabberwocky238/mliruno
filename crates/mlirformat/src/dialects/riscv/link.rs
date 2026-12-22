//! 跳转并链接一族的共用实现：`jal`、`jalr`、`jr`（含 `ret`）、`call`、`tail`（伪 op）。不是 op。
//!
//! ```text
//! jal    imm[20|10:1|11|19:12] rd 1101111                  rd ≠ x0（rd = x0 是块跳转 `j`，见 `jump.rs`）
//! c.jal  001 imm[11|4|9:8|10|6|7|3:1|5] 01                 16 位（C 扩展，只在 RV32），链接寄存器为 ra，±2KB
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
//! - 压缩编码（C 扩展，见 `rvc.rs`；对应的压缩 op 注册了才压）：偏移为 0 的 `jr` → `c.jr`、`jalr ra` → `c.jalr`；
//!   RV32 上 `jal ra` → `c.jal`（同 llvm-mc：偏移放得进就压，目标是符号时也压，fixup `rvc_jump`）。
//!   `jr` ` %rs1 [offset = 0] : !riscv.x<1> -> ()`；`call` ` @foo : -> !riscv.x<1>`；`tail` ` @foo : -> ()`
//! - 隐式读写（同 LLVM MIR 的 `implicit $x10` / `implicit-def $x10`）：返回值、调用参数、调用破坏的寄存器。
//!   隐式读是 operand 的最后一组，IR 写作 ` implicit(%a0, %a1)`（类型列在最后）；隐式写是结果的最后一组，类型须为物理寄存器
//!   （[`AnyReg`]），跟在链接寄存器之后。汇编不打印，读汇编 / 机器码得到空。
//!   分组：operand `[rs1] [pcrel_lo 配对值 0/1 个] [隐式读…]`（没有基址的只有 `[隐式读…]`），结果 `[rd] [隐式写…]`。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, Operation, OperationState, Part, Type, ValueId};

use super::common::{IrParts, IrRef, asm_gpr, enc_i, gpr_of, imm_i, ir_parse, ir_print_lo, name, phys, rd_of, rs1_of};
use super::fixups::{CALL, JAL, RVC_JUMP, check_offset, dec_j, enc_j};
use super::reg::{AnyReg, Gpr};
use super::rvc::{self, L_J, Ops, Rvc};
use super::symbol::{Lo12, PcRel, Symbol};
use crate::{AsmCursor, AsmPrinter, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// 一族中的成员
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Jal,
    /// `c.jal`（RV32）
    CJal,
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
    /// `%pcrel_lo` 配对的 `auipc` 的结果
    pub(super) pair: Option<ValueId>,
    /// 隐式读
    pub(super) implicit_uses: Vec<ValueId>,
    /// 隐式写（物理寄存器）
    pub(super) implicit_defs: Vec<AnyReg>,
}

/// `auipc ra, 0`
const AUIPC_RA: u32 = 0x0000_0097;
/// `jalr ra, 0(ra)`
const JALR_RA: u32 = 0x0000_80E7;
/// `auipc t1, 0`
const AUIPC_T1: u32 = 0x0000_0317;
/// `jalr zero, 0(t1)`
const JR_T1: u32 = 0x0003_0067;
/// `c.jal` 的固定位（掩码，值）
const C_JAL: (u16, u16) = (0xE003, 0x2001);
/// `c.jal` 的 op 名
const C_JAL_OP: &str = "riscv.c_jal";

/// `c.jal` 的位移放得进（±2KB，偶数）
fn c_jal_fits(off: i64) -> bool {
    rvc::gather(L_J, rvc::scatter(L_J, off), true) == off
}

impl Form {
    /// （掩码，固定位）
    const fn mask_bits(&self) -> (u32, u32) {
        match self.kind {
            Kind::Jal => (0x7F, 0x6F),
            Kind::CJal => (C_JAL.0 as u32, C_JAL.1 as u32),
            Kind::Jalr => (0x707F, 0x67),
            Kind::Jr => (0x7FFF, 0x67),
            Kind::Call | Kind::Tail => (0, 0),
        }
    }

    /// 机器码读入的模式（`call` / `tail` 没有）
    pub(super) const fn patterns(&self) -> &'static [(u64, u64)] {
        match self.kind {
            Kind::Jal => &[(0x7F, 0x6F)],
            Kind::CJal => &[(C_JAL.0 as u64, C_JAL.1 as u64)],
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

    pub(super) fn state<'a>(&self, f: &Fields, itn: &mlircontext::Interners) -> OperationState<'a> {
        let mut s = OperationState::default();
        if self.has_base() {
            s = s.operand(f.rs1).operands(f.pair);
        }
        s = s.operands(f.implicit_uses.iter().copied());
        if self.links() {
            s = s.result_ty(itn.legacy_ty(&Type::from(f.rd)));
        }
        s = s.results_ty((f.implicit_defs.iter().map(|&r| Type::from(r))).into_iter().map(|t| itn.legacy_ty(&t)));
        let attrs = if self.has_base() {
            f.offset.attrs("offset")
        } else {
            f.target.attrs()
        };
        s.with_attrs(itn, attrs)
    }

    pub(super) fn from_op(&self, op: &Operation<'_>, itn: &Interners) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let mut f = Fields::default();
        let (uses, defs) = (usize::from(self.has_base()) * 2, usize::from(self.links()));
        if op.group_sizes(Part::Operands).len() != uses + 1 || op.group_sizes(Part::Results).len() != defs + 1 {
            return Err(());
        }
        f.implicit_uses = op.operand_group(uses).to_vec();
        f.implicit_defs = op.result_types()[op.group_range(Part::Results, defs)].iter().map(|&t| phys_reg(itn.legacy_type(t))).collect::<Result<_, _>>()?;
        if self.has_base() {
            let (&[rs1], pair) = (op.operand_group(0), op.operand_group(1)) else { return Err(()) };
            if pair.len() > 1 {
                return Err(());
            }
            f.rs1 = rs1;
            f.pair = pair.first().copied();
            f.offset = Lo12::from_op(op, itn, "offset", f.pair.is_some())?;
        } else {
            f.target = PcRel::from_attrs(op, itn)?;
            if self.pseudo() && !matches!(f.target, PcRel::Symbol(_)) {
                return Err(());
            }
        }
        if self.links() {
            let r = op.group_range(Part::Results, 0);
            if r.len() != 1 {
                return Err(());
            }
            f.rd = Gpr::try_from(itn.legacy_type(op.result_types()[r.start]))?;
        }
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, symbol, pcrel, implicit, attrs, results } = ir_parse(ssa, p, usize::from(self.has_base()), &["offset"])?;
        let mut f = Fields { implicit_uses: implicit, ..Fields::default() };
        if self.has_base() {
            f.rs1 = operands[0];
            let Some(offset) = Lo12::from_ir(symbol, pcrel.is_some(), attrs[0]) else {
                return p.err("应为 12 位有符号的 `offset`、一个符号或 `pcrel_lo(..)`");
            };
            f.offset = offset;
            f.pair = pcrel;
        } else {
            if pcrel.is_some() {
                return p.err(format!("{} 没有 pcrel_lo", self.op));
            }
            f.target = match (symbol, attrs[0]) {
                (Some(s), None) => PcRel::Symbol(s),
                (None, Some(v)) if matches!(self.kind, Kind::Jal | Kind::CJal) => PcRel::Offset(v),
                _ => return p.err(if self.pseudo() { "应为一个符号" } else { "应为 `offset` 或一个符号" }),
            };
        }
        let itn = ssa.interners();
        let mut rest = results.as_slice();
        if self.links() {
            let Some((Ok(rd), tail)) = rest.split_first().map(|(&t, tail)| (Gpr::try_from(itn.legacy_type(t)), tail)) else { return p.err("结果必须是 !riscv.x") };
            f.rd = rd;
            rest = tail;
        }
        let Ok(defs) = rest.iter().map(|&t| phys_reg(itn.legacy_type(t))).collect::<Result<Vec<_>, _>>() else {
            return p.err("隐式写的结果须为物理寄存器");
        };
        f.implicit_defs = defs;
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut results: Vec<Type<'_>> = if self.links() { alloc::vec![f.rd.into()] } else { Vec::new() };
        results.extend(f.implicit_defs.iter().map(|&r| Type::from(r)));
        let uses = &f.implicit_uses;
        if self.has_base() {
            let attrs: Vec<(&str, i64)> = f.offset.imm().map(|v| ("offset", v)).into_iter().collect();
            ir_print_lo(ssa, p, &[f.rs1], f.offset.ir_ref(f.pair), uses, &attrs, &results)
        } else {
            match &f.target {
                PcRel::Symbol(s) => ir_print_lo(ssa, p, &[], IrRef::Symbol(s), uses, &[], &results),
                PcRel::Offset(o) => ir_print_lo(ssa, p, &[], IrRef::None, uses, &[("offset", *o)], &results),
            }
        }
    }

    /// 汇编里下一个操作数是偏移（数或 `%lo`）而不是寄存器
    fn at_offset(p: &mut AsmCursor<'_>) -> bool {
        p.ws();
        let save = p.pos();
        let yes = p.eat("-") || p.eat("+") || p.eat("%") || p.word().is_ok_and(|w| w.starts_with(|c: char| c.is_ascii_digit()));
        p.reset(save);
        yes
    }

    /// 读 `rs` 或 `imm(rs)`
    fn asm_base(ssa: &SsaCfg<'_>, p: &mut AsmCursor<'_>) -> Result<(Gpr, (Lo12, Option<ValueId>)), ParseError> {
        if Self::at_offset(p) {
            let off = Lo12::asm_parse(ssa, p)?;
            p.expect("(")?;
            let rs = asm_gpr(p)?;
            p.expect(")")?;
            Ok((rs, off))
        } else {
            Ok((asm_gpr(p)?, (Lo12::Imm(0), None)))
        }
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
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
            (Kind::CJal, "c.jal") => {
                f.target = PcRel::asm_parse(p)?;
                if let PcRel::Offset(o) = f.target
                    && !c_jal_fits(o)
                {
                    return p.err("c.jal 的位移超出 ±2KB 或不是偶数");
                }
                None
            }
            (Kind::Call, "call") | (Kind::Tail, "tail") => {
                f.target = PcRel::Symbol(Symbol::asm_parse(p)?);
                None
            }
            (Kind::Jalr, "jalr") => {
                let (first, off) = Self::asm_base(ssa, p)?;
                let (rd, base) = if matches!(off.0, Lo12::Imm(0)) && p.eat(",") { (first, Self::asm_base(ssa, p)?) } else { (Gpr::RA, (first, off)) };
                if rd == Gpr::ZERO {
                    return p.err("jalr zero 是 jr");
                }
                f.rd = rd;
                Some(base)
            }
            (Kind::Jr, "ret") => Some((Gpr::RA, (Lo12::Imm(0), None))),
            (Kind::Jr, "jr") => Some(Self::asm_base(ssa, p)?),
            (Kind::Jr, "jalr") => {
                if asm_gpr(p)? != Gpr::ZERO {
                    return p.err("不是 jalr zero");
                }
                p.expect(",")?;
                Some(Self::asm_base(ssa, p)?)
            }
            _ => return p.err(format!("不是 {}", self.op)),
        };
        p.end_line()?;
        if let Some((rs, off)) = base {
            f.rs1 = p.read_reg(ssa, rs.unit(), rs.into());
            (f.offset, f.pair) = off;
        }
        if self.links() {
            p.def_reg(f.rd.def_unit());
        } else {
            f.rd = Gpr::default();
        }
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>, pr: &AsmPrinter) -> Result<String, PrintError> {
        // rd 为 ra 时省略（偏移是 `%lo` 符号时不省，同 llvm-mc）
        let rd = if !self.links() || (f.rd == Gpr::RA && matches!(f.offset, Lo12::Imm(_))) { String::new() } else { format!("{}, ", name(f.rd, self.op)?) };
        let base = |f: &Fields| -> Result<String, PrintError> {
            let rs = name(gpr_of(ssa, f.rs1, self.op)?, self.op)?;
            Ok(match &f.offset {
                Lo12::Imm(0) => String::from(rs),
                o => format!("{}({rs})", o.asm(ssa, pr, f.pair)?),
            })
        };
        Ok(match self.kind {
            Kind::Jal => format!("jal {rd}{}", self.jal_target(f)?),
            Kind::CJal => format!("c.jal {}", self.jal_target(f)?),
            Kind::Call => format!("call {}", f.target.asm()),
            Kind::Tail => format!("tail {}", f.target.asm()),
            Kind::Jalr => format!("jalr {rd}{}", base(f)?),
            Kind::Jr if gpr_of(ssa, f.rs1, self.op)? == Gpr::RA && f.offset == Lo12::Imm(0) => String::from("ret"),
            Kind::Jr => format!("jr {}", base(f)?),
        })
    }

    fn jal_target(&self, f: &Fields) -> Result<String, PrintError> {
        if let PcRel::Offset(o) = f.target {
            if self.kind == Kind::CJal {
                if !c_jal_fits(o) {
                    return Err(PrintError::new(format!("{}: 位移 {o} 超出 ±2KB 或不是偶数", self.op)));
                }
            } else {
                check_offset(o, 21).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
            }
        }
        Ok(f.target.asm())
    }

    /// `c.jal` 的 16 位字与 fixup（目标是符号时）
    fn c_jal(&self, f: &Fields, out: &mut McOut) -> Result<(), PrintError> {
        match &f.target {
            PcRel::Offset(o) => {
                self.jal_target(f)?;
                out.u16_le(C_JAL.1 | rvc::scatter(L_J, *o));
            }
            PcRel::Symbol(s) => {
                out.u16_le(C_JAL.1);
                out.fixup(0, RVC_JUMP, Target::Symbol(s.name.clone()), s.addend);
            }
        }
        Ok(())
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let (mask, bits) = self.mask_bits();
        if self.pseudo() {
            return p.err("call / tail 读回机器码是 auipc + jalr / jr");
        }
        if self.kind == Kind::CJal {
            let w = p.peek_u64_le() as u16;
            if w & C_JAL.0 != C_JAL.1 || p.peek_bytes().len() < 2 {
                return p.err("不是 c.jal 的编码");
            }
            p.advance(2);
            p.def_reg(Gpr::RA.def_unit());
            return Ok(Fields { rd: Gpr::RA, target: PcRel::Offset(rvc::gather(L_J, w, true)), ..Fields::default() });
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
            Kind::CJal => {
                if f.rd != Gpr::RA {
                    return Err(PrintError::new(format!("{}: 链接寄存器只能是 ra", self.op)));
                }
                self.c_jal(f, out)?;
            }
            Kind::Jal => {
                let rd = phys(f.rd, self.op)?;
                if rd == 0 {
                    return Err(PrintError::new(format!("{}: rd 不能是 x0", self.op)));
                }
                // 注册了 c.jal（RV32 的 C 扩展）：链接寄存器为 ra、偏移放得进或是符号就压
                if f.rd == Gpr::RA && out.has_op(C_JAL_OP) && !matches!(f.target, PcRel::Offset(o) if !c_jal_fits(o)) {
                    return self.c_jal(f, out);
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
                if let Some(h) = rvc::choose(out, &self.cands(self.rd_num(f)?, rs1 as u8, &f.offset)) {
                    out.u16_le(h);
                    return Ok(());
                }
                let rd = if self.links() { phys(f.rd, self.op)? } else { 0 };
                if self.links() && rd == 0 {
                    return Err(PrintError::new(format!("{}: rd 不能是 x0", self.op)));
                }
                let rs = phys(gpr_of(ssa, f.rs1, self.op)?, self.op)?;
                let imm = f.offset.field(self.op)?;
                out.u32_le(bits | enc_i(imm) | rs << 15 | rd << 7);
                f.offset.fixup(ssa, out, false, f.pair)?;
            }
        }
        Ok(())
    }
}

/// 隐式写的类型：须为物理寄存器
fn phys_reg(t: &Type<'_>) -> Result<AnyReg, ()> {
    let r = AnyReg::try_from(t)?;
    let num = match r {
        AnyReg::X(g) => g.num,
        AnyReg::F(f) => f.num,
    };
    num.map(|_| r).ok_or(())
}
