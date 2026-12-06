//! 块跳转一族的共用实现：`fallthrough`（伪 op）、`j`、`bcond`（`beq` … `bgeu`），压缩的 `c_j`、`c_bcond`（`c.beqz` / `c.bnez`）。不是 op。
//!
//! ```text
//! j      imm[20|10:1|11|19:12] 00000 1101111                    （jal x0）
//! bcond  imm[12|10:5] rs2 rs1 funct3 imm[4:1|11] 1100011         funct3：000 eq，001 ne，100 lt，101 ge，110 ltu，111 geu
//! c.j    101 imm[11|4|9:8|10|6|7|3:1|5] 01                        16 位，±2KB，fixup `rvc_jump`
//! c.beqz 110 imm[8|4:3] rs1' imm[7:6|2:1|5] 01                     16 位，±256B，与 0 比较，fixup `rvc_branch`（c.bnez：111）
//! ```
//!
//! - 压缩跳转射程不同，是单独的 op（同 x86 的 rel8 / rel32，SPEC 6.9），只在方言开了 C 扩展时编得出 / 读得进；
//!   `c_bcond` 只有一个源（与 0 比较），`cond` 为 0（eq）或 1（ne）。
//!
//! - 目标块一律经 fixup（SPEC 6.9）：字段先填 0，[`RiscvFixups`](super::fixups::RiscvFixups) 在布局后回填。
//! - `bcond` 的条件是属性 `cond`（值即 funct3，同 aarch64 `b.cond`）；它有两个 successor：跳转目标、落空目标
//!   （必须是布局上的下一块）；汇编只写跳转目标。
//! - 别名（按 llvm-mc）：rs2 为 x0 时 `beqz`/`bnez`/`bltz`/`bgez rs, L`；rs1 为 x0 时 `blt` → `bgtz rs2`、`bge` → `blez rs2`。
//!   读入还接受 `bgt`/`ble`/`bgtu`/`bleu a, b`（交换两个寄存器）。
//! - successor operand：最后两个（`j` / `fallthrough` 为一个）operand 分组依次是各 successor 的块参数。
//! - IR 文字：` %rs1, %rs2 [cond = 0] ^bb1(%a), ^bb2 : !riscv.x<10>, !riscv.x<11>, !riscv.x<12> -> ()`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, Operation, OperationState, Part, ValueId};

use super::common::{asm_gpr, gpr_of, int, int_attr, name, phys, rs1_of, rs2_of};
use super::fixups::{BRANCH, JAL, RVC_BRANCH, RVC_JUMP, dec_b, dec_j};
use super::reg::Gpr;
use super::rvc::{self, L_B, L_J};
use crate::{AsmCursor, AsmPrinter, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// 一族中的成员
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Fallthrough,
    J,
    Bcond,
    CJ,
    CBcond,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) kind: Kind,
}

/// 各成员共有的字段（不用的为默认值）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rs1: ValueId,
    pub(super) rs2: ValueId,
    /// 条件（funct3）
    pub(super) cond: u8,
    pub(super) dest: BlockId,
    pub(super) dest_args: Vec<ValueId>,
    /// 落空目标（`j` / `fallthrough` 没有）
    pub(super) fall: BlockId,
    pub(super) fall_args: Vec<ValueId>,
}

/// 条件名，下标即 funct3（`None`：保留）
const CONDS: [Option<&str>; 8] = [Some("eq"), Some("ne"), None, None, Some("lt"), Some("ge"), Some("ltu"), Some("geu")];

/// `bcond` 的全部助记符（含别名）
pub(super) const BCOND_MNEMONICS: &[&str] = &[
    "beq", "bne", "blt", "bge", "bltu", "bgeu", "beqz", "bnez", "bltz", "bgez", "blez", "bgtz", "bgt", "ble", "bgtu", "bleu",
];

