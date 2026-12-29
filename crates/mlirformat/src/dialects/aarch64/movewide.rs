//! 宽立即数装入一族的共用实现：`movn`、`movz`、`movk`。不是 op。
//!
//! ```text
//! 31 30 29 28    23 22 21 20          5 4   0
//! sf  opc  100101   hw     imm16         Rd
//! ```
//!
//! - opc：00 MOVN，10 MOVZ，11 MOVK。32 位时 hw 只能是 0 / 1。Rd 编号 31 是零寄存器。
//! - MOVK 只改 Rd 的一个 16 位段，所以还读 Rd 的旧值（operand `rd_in`）。
//! - 别名：MOVZ / MOVN 能表示成 `mov Rd, #值` 时首选 `mov`（GNU / LLVM 规则：`imm16 == 0 && hw != 0` 不用别名；
//!   32 位 MOVN 的 `imm16 == 0xffff` 不用别名）。读 `mov Rd, #值` 时，能用 MOVZ 的归 MOVZ，否则能用 MOVN 的归 MOVN。
//! - IR 文字：MOVZ / MOVN ` [imm16 = 4660, hw = 1] : -> !aarch64.w<5>`；MOVK ` %old [..] : !aarch64.x<7> -> !aarch64.x<7>`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, StaticSingleAssignment, Ty, ValueId};

use super::common::{asm_gpr, asm_imm_width, gpr_read, movn_chunk, movz_chunk, name, phys, signed, truncate};
use super::reg::{Gpr, R31};
use crate::{AsmCursor, Constraint, McCursor, ParseError, PrintError, Reg, VerifyMsg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// opc：0 MOVN，2 MOVZ，3 MOVK
    pub(super) opc: u32,
}

/// 各成员共有的字段（`rd_in` 只有 MOVK 用）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rd_in: ValueId,
    pub(super) rd: Gpr,
    pub(super) imm16: u16,
    pub(super) hw: u8,
}

const MASK: u32 = 0x7F80_0000;
const MOVN: u32 = 0;
const MOVZ: u32 = 2;
const MOVK: u32 = 3;

/// `hw` 选的 16 位段在位宽内
pub(super) struct HwRange;

impl HwRange {
    fn ok(hw: u8, rd: Gpr) -> Result<(), &'static str> {
        if hw > 3 || (!rd.wide && hw > 1) { Err("hw 超出位宽") } else { Ok(()) }
    }
}

impl Constraint<(&u8, &Gpr)> for HwRange {
    fn check(_: &Interners, (hw, rd): (&u8, &Gpr)) -> Result<(), VerifyMsg> {
        Self::ok(*hw, *rd).map_err(|e| String::from(e).into())
    }
}

impl Form {
    const fn bits(&self) -> u32 {
        0x1280_0000 | self.opc << 29
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    const fn keeps(&self) -> bool {
        self.opc == MOVK
    }

    /// 本成员装入的值（MOVK 为写入的段）
    fn value(&self, f: &Fields) -> u64 {
        let v = (f.imm16 as u64) << (16 * f.hw as u32);
        if self.opc == MOVN { truncate(!v, f.rd.wide) } else { v }
    }

    /// 打印时是否用 `mov` 别名
    fn alias(&self, f: &Fields) -> bool {
        match self.opc {
            MOVZ => !(f.imm16 == 0 && f.hw != 0),
            MOVN => !(f.imm16 == 0 && f.hw != 0) && !(!f.rd.wide && f.imm16 == 0xFFFF),
            _ => false,
        }
    }

    fn check(&self, f: &Fields) -> Result<(), &'static str> {
        HwRange::ok(f.hw, f.rd)
    }

    /// 读入后登记寄存器
    fn regs(&self, ssa: &mut StaticSingleAssignment<'_>, rd: Gpr, read: impl FnOnce(&mut StaticSingleAssignment<'_>, u32, Ty) -> ValueId) -> (ValueId, Option<u32>) {
        let rd_in = if self.keeps() {
            let ty = rd.ty(ssa.cfg().interners());
            read(ssa, rd.unit(R31::Zr), ty)
        } else {
            ValueId::default()
        };
        (rd_in, rd.def_unit(R31::Zr))
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let rd = asm_gpr(p, R31::Zr)?;
        p.expect(",")?;
        let (imm16, hw) = if m == "mov" && self.opc != MOVK {
            let v = asm_imm_width(p, rd.wide)?;
            match (self.opc, movz_chunk(v, rd.wide), movn_chunk(v, rd.wide)) {
                (MOVZ, Some(c), _) | (MOVN, None, Some(c)) => c,
                _ => return p.err(format!("该值不由 {} 装入", self.mnemonic)),
            }
        } else if m == self.mnemonic {
            let imm = p.imm_u64()?;
            let Ok(imm16) = u16::try_from(imm) else { return p.err("imm16 超出 0..=65535") };
            let hw = if p.eat(",") {
                p.expect("lsl")?;
                match p.imm()? {
                    s @ (0 | 16 | 32 | 48) => (s / 16) as u8,
                    _ => return p.err("移位只能是 lsl #0/16/32/48"),
                }
            } else {
                0
            };
            (imm16, hw)
        } else {
            return p.err(format!("不是 {}", self.mnemonic));
        };
        let f = Fields {
            rd_in: ValueId::default(),
            rd,
            imm16,
            hw,
        };
        if let Err(e) = self.check(&f) {
            return p.err(e);
        }
        p.end_line()?;
        let (rd_in, def) = self.regs(ssa, rd, |ssa, u, t| p.read_reg(ssa, u, t));
        p.def_reg(def);
        Ok(Fields { rd_in, ..f })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<String, PrintError> {
        if self.keeps() {
            gpr_read(ssa, f.rd_in, f.rd.wide, self.op)?;
        }
        let d = name(f.rd, R31::Zr, self.op)?;
        if self.alias(f) {
            return Ok(format!("mov {d}, #{}", signed(self.value(f), f.rd.wide)));
        }
        let shift = if f.hw == 0 { String::new() } else { format!(", lsl #{}", 16 * f.hw as u32) };
        Ok(format!("{} {d}, #{}{shift}", self.mnemonic, f.imm16))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        let rd = Gpr {
            wide: word >> 31 != 0,
            num: Some((word & 0x1F) as u8),
        };
        let f = Fields {
            rd_in: ValueId::default(),
            rd,
            imm16: (word >> 5) as u16,
            hw: ((word >> 21) & 3) as u8,
        };
        if let Err(e) = self.check(&f) {
            return p.err(e);
        }
        p.advance(4);
        let (rd_in, def) = self.regs(ssa, rd, |ssa, u, t| p.read_reg(ssa, u, t));
        p.def_reg(def);
        Ok(Fields { rd_in, ..f })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<Vec<u8>, PrintError> {
        if self.keeps() {
            gpr_read(ssa, f.rd_in, f.rd.wide, self.op)?;
        }
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let word = (f.rd.wide as u32) << 31 | self.bits() | (f.hw as u32) << 21 | (f.imm16 as u32) << 5 | phys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
