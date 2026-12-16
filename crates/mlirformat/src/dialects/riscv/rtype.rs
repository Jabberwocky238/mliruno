//! R 型寄存器运算一族的共用实现：RV64I 的 `add` … `and`、`addw` … `sraw`，M 扩展的 `mul` … `remuw`。不是 op。
//!
//! ```text
//! 31     25 24 20 19 15 14  12 11  7 6      0
//!   funct7    rs2   rs1  funct3   rd   opcode      opcode：0110011（XLEN 位）/ 0111011（`*w`，低 32 位再符号扩展）
//! ```
//!
//! - 别名（打印与读入都按 llvm-mc）：`sub rd, zero, rs` → `neg rd, rs`，`subw` → `negw`，
//!   `sltu rd, zero, rs` → `snez rd, rs`，`slt rd, rs, zero` → `sltz rd, rs`，`slt rd, zero, rs` → `sgtz rd, rs`。
//! - 压缩编码（C 扩展，见 `rvc.rs`；对应的压缩 op 注册了才压）：`add` → `c.add` / `c.mv`，`sub` … `and`、`addw`、`subw` → `c.sub` …；
//!   可交换的（`add`、`xor`、`or`、`and`、`addw`）源对调也能压（同 llvm-mc）。选项 `c` 见 [`Fields::c`]。
//! - IR 文字：` %rs1, %rs2 [c = 1] : !riscv.x<11>, !riscv.x<12> -> !riscv.x<10>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, Operation, OperationState, Type, ValueId};

use super::common::{IrParts, asm_gpr, gpr_of, gpr_result, ir_parse, ir_print, name, phys, rd_of, rs1_of, rs2_of};
use super::reg::Gpr;
use super::rvc::{self, Ops, Rvc};
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// 别名：某个源寄存器是 x0 时省掉它
#[derive(Debug, Clone, Copy)]
pub(super) struct Alias {
    /// 省掉的是 rs1（`false`：rs2）
    pub(super) rs1: bool,
    pub(super) mnemonic: &'static str,
}

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    pub(super) aliases: &'static [Alias],
    pub(super) funct7: u32,
    pub(super) funct3: u32,
    /// `*w`：opcode 0111011
    pub(super) word: bool,
    /// 压缩形式（优先次序）
    pub(super) rvc: &'static [Rvc],
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rs1: ValueId,
    pub(super) rs2: ValueId,
    pub(super) rd: Gpr,
}

const MASK: u32 = 0xFE00_707F;

impl Form {
    const fn bits(&self) -> u32 {
        self.funct7 << 25 | self.funct3 << 12 | if self.word { 0x3B } else { 0x33 }
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    /// 压缩候选：（形式，展开），可交换的再加源对调
    fn cands(&self, rd: u8, rs1: u8, rs2: u8) -> Vec<(Rvc, Ops)> {
        let mut v = Vec::new();
        for &r in self.rvc {
            v.push((r, Ops { rd, rs1, rs2, imm: 0 }));
            if matches!(r, Rvc::Add | Rvc::Mv | Rvc::Xor | Rvc::Or | Rvc::And | Rvc::Addw) {
                v.push((r, Ops { rd, rs1: rs2, rs2: rs1, imm: 0 }));
            }
        }
        v
    }

    /// 物理编号（rd，rs1，rs2）
    fn nums(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<(u8, u8, u8), PrintError> {
        let n = |g: Gpr| phys(g, self.op).map(|n| n as u8);
        Ok((n(f.rd)?, n(gpr_of(ssa, f.rs1, self.op)?)?, n(gpr_of(ssa, f.rs2, self.op)?)?))
    }

    pub(super) fn state<'a>(&self, f: &Fields, itn: &mlircontext::Interners) -> OperationState<'a> {
        OperationState::default().operand(f.rs1).operand(f.rs2).result_ty(itn.legacy_ty(&Type::from(f.rd)))
    }

    pub(super) fn from_op(&self, op: &Operation<'_>, itn: &Interners) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let &[rs1, rs2] = op.operands() else { return Err(()) };
        Ok(Fields { rs1, rs2, rd: gpr_result(op.result_types(), itn)? })
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, results, .. } = ir_parse(ssa, p, 2, &[])?;
        let Ok(rd) = gpr_result(&results, ssa.interners()) else {
            return p.err("结果必须是 !riscv.x");
        };
        Ok(Fields { rs1: operands[0], rs2: operands[1], rd })
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &[f.rs1, f.rs2], None, &[], &[Type::from(f.rd)])
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let alias = self.aliases.iter().find(|a| a.mnemonic == m);
        if m != self.mnemonic && alias.is_none() {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rd = asm_gpr(p)?;
        p.expect(",")?;
        let a = asm_gpr(p)?;
        let (rs1, rs2) = match alias {
            Some(al) if al.rs1 => (Gpr::ZERO, a),
            Some(_) => (a, Gpr::ZERO),
            None => {
                p.expect(",")?;
                (a, asm_gpr(p)?)
            }
        };
        p.end_line()?;
        let v1 = p.read_reg(ssa, rs1.unit(), rs1.into());
        let v2 = p.read_reg(ssa, rs2.unit(), rs2.into());
        p.def_reg(rd.def_unit());
        Ok(Fields { rs1: v1, rs2: v2, rd })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let (rs1, rs2) = (gpr_of(ssa, f.rs1, self.op)?, gpr_of(ssa, f.rs2, self.op)?);
        let rd = name(f.rd, self.op)?;
        for a in self.aliases {
            let (zero, other) = if a.rs1 { (rs1, rs2) } else { (rs2, rs1) };
            if zero == Gpr::ZERO {
                return Ok(format!("{} {rd}, {}", a.mnemonic, name(other, self.op)?));
            }
        }
        Ok(format!("{} {rd}, {}, {}", self.mnemonic, name(rs1, self.op)?, name(rs2, self.op)?))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(w) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if w & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let (rd, rs1, rs2) = (rd_of(w), rs1_of(w), rs2_of(w));
        let v1 = p.read_reg(ssa, rs1.unit(), rs1.into());
        let v2 = p.read_reg(ssa, rs2.unit(), rs2.into());
        p.def_reg(rd.def_unit());
        Ok(Fields { rs1: v1, rs2: v2, rd })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let (rd, rs1, rs2) = self.nums(f, ssa)?;
        match rvc::choose(out, &self.cands(rd, rs1, rs2)) {
            Some(h) => out.u16_le(h),
            None => out.u32_le(self.bits() | u32::from(rs2) << 20 | u32::from(rs1) << 15 | u32::from(rd) << 7),
        }
        Ok(())
    }
}