/// 读入时的助记符：（条件，交换两个寄存器，只写一个寄存器时省掉的是 rs1 / rs2）
fn parse_mnemonic(m: &str) -> Option<(u8, bool, Option<bool>)> {
    Some(match m {
        "beqz" => (0, false, Some(false)),
        "bnez" => (1, false, Some(false)),
        "bltz" => (4, false, Some(false)),
        "bgez" => (5, false, Some(false)),
        "bgtz" => (4, false, Some(true)),
        "blez" => (5, false, Some(true)),
        "bgt" => (4, true, None),
        "ble" => (5, true, None),
        "bgtu" => (6, true, None),
        "bleu" => (7, true, None),
        _ => {
            let c = m.strip_prefix('b')?;
            (CONDS.iter().position(|n| *n == Some(c))? as u8, false, None)
        }
    })
}

fn valid_cond(c: i64) -> Option<u8> {
    u8::try_from(c).ok().filter(|c| *c < 8 && CONDS[usize::from(*c)].is_some())
}

impl Form {
    /// （掩码，固定位）
    const fn mask_bits(&self) -> (u32, u32) {
        match self.kind {
            Kind::Fallthrough => (0, 0),
            Kind::J => (0xFFF, 0x6F),
            Kind::Bcond => (0x7F, 0x63),
            Kind::CJ => (0xE003, 0xA001),
            Kind::CBcond => (0xC003, 0xC001),
        }
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        let (m, b) = self.mask_bits();
        (m as u64, b as u64)
    }

    const fn conditional(&self) -> bool {
        matches!(self.kind, Kind::Bcond | Kind::CBcond)
    }

    /// 源寄存器个数
    const fn srcs(&self) -> usize {
        match self.kind {
            Kind::Bcond => 2,
            Kind::CBcond => 1,
            _ => 0,
        }
    }

