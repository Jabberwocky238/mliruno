//! 立即数跳转一族的共用实现：`fallthrough`（伪 op）、`b`、`b.cond`、`cbz` / `cbnz`、`tbz` / `tbnz`。不是 op。
//!
//! ```text
//! b       000101 imm26
//! b.cond  01010100 imm19 0 cond
//! cbz     sf 011010 op imm19 Rt
//! tbz     b5 011011 op b40 imm14 Rt
//! ```
//!
//! - 目标块一律经 fixup（SPEC 6.9）：字段先填 0，[`Aarch64Fixups`] 在布局后回填 `(目标 - 本指令) >> 2`。
//! - 条件跳转有两个 successor：跳转目标、落空目标（必须是布局上的下一块，经 `McOut::falls_to` 检查）；汇编只写跳转目标。
//! - `fallthrough`：块尾没有跳转时落到下一块，0 字节、汇编里不出现，只承载边与块参数。
//! - successor operand：最后两个（`b` / `fallthrough` 为一个）operand 分组依次是各 successor 的块参数。
//! - IR 文字：` %rt [bit = 3] ^bb1(%a), ^bb2 : !aarch64.x<0>, !aarch64.x<1> -> ()`（类型依次对应全部 operand）

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AttrData, BlockId, Interners, Operation, Part, StaticSingleAssignment, ValueId};

use super::common::{asm_cond, asm_gpr, cond_name, gpr_read, name, phys, read_nzcv};
use super::reg::{Gpr, Nzcv, R31};
use crate::{AsmCursor, AsmPrinter, Cursor, Fixup, FixupKind, Fixups, McCursor, McOut, ParseError, Printer, PrintError, Reg, Target};

/// `b` / `bl`：imm26，位 0
pub(super) const BRANCH26: FixupKind = FixupKind(1);
/// `bl`：同 [`BRANCH26`] 回填，但是调用（ELF 用 `R_AARCH64_CALL26`，`b` 用 `R_AARCH64_JUMP26`）
pub(super) const CALL26: FixupKind = FixupKind(13);
/// `b.cond` / `cbz` / `cbnz`：imm19，位 5
pub(super) const COND_BR19: FixupKind = FixupKind(2);
/// `tbz` / `tbnz`：imm14，位 5
pub(super) const TEST_BR14: FixupKind = FixupKind(3);

/// `adr`：imm21（immlo 位 29，immhi 位 5），字节偏移
pub(super) const ADR_LO21: FixupKind = FixupKind(4);
/// `adrp`：imm21，按 4KB 页
pub(super) const ADRP_PAGE21: FixupKind = FixupKind(5);
/// `add` 的 `:lo12:`：imm12，位 10，不缩放
pub(super) const ADD_LO12: FixupKind = FixupKind(6);
/// 访存的 `:lo12:`：imm12，位 10，按访问字节数 `1 << scale` 缩放；`scale` 为 0..=4（4 为 `q`）
pub(super) const fn ldst_lo12(scale: u32) -> FixupKind {
    match scale {
        0..=3 => FixupKind(7 + scale as u16),
        _ => LDST128_LO12,
    }
}

/// `q` 寄存器访存的 `:lo12:`：imm12 按 16 字节缩放
pub(super) const LDST128_LO12: FixupKind = FixupKind(12);

/// 字面量取数（`ldr x0, foo`）：imm19，位 5，字节偏移右移 2
pub(super) const LD_LO19: FixupKind = FixupKind(11);
/// TLS Local Exec：`add` 的 `:tprel_hi12:`（imm12，位 10，配 `lsl #12`）
pub(super) const TPREL_HI12: FixupKind = FixupKind(14);
/// TLS Local Exec：`add` 的 `:tprel_lo12_nc:`
pub(super) const TPREL_LO12_NC: FixupKind = FixupKind(15);

