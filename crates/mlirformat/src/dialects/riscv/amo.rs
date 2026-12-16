//! 原子访存一族（A 扩展）的共用实现：`lr`、`sc`、`amoswap` … `amomaxu`，各分 `.w` / `.d`。不是 op。
//!
//! ```text
//! 31    27 26 25 24 20 19 15 14  12 11  7 6      0
//!   funct5 aq rl   rs2   rs1  funct3   rd  0101111      funct3：010 w，011 d；lr 的 rs2 为 0
//! ```
//!
//! - 定序位 `aq` / `rl` 是参数（属性，SPEC 6.9）：汇编里写成助记符后缀 `.aq` / `.rl` / `.aqrl`。
//! - 汇编：`lr.w rd, (rs1)`，`sc.w rd, rs2, (rs1)`，`amoadd.d.aqrl rd, rs2, (rs1)`。
//! - IR 文字：` %rs2, %rs1 [aq = 1] : !riscv.x<12>, !riscv.x<11> -> !riscv.x<10>`（数据在前，地址在后；`lr` 只有地址；
//!   `aq` / `rl` 为 0 时不写）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, NamedAttr, Operation, OperationState, Type, ValueId};

use super::common::{IrParts, asm_gpr, gpr_of, gpr_result, ir_parse, ir_print, name, phys, rd_of, rs1_of, rs2_of};
use super::reg::Gpr;
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    /// 不带定序后缀的助记符（`amoadd.w`）
    pub(super) mnemonic: &'static str,
    pub(super) funct5: u32,
    /// `.d`（funct3 011；否则 `.w`，010）
    pub(super) double: bool,
    /// `lr`：没有数据 rs2
    pub(super) lr: bool,
}

impl Form {
    /// 访存事实（都是原子访问，`ordered`）：`lr` 读、`sc` 写、`amo*` 读改写，地址 `rs1`，4 / 8 字节
    pub(super) fn accesses(&self, rs1: ValueId) -> alloc::vec::Vec<crate::Access> {
        let size = crate::AccessSize::Fixed(Some(if self.double { 8 } else { 4 }));
        let read = crate::Access { ordered: true, ..crate::Access::read(rs1, size.clone()) };
        let write = crate::Access { ordered: true, ..crate::Access::write(rs1, size) };
        match (self.lr, self.funct5) {
            (true, _) => alloc::vec![read],
            // sc 的 funct5 为 00011
            (false, 0b00011) => alloc::vec![write],
            _ => alloc::vec![read, write],
        }
    }
}

/// 各成员共有的字段（`lr` 不用 `rs2`）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// 数据 rs2
    pub(super) rs2: ValueId,
    /// 地址 rs1
    pub(super) rs1: ValueId,
    pub(super) rd: Gpr,
    pub(super) aq: bool,
    pub(super) rl: bool,
}

/// 定序后缀，下标为 `aq << 1 | rl`
const SUFFIX: [&str; 4] = ["", ".rl", ".aq", ".aqrl"];

impl Form {
    const fn bits(&self) -> u32 {
        self.funct5 << 27 | (if self.double { 3 } else { 2 }) << 12 | 0x2F
    }

    const fn mask(&self) -> u32 {
        0xF800_707F | if self.lr { 0x01F0_0000 } else { 0 }
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (self.mask() as u64, self.bits() as u64)
    }

    fn attrs<'a>(f: &Fields) -> Vec<NamedAttr<'a>> {
        let mut a = Vec::new();
        if f.aq {
            a.push(NamedAttr::int("aq", 1));
        }
        if f.rl {
            a.push(NamedAttr::int("rl", 1));
        }
        a
    }

    pub(super) fn state<'a>(&self, f: &Fields, itn: &mlircontext::Interners) -> OperationState<'a> {
        let s = if self.lr { OperationState::default() } else { OperationState::default().operand(f.rs2) };
        OperationState { attrs: Self::attrs(f), ..s.operand(f.rs1).result_ty(itn.legacy_ty(&Type::from(f.rd))) }
    }