    /// 条件是否有效
    fn cond_ok(&self, c: i64) -> Option<u8> {
        if self.kind == Kind::CBcond { u8::try_from(c).ok().filter(|c| *c < 2) } else { valid_cond(c) }
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let mut s = OperationState::default();
        if self.conditional() {
            s = OperationState { attrs: vec![int("cond", f.cond.into())], ..s }.operand(f.rs1);
        }
        if self.srcs() == 2 {
            s = s.operand(f.rs2);
        }
        s = s.operands(f.dest_args.iter().copied()).successor(f.dest);
        if self.conditional() {
            s = s.operands(f.fall_args.iter().copied()).successor(f.fall);
        }
        s
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op || !op.results().is_empty() {
            return Err(());
        }
        let n = if self.conditional() { 2 } else { 1 };
        let src = self.srcs();
        if op.group_sizes(Part::Operands).len() != src + n || op.successors().len() != n {
            return Err(());
        }
        let mut f = Fields::default();
        if self.conditional() {
            let &[rs1] = op.operand_group(0) else { return Err(()) };
            f.rs1 = rs1;
            if src == 2 {
                let &[rs2] = op.operand_group(1) else { return Err(()) };
                f.rs2 = rs2;
            }
            f.cond = self.cond_ok(int_attr(op, "cond")?).ok_or(())?;
        }
        f.dest = op.successors()[0];
        f.dest_args = op.operand_group(src).to_vec();
        if self.conditional() {
            f.fall = op.successors()[1];
            f.fall_args = op.operand_group(src + 1).to_vec();
        }
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let mut f = Fields::default();
        let mut values = Vec::new();
        if self.conditional() {
            f.rs1 = p.value(ssa)?;
            values.push(f.rs1);
            if self.srcs() == 2 {
                p.expect(",")?;
                f.rs2 = p.value(ssa)?;
                values.push(f.rs2);
            }
            p.expect("[")?;
            if !p.eat_kw("cond") {
                return p.err("应为属性 `cond`");
            }
            p.expect("=")?;
            let c = p.number::<i64>()?;
            let Some(c) = self.cond_ok(c) else { return p.err("条件无效") };
            f.cond = c;
            p.expect("]")?;
        }
        let n = if self.conditional() { 2 } else { 1 };
        for i in 0..n {
            if i > 0 {
                p.expect(",")?;
            }
            let b = p.successor(ssa)?;
            let mut args = Vec::new();
            if p.eat("(") && !p.eat(")") {
                loop {
                    args.push(p.value(ssa)?);
                    if p.eat(")") {
                        break;
                    }
                    p.expect(",")?;
                }
            }
            values.extend_from_slice(&args);
            if i == 0 {
                (f.dest, f.dest_args) = (b, args);
            } else {
                (f.fall, f.fall_args) = (b, args);
            }
        }
        p.expect(":")?;
        for (i, &v) in values.iter().enumerate() {
            if i > 0 {
                p.expect(",")?;
            }
            let t = p.ty()?;
            p.typed(ssa, v, t);
        }
        p.expect("->")?;
        p.expect("(")?;
        p.expect(")")?;
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = String::new();
        let mut values = Vec::new();
        if self.srcs() == 2 {
            out.push_str(&format!(" {}, {} [cond = {}]", p.value(f.rs1), p.value(f.rs2), f.cond));
            values.extend([f.rs1, f.rs2]);
        } else if self.conditional() {
            out.push_str(&format!(" {} [cond = {}]", p.value(f.rs1), f.cond));
            values.push(f.rs1);
        }
        let mut succ = vec![(f.dest, &f.dest_args)];
        if self.conditional() {
            succ.push((f.fall, &f.fall_args));
        }
        for (i, (b, args)) in succ.into_iter().enumerate() {
            out.push_str(if i == 0 { " " } else { ", " });
            out.push_str(&p.label(b));
            if !args.is_empty() {
                out.push_str(&format!("({})", p.values(args)));
            }
            values.extend_from_slice(args);
        }
        out.push_str(" :");
        for (i, v) in values.iter().enumerate() {
            out.push_str(if i == 0 { " " } else { ", " });
            out.push_str(&format!("{}", ssa.value_type(*v)));
        }
        out.push_str(" -> ()");
        out
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let mut f = Fields::default();
        match self.kind {
            Kind::Fallthrough => return p.err("fallthrough 不出现在汇编里"),
            Kind::J if m == "j" => {}
            Kind::CJ if m == "c.j" => {}
            Kind::CBcond if m == "c.beqz" || m == "c.bnez" => {
                let a = asm_gpr(p)?;
                p.expect(",")?;
                f.cond = u8::from(m == "c.bnez");
                f.rs1 = p.read_reg(ssa, a.unit(), a.into());
            }
            Kind::Bcond => {
                let Some((cond, swap, single)) = parse_mnemonic(m) else { return p.err(format!("不是 {}", self.op)) };
                let a = asm_gpr(p)?;
                p.expect(",")?;
                let (rs1, rs2) = match single {
                    Some(true) => (Gpr::ZERO, a),
                    Some(false) => (a, Gpr::ZERO),
                    None => {
                        let b = asm_gpr(p)?;
                        p.expect(",")?;
                        if swap { (b, a) } else { (a, b) }
                    }
                };
                f.cond = cond;
                f.rs1 = p.read_reg(ssa, rs1.unit(), rs1.into());
                f.rs2 = p.read_reg(ssa, rs2.unit(), rs2.into());
            }
            _ => return p.err(format!("不是 {}", self.op)),
        }
        f.dest = p.label(ssa)?;
        if self.conditional() {
            f.fall = p.next_block(ssa);
        }
        p.end_line()?;
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>, pr: &AsmPrinter) -> Result<String, PrintError> {
        Ok(match self.kind {
            Kind::Fallthrough => String::new(),
            Kind::J => format!("j {}", pr.label(f.dest)?),
            Kind::CJ => format!("c.j {}", pr.label(f.dest)?),
            Kind::CBcond => {
                let m = if f.cond == 0 { "c.beqz" } else { "c.bnez" };
                format!("{m} {}, {}", name(gpr_of(ssa, f.rs1, self.op)?, self.op)?, pr.label(f.dest)?)
            }
            Kind::Bcond => {
                let (rs1, rs2) = (gpr_of(ssa, f.rs1, self.op)?, gpr_of(ssa, f.rs2, self.op)?);
                let c = CONDS[usize::from(f.cond & 7)].ok_or_else(|| PrintError::new(format!("{}: 条件无效", self.op)))?;
                let to = pr.label(f.dest)?;
                match (f.cond, rs1 == Gpr::ZERO, rs2 == Gpr::ZERO) {
                    (0 | 1 | 4 | 5, _, true) => format!("b{c}z {}, {to}", name(rs1, self.op)?),
                    (4, true, false) => format!("bgtz {}, {to}", name(rs2, self.op)?),
                    (5, true, false) => format!("blez {}, {to}", name(rs2, self.op)?),
                    _ => format!("b{c} {}, {}, {to}", name(rs1, self.op)?, name(rs2, self.op)?),
                }
            }
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let (mask, bits) = self.mask_bits();
        if self.kind == Kind::Fallthrough {
            return p.err("fallthrough 没有编码");
        }
        if matches!(self.kind, Kind::CJ | Kind::CBcond) {
            let w = p.peek_u64_le() as u16;
            if u32::from(w) & mask != bits || p.peek_bytes().len() < 2 {
                return p.err(format!("不是 {} 的编码", self.op));
            }
            if !rvc::has_c(p.features()) {
                return p.err("压缩指令：方言没开 C 扩展");
            }
            p.advance(2);
            let mut f = Fields::default();
            let off = if self.kind == Kind::CJ {
                rvc::gather(L_J, w, true)
            } else {
                f.cond = ((w >> 13) & 1) as u8;
                let rs1 = Gpr::x(((w >> 7) & 7) as u8 + 8);
                f.rs1 = p.read_reg(ssa, rs1.unit(), rs1.into());
                rvc::gather(L_B, w, true)
            };
            f.dest = p.target(ssa, off)?;
            if self.conditional() {
                f.fall = p.target(ssa, 2)?;
            }
            return Ok(f);
        }
        let Some(w) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if w & mask != bits {
            return p.err(format!("不是 {} 的编码", self.op));
        }
        let mut f = Fields::default();
        let off = if self.kind == Kind::J {
            dec_j(w)
        } else {
            let Some(c) = valid_cond(i64::from((w >> 12) & 7)) else { return p.err("条件跳转的 funct3 保留") };
            f.cond = c;
            dec_b(w)
        };
        p.advance(4);
        if self.conditional() {
            let (rs1, rs2) = (rs1_of(w), rs2_of(w));
            f.rs1 = p.read_reg(ssa, rs1.unit(), rs1.into());
            f.rs2 = p.read_reg(ssa, rs2.unit(), rs2.into());
        }
        f.dest = p.target(ssa, off)?;
        if self.conditional() {
            f.fall = p.target(ssa, 4)?;
        }
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let (_, bits) = self.mask_bits();
        let (word, kind) = match self.kind {
            Kind::Fallthrough => {
                out.falls_to(f.dest);
                return Ok(());
            }
            Kind::CJ | Kind::CBcond => {
                if !rvc::has_c(out.features()) {
                    return Err(PrintError::new(format!("{}: 方言没开 C 扩展", self.op)));
                }
                let mut h = bits as u16;
                if self.kind == Kind::CBcond {
                    if f.cond > 1 {
                        return Err(PrintError::new(format!("{}: 条件只能是 eq / ne", self.op)));
                    }
                    let rs1 = phys(gpr_of(ssa, f.rs1, self.op)?, self.op)?;
                    if !(8..16).contains(&rs1) {
                        return Err(PrintError::new(format!("{}: 寄存器须为 x8..x15", self.op)));
                    }
                    h |= u16::from(f.cond) << 13 | ((rs1 - 8) as u16) << 7;
                }
                out.u16_le(h);
                out.fixup(0, if self.kind == Kind::CJ { RVC_JUMP } else { RVC_BRANCH }, Target::Block(f.dest), 0);
                if self.conditional() {
                    out.falls_to(f.fall);
                }
                return Ok(());
            }
            Kind::J => (bits, JAL),
            Kind::Bcond => {
                if valid_cond(f.cond.into()).is_none() {
                    return Err(PrintError::new(format!("{}: 条件无效", self.op)));
                }
                let (rs1, rs2) = (gpr_of(ssa, f.rs1, self.op)?, gpr_of(ssa, f.rs2, self.op)?);
                (bits | phys(rs2, self.op)? << 20 | phys(rs1, self.op)? << 15 | u32::from(f.cond) << 12, BRANCH)
            }
        };
        out.u32_le(word);
        out.fixup(0, kind, Target::Block(f.dest), 0);
        if self.conditional() {
            out.falls_to(f.fall);
        }
        Ok(())
    }
}