/// 跳转表的一项（[`BrTable`](super::BrTable)）：有符号半字，（目标 − 表头）/ 4；表头 = op 开头 + 16
pub(super) const JT_ENTRY16: FixupKind = FixupKind(16);
/// 跳转表的一项（32 位表项，大函数用）：有符号字，目标 − 表头（字节）；表头 = op 开头 + 16
pub(super) const JT_ENTRY32: FixupKind = FixupKind(17);

/// aarch64 的 fixup 回填：PC 为本指令开头，位移以 4 字节为单位。
#[derive(Debug, Default)]
pub struct Aarch64Fixups;

/// 各 fixup 种类（mlirtarget 据此映射成目标文件的重定位类型）
impl Aarch64Fixups {
    pub const BRANCH26: FixupKind = BRANCH26;
    pub const CALL26: FixupKind = CALL26;
    pub const COND_BR19: FixupKind = COND_BR19;
    pub const TEST_BR14: FixupKind = TEST_BR14;
    pub const ADR_LO21: FixupKind = ADR_LO21;
    pub const ADRP_PAGE21: FixupKind = ADRP_PAGE21;
    pub const ADD_LO12: FixupKind = ADD_LO12;
    pub const LDST8_LO12: FixupKind = ldst_lo12(0);
    pub const LDST16_LO12: FixupKind = ldst_lo12(1);
    pub const LDST32_LO12: FixupKind = ldst_lo12(2);
    pub const LDST64_LO12: FixupKind = ldst_lo12(3);
    pub const LDST128_LO12: FixupKind = LDST128_LO12;
    pub const LD_LO19: FixupKind = LD_LO19;
    pub const TPREL_HI12: FixupKind = TPREL_HI12;
    pub const TPREL_LO12_NC: FixupKind = TPREL_LO12_NC;
    pub const JT_ENTRY16: FixupKind = JT_ENTRY16;
    pub const JT_ENTRY32: FixupKind = JT_ENTRY32;
}

/// `kind` 的（字段位数，字段最低位）
fn field_of(kind: FixupKind) -> Option<(u32, u32)> {
    match kind {
        BRANCH26 | CALL26 => Some((26, 0)),
        COND_BR19 | LD_LO19 => Some((19, 5)),
        TEST_BR14 => Some((14, 5)),
        _ => None,
    }
}

/// 字节位移 `off` 编成 `bits` 位的字（右移 2）；不对齐或越界报错
pub(super) fn encode_offset(off: i64, bits: u32) -> Result<u32, String> {
    if off & 3 != 0 {
        return Err(format!("跳转位移 {off} 不是 4 的倍数"));
    }
    let v = off >> 2;
    let half = 1i64 << (bits - 1);
    if v < -half || v >= half {
        return Err(format!("跳转位移 {off} 超出 ±{} 字节", half << 2));
    }
    Ok((v as u32) & ((1u32 << bits) - 1))
}

/// `bits` 位字段（单位 4 字节）还原成字节位移
pub(super) fn decode_offset(field: u32, bits: u32) -> i64 {
    let shift = 32 - bits;
    i64::from(((field << shift) as i32) >> shift) << 2
}

impl Fixups for Aarch64Fixups {
    fn apply(&self, f: &Fixup, target: i64, insn: &mut [u8]) -> Result<(), PrintError> {
        if f.kind == JT_ENTRY16 {
            let off = target - (f.insn + super::br_table::TABLE) as i64;
            if off & 3 != 0 || !(-(1i64 << 17)..1i64 << 17).contains(&off) {
                return Err(PrintError::new(format!("跳转表项 {off} 不是 4 的倍数或超出 ±128 KiB")));
            }
            let h = ((off >> 2) as i16).to_le_bytes();
            let at = insn.get_mut(f.at..f.at + 2).ok_or_else(|| PrintError::new("跳转表项越界"))?;
            at.copy_from_slice(&h);
            return Ok(());
        }
        if f.kind == JT_ENTRY32 {
            let off = target - (f.insn + super::br_table::TABLE) as i64;
            let w = i32::try_from(off).map_err(|_| PrintError::new(format!("跳转表项 {off} 超出 32 位")))?;
            let at = insn.get_mut(f.at..f.at + 4).ok_or_else(|| PrintError::new("跳转表项越界"))?;
            at.copy_from_slice(&w.to_le_bytes());
            return Ok(());
        }
        let (bits, lsb) = field_of(f.kind).ok_or_else(|| PrintError::new(format!("未知的 fixup 种类 {}", f.kind.0)))?;
        let field = encode_offset(target - f.insn as i64, bits).map_err(PrintError::new)?;
        let b: &mut [u8; 4] = insn.try_into().map_err(|_| PrintError::new("aarch64 指令应为 4 字节"))?;
        let word = u32::from_le_bytes(*b) | field << lsb;
        *b = word.to_le_bytes();
        Ok(())
    }
}