    pub(super) fn from_op(&self, op: &Operation<'_>, itn: &Interners) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let flag = |n: &str| match op.attr(itn, n) {
            None => Ok(false),
            Some(_) => match op.int_attr(itn, n).ok_or(())? {
                0 => Ok(false),
                1 => Ok(true),
                _ => Err(()),
            },
        };
        let (rs2, rs1) = match (self.lr, op.operands()) {
            (true, &[rs1]) => (ValueId::default(), rs1),
            (false, &[rs2, rs1]) => (rs2, rs1),
            _ => return Err(()),
        };
        Ok(Fields { rs2, rs1, rd: gpr_result(op.result_types(), itn)?, aq: flag("aq")?, rl: flag("rl")? })
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, attrs, results, .. } = ir_parse(ssa, p, if self.lr { 1 } else { 2 }, &["aq", "rl"])?;
        let mut flags = [false; 2];
        for (i, a) in attrs.iter().enumerate() {
            flags[i] = match a {
                None | Some(0) => false,
                Some(1) => true,
                Some(_) => return p.err("`aq` / `rl` 只能是 0 或 1"),
            };
        }
        let Ok(rd) = gpr_result(&results, ssa.interners()) else {
            return p.err("结果必须是 !riscv.x");
        };
        let (rs2, rs1) = if self.lr { (ValueId::default(), operands[0]) } else { (operands[0], operands[1]) };
        Ok(Fields { rs2, rs1, rd, aq: flags[0], rl: flags[1] })
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut attrs = Vec::new();
        if f.aq {
            attrs.push(("aq", 1));
        }
        if f.rl {
            attrs.push(("rl", 1));
        }
        let operands: &[ValueId] = if self.lr { &[f.rs1] } else { &[f.rs2, f.rs1] };
        ir_print(ssa, p, operands, None, &attrs, &[Type::from(f.rd)])
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let Some(order) = m.strip_prefix(self.mnemonic).and_then(|s| SUFFIX.iter().position(|x| *x == s)) else {
            return p.err(format!("不是 {}", self.mnemonic));
        };
        let rd = asm_gpr(p)?;
        p.expect(",")?;
        let data = if self.lr {
            None
        } else {
            let r = asm_gpr(p)?;
            p.expect(",")?;
            Some(r)
        };
        p.expect("(")?;
        let base = asm_gpr(p)?;
        p.expect(")")?;
        p.end_line()?;
        let mut f = Fields { rd, aq: order & 2 != 0, rl: order & 1 != 0, ..Fields::default() };
        if let Some(r) = data {
            f.rs2 = p.read_reg(ssa, r.unit(), r.into());
        }
        f.rs1 = p.read_reg(ssa, base.unit(), base.into());
        p.def_reg(rd.def_unit());
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let suffix = SUFFIX[usize::from(f.aq) << 1 | usize::from(f.rl)];
        let base = name(gpr_of(ssa, f.rs1, self.op)?, self.op)?;
        let rd = name(f.rd, self.op)?;
        if self.lr {
            return Ok(format!("{}{suffix} {rd}, ({base})", self.mnemonic));
        }
        Ok(format!("{}{suffix} {rd}, {}, ({base})", self.mnemonic, name(gpr_of(ssa, f.rs2, self.op)?, self.op)?))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(w) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if w & self.mask() != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let mut f = Fields { rd: rd_of(w), aq: w >> 26 & 1 != 0, rl: w >> 25 & 1 != 0, ..Fields::default() };
        if !self.lr {
            let r = rs2_of(w);
            f.rs2 = p.read_reg(ssa, r.unit(), r.into());
        }
        let base = rs1_of(w);
        f.rs1 = p.read_reg(ssa, base.unit(), base.into());
        p.def_reg(f.rd.def_unit());
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<u32, PrintError> {
        let rs2 = if self.lr { 0 } else { phys(gpr_of(ssa, f.rs2, self.op)?, self.op)? };
        let order = u32::from(f.aq) << 26 | u32::from(f.rl) << 25;
        Ok(self.bits() | order | rs2 << 20 | phys(gpr_of(ssa, f.rs1, self.op)?, self.op)? << 15 | phys(f.rd, self.op)? << 7)
    }
}
