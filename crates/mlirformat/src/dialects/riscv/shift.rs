//! 立即数移位一族的共用实现：`slli`、`srli`、`srai`（移位量 6 位），`slliw`、`srliw`、`sraiw`（5 位）。不是 op。
//!
//! ```text
//! 31    26 25  20 19 15 14  12 11  7 6      0
//!   funct6  shamt   rs1  funct3   rd   0010011      funct6：000000 逻辑，010000 算术
//!  funct7   shamt   rs1  funct3   rd   0011011      `*w`：shamt 5 位
//! ```
//!
//! - IR 文字：` %rs1 [shamt = 3] : !riscv.x<11> -> !riscv.x<10>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Operation, OperationState, Type, ValueId};

use super::common::{IrParts, asm_gpr, asm_int, gpr_of, gpr_result, int, int_attr, ir_parse, ir_print, name, phys, rd_of, rs1_of};
use super::reg::Gpr;
use super::rvc::{self, Ops, Rvc};
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    pub(super) funct3: u32,
    /// 算术右移
    pub(super) arith: bool,
    /// `*w`：移位量 5 位、opcode 0011011
    pub(super) word: bool,
    /// 压缩形式（`slli` → `c.slli`，`srli` / `srai` → `c.srli` / `c.srai`；移位量不为 0）
    pub(super) rvc: &'static [Rvc],
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rs1: ValueId,
    pub(super) rd: Gpr,
    pub(super) shamt: u8,
    /// 压缩编码：`None` 随方言，`Some(false)` 不压，`Some(true)` 必须压
    pub(super) c: Option<bool>,
}

impl Form {
    const fn bits(&self) -> u32 {
        (self.arith as u32) << 30 | self.funct3 << 12 | if self.word { 0x1B } else { 0x13 }
    }

    const fn mask(&self) -> u32 {
        if self.word { 0xFE00_707F } else { 0xFC00_707F }
    }

    /// 移位量的上界（不含）
    const fn limit(&self) -> u8 {
        if self.word { 32 } else { 64 }
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (self.mask() as u64, self.bits() as u64)
    }

    fn cands(&self, rd: u8, rs1: u8, shamt: u8) -> Vec<(Rvc, Ops)> {
        self.rvc.iter().map(|&r| (r, Ops { rd, rs1, rs2: 0, imm: i64::from(shamt) })).collect()
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let s = OperationState::default().operand(f.rs1).result(f.rd.into());
        let mut attrs = alloc::vec![int("shamt", f.shamt.into())];
        attrs.extend(rvc::c_attr(f.c));
        OperationState { attrs, ..s }
    }

    pub(super) fn try_from(&self, op: &Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let &[rs1] = op.operands() else { return Err(()) };
        let shamt = u8::try_from(int_attr(op, "shamt")?).ok().filter(|s| *s < self.limit()).ok_or(())?;
        Ok(Fields { rs1, rd: gpr_result(op.result_types())?, shamt, c: rvc::c_from_attrs(op)? })
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, attrs, results, .. } = ir_parse(ssa, p, 1, &["shamt", "c"])?;
        let Ok(rd) = gpr_result(&results) else {
            return p.err("结果必须是 !riscv.x");
        };
        let Some(shamt) = attrs[0].and_then(|s| u8::try_from(s).ok()).filter(|s| *s < self.limit()) else {
            return p.err("应为移位量 `shamt`（小于位宽）");
        };
        let c = rvc::c_from_ir(attrs[1]).or_else(|e| p.err(e))?;
        Ok(Fields { rs1: operands[0], rd, shamt, c })
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let attrs: Vec<(&str, i64)> = core::iter::once(("shamt", f.shamt.into())).chain(rvc::c_ir(f.c)).collect();
        ir_print(ssa, p, &[f.rs1], None, &attrs, &[Type::from(f.rd)])
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        if let Some(r) = rvc::by_mnemonic(self.rvc, m) {
            let o = r.asm_parse(p)?;
            let (rd, rs1) = (Gpr::x(o.rd), Gpr::x(o.rs1));
            let v = p.read_reg(ssa, rs1.unit(), rs1.into());
            p.def_reg(rd.def_unit());
            return Ok(Fields { rs1: v, rd, shamt: o.imm as u8, c: Some(true) });
        }
        if m != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rd = asm_gpr(p)?;
        p.expect(",")?;
        let rs1 = asm_gpr(p)?;
        p.expect(",")?;
        let n = asm_int(p)?;
        let Some(shamt) = u8::try_from(n).ok().filter(|s| *s < self.limit()) else {
            return p.err("移位量超出位宽");
        };
        p.end_line()?;
        let v = p.read_reg(ssa, rs1.unit(), rs1.into());
        p.def_reg(rd.def_unit());
        Ok(Fields { rs1: v, rd, shamt, c: None })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let rs1 = gpr_of(ssa, f.rs1, self.op)?;
        if f.c == Some(true) {
            return rvc::asm_text(self.op, &self.cands(phys(f.rd, self.op)? as u8, phys(rs1, self.op)? as u8, f.shamt));
        }
        Ok(format!("{} {}, {}, {}", self.mnemonic, name(f.rd, self.op)?, name(rs1, self.op)?, f.shamt))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let word = p.peek_u64_le();
        let (rd, rs1, shamt, got) = if rvc::is_compressed(word) {
            if !rvc::has_c(p.features()) {
                return p.err("压缩指令：方言没开 C 扩展");
            }
            let w = word as u16;
            let Some((_, o)) = rvc::decode_any(self.rvc, w) else { return p.err(format!("不是 {} 的压缩编码", self.mnemonic)) };
            p.advance(2);
            (Gpr::x(o.rd), Gpr::x(o.rs1), o.imm as u8, Some(w))
        } else {
            let Some(w) = p.peek_u32_le() else { return p.err("不足 4 字节") };
            if w & self.mask() != self.bits() {
                return p.err(format!("不是 {} 的编码", self.mnemonic));
            }
            p.advance(4);
            (rd_of(w), rs1_of(w), ((w >> 20) & u32::from(self.limit() - 1)) as u8, None)
        };
        let n = |g: Gpr| g.num.unwrap_or(0);
        let auto = if rvc::has_c(p.features()) { self.cands(n(rd), n(rs1), shamt).iter().find_map(|(r, o)| r.encode(o)) } else { None };
        let v = p.read_reg(ssa, rs1.unit(), rs1.into());
        p.def_reg(rd.def_unit());
        Ok(Fields { rs1: v, rd, shamt, c: rvc::c_of(auto, got) })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        if f.shamt >= self.limit() {
            return Err(PrintError::new(format!("{}: 移位量 {} 超出位宽", self.op, f.shamt)));
        }
        let (rd, rs1) = (phys(f.rd, self.op)?, phys(gpr_of(ssa, f.rs1, self.op)?, self.op)?);
        match rvc::choose(f.c, out.features(), self.op, &self.cands(rd as u8, rs1 as u8, f.shamt))? {
            Some(h) => out.u16_le(h),
            None => out.u32_le(self.bits() | u32::from(f.shamt) << 20 | rs1 << 15 | rd << 7),
        }
        Ok(())
    }
}