/// 一族中的成员
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Fallthrough,
    BCond,
    /// `tbnz` 为 `true`
    Tbz(bool),
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) kind: Kind,
}

/// 各成员共有的字段（不用的为默认值）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// `cbz` / `tbz` 测试的寄存器
    pub(super) rt: ValueId,
    /// `b.cond` 读的条件标志
    pub(super) flags: ValueId,
    /// `cbz` 的位宽
    pub(super) wide: bool,
    pub(super) cond: u8,
    /// `tbz` 测试的位（0..64）
    pub(super) bit: u8,
    pub(super) dest: BlockId,
    pub(super) dest_args: Vec<ValueId>,
    /// 落空目标（`b` / `fallthrough` 没有）
    pub(super) fall: BlockId,
    pub(super) fall_args: Vec<ValueId>,
}

/// `b.cond` 的助记符（含 `b.cs` / `b.cc` 别名）
pub(super) const B_COND_MNEMONICS: &[&str] = &[
    "b.eq", "b.ne", "b.hs", "b.cs", "b.lo", "b.cc", "b.mi", "b.pl", "b.vs", "b.vc", "b.hi", "b.ls", "b.ge", "b.lt", "b.gt", "b.le", "b.al", "b.nv",
];

impl Form {
    /// （掩码，固定位）
    const fn mask_bits(&self) -> (u32, u32) {
        match self.kind {
            Kind::Fallthrough => (0, 0),
            Kind::BCond => (0xFF00_0010, 0x5400_0000),
            Kind::Tbz(nz) => (0x7F00_0000, 0x3600_0000 | (nz as u32) << 24),
        }
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        let (m, b) = self.mask_bits();
        (m as u64, b as u64)
    }

    /// 有落空目标
    const fn conditional(&self) -> bool {
        matches!(self.kind, Kind::BCond | Kind::Tbz(_))
    }

    /// 跳转之外的 operand（`rt` 或 `flags`）
    const fn has_source(&self) -> bool {
        self.conditional()
    }

    fn attr(&self, f: &Fields) -> Option<(&'static str, i128)> {
        match self.kind {
            Kind::BCond => Some(("cond", f.cond.into())),
            Kind::Tbz(_) => Some(("bit", f.bit.into())),
            _ => None,
        }
    }

    fn set_attr(&self, f: &mut Fields, v: i128) -> Result<(), &'static str> {
        match self.kind {
            Kind::BCond => f.cond = u8::try_from(v).ok().filter(|c| *c < 16).ok_or("条件无效")?,
            Kind::Tbz(_) => f.bit = u8::try_from(v).ok().filter(|b| *b < 64).ok_or("测试位应在 0..64")?,
            _ => {}
        }
        Ok(())
    }

    fn source(&self, f: &Fields) -> ValueId {
        if self.kind == Kind::BCond { f.flags } else { f.rt }
    }

    fn set_source(&self, f: &mut Fields, v: ValueId) {
        if self.kind == Kind::BCond {
            f.flags = v;
        } else {
            f.rt = v;
        }
    }

    pub(super) fn state(&self, f: &Fields, itn: &Interners) -> Operation {
        let mut s = Operation::new(itn.sym(self.op));
        if let Some((k, v)) = self.attr(f) {
            s.push_attr(itn.sym(k), itn.attr(AttrData::int(v, None)));
        }
        if self.has_source() {
            s = s.with_operand(self.source(f));
        }
        s = s.with_operands(f.dest_args.iter().copied()).with_successor(f.dest);
        if self.conditional() {
            s = s.with_operands(f.fall_args.iter().copied()).with_successor(f.fall);
        }
        s
    }

    pub(super) fn from_op(&self, op: &Operation, itn: &Interners) -> Option<Fields> {
        if itn.sym_str(op.name()) != self.op || !op.result_types().is_empty() {
            return None;
        }
        let n = if self.conditional() { 2 } else { 1 };
        let src = usize::from(self.has_source());
        if op.group_sizes(Part::Operands).len() != src + n || op.successors().len() != n {
            return None;
        }
        let mut f = Fields::default();
        if self.has_source() {
            let &[v] = op.operand_group(0) else { return None };
            self.set_source(&mut f, v);
        }
        f.dest = op.successors()[0];
        f.dest_args = op.operand_group(src).to_vec();
        if self.conditional() {
            f.fall = op.successors()[1];
            f.fall_args = op.operand_group(src + 1).to_vec();
        }
        if let Some((k, _)) = self.attr(&f) {
            self.set_attr(&mut f, op.int_attr(itn, k)?.into()).ok()?;
        }
        Some(f)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let mut f = Fields::default();
        let mut values = Vec::new();
        if self.has_source() {
            let v = p.value(ssa)?;
            self.set_source(&mut f, v);
            values.push(v);
        }
        if let Some((k, _)) = self.attr(&f) {
            p.expect("[")?;
            if !p.eat_kw(k) {
                return p.err(format!("应为属性 `{k}`"));
            }
            p.expect("=")?;
            let v = p.number::<i128>()?;
            if let Err(e) = self.set_attr(&mut f, v) {
                return p.err(e);
            }
            p.expect("]")?;
        }
        let n = if self.conditional() { 2 } else { 1 };
        for i in 0..n {
            if i > 0 {
                p.expect(",")?;
            }
            let (b, args) = p.successor_args(ssa)?;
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

    pub(super) fn ir_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let mut out = String::new();
        let mut values = Vec::new();
        if self.has_source() {
            let v = self.source(f);
            out.push_str(&format!(" {}", p.value(v)));
            values.push(v);
        }
        if let Some((k, v)) = self.attr(f) {
            out.push_str(&format!(" [{k} = {v}]"));
        }
        let mut succ = vec![(f.dest, &f.dest_args)];
        if self.conditional() {
            succ.push((f.fall, &f.fall_args));
        }
        for (i, (b, args)) in succ.into_iter().enumerate() {
            out.push_str(if i == 0 { " " } else { ", " });
            out.push_str(&p.successor_args(b, args));
            values.extend_from_slice(args);
        }
        out.push_str(" :");
        for (i, v) in values.iter().enumerate() {
            out.push_str(if i == 0 { " " } else { ", " });
            out.push_str(&Printer::type_text(ssa.cfg().interners(), ssa.value(*v).ty()));
        }
        out.push_str(" -> ()");
        out
    }

    /// 测试的寄存器（`cbz` 按 `sf`，`tbz` 按测试位定位宽）
    fn tested(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<Gpr, PrintError> {
        let wide = match self.kind {
            Kind::Tbz(_) => f.bit >= 32,
            _ => f.wide,
        };
        gpr_read(ssa, f.rt, wide, self.op)
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let mut f = Fields::default();
        match self.kind {
            Kind::Fallthrough => return p.err("fallthrough 不出现在汇编里"),
            Kind::BCond => {
                let Some(c) = m.strip_prefix("b.") else { return p.err("不是 b.cond") };
                let mut sub = AsmCursor::new(c, f.dest);
                f.cond = asm_cond(&mut sub).or_else(|_| p.err(format!("条件 `{c}` 无效")))?;
                f.flags = read_nzcv(ssa, &mut |ssa, u, t| p.read_reg(ssa, u, t));
            }
            Kind::Tbz(nz) if m == if nz { "tbnz" } else { "tbz" } => {
                let rt = asm_gpr(p, R31::Zr)?;
                p.expect(",")?;
                let bit = p.imm()?;
                p.expect(",")?;
                if !(0..64).contains(&bit) || (!rt.wide && bit >= 32) {
                    return p.err("测试位超出寄存器宽度");
                }
                f.bit = bit as u8;
                let ty = rt.ty(ssa.cfg().interners());
                f.rt = p.read_reg(ssa, rt.unit(R31::Zr), ty);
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

    pub(super) fn asm_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>, pr: &AsmPrinter) -> Result<String, PrintError> {
        let to = || pr.label(f.dest);
        Ok(match self.kind {
            Kind::Fallthrough => String::new(),
            Kind::BCond => {
                Nzcv::from_type(ssa.cfg().interners(), ssa.value(f.flags).ty()).map_err(|()| PrintError::new(format!("{}: 操作数不是 !aarch64.nzcv", self.op)))?;
                format!("b.{} {}", cond_name(f.cond), to()?)
            }
            Kind::Tbz(nz) => format!("{} {}, #{}, {}", if nz { "tbnz" } else { "tbz" }, name(self.tested(f, ssa)?, R31::Zr, self.op)?, f.bit, to()?),
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let (mask, bits) = self.mask_bits();
        if self.kind == Kind::Fallthrough {
            return p.err("fallthrough 没有编码");
        }
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & mask != bits {
            return p.err(format!("不是 {} 的编码", self.op));
        }
        p.advance(4);
        let mut f = Fields::default();
        let off = match self.kind {
            Kind::BCond => {
                f.cond = (word & 15) as u8;
                f.flags = read_nzcv(ssa, &mut |ssa, u, t| p.read_reg(ssa, u, t));
                decode_offset(word >> 5 & 0x7_FFFF, 19)
            }
            Kind::Tbz(_) => {
                f.bit = ((word >> 31) << 5 | (word >> 19 & 31)) as u8;
                let rt = Gpr { wide: f.bit >= 32, num: Some((word & 31) as u8) };
                let ty = rt.ty(ssa.cfg().interners());
                f.rt = p.read_reg(ssa, rt.unit(R31::Zr), ty);
                decode_offset(word >> 5 & 0x3FFF, 14)
            }
            Kind::Fallthrough => unreachable!(),
        };
        f.dest = p.target(ssa, off)?;
        if self.conditional() {
            f.fall = p.target(ssa, 4)?;
        }
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let (_, bits) = self.mask_bits();
        let (word, kind) = match self.kind {
            Kind::Fallthrough => {
                out.falls_to(f.dest);
                return Ok(());
            }
            Kind::BCond => {
                Nzcv::from_type(ssa.cfg().interners(), ssa.value(f.flags).ty()).map_err(|()| PrintError::new(format!("{}: 操作数不是 !aarch64.nzcv", self.op)))?;
                (bits | u32::from(f.cond), COND_BR19)
            }
            Kind::Tbz(_) => {
                let b = u32::from(f.bit);
                (bits | (b >> 5) << 31 | (b & 31) << 19 | phys(self.tested(f, ssa)?, self.op)?, TEST_BR14)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offsets() {
        assert_eq!(encode_offset(8, 26), Ok(2));
        assert_eq!(decode_offset(encode_offset(-4, 19).unwrap(), 19), -4);
        assert_eq!(decode_offset(encode_offset(-(1 << 15), 14).unwrap(), 14), -(1 << 15));
        assert!(encode_offset(1 << 15, 14).is_err());
        assert!(encode_offset(6, 26).is_err());
    }
}
