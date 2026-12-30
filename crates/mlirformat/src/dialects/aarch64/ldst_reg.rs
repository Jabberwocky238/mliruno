//! 单寄存器访存（寄存器偏移寻址）一族的共用实现：`ldr_reg`、`strb_reg` 等。不是 op。
//!
//! ```text
//! 31 30 29 27 26 25 24 23 22 21 20  16 15  13 12 11 10 9   5 4   0
//!  size  111  V  00   opc   1    Rm   option  S  1  0   Rn    Rt
//! ```
//!
//! - 地址 = Rn + extend(Rm) << (S ? scale : 0)，scale 为访问字节数的 log2（Q 为 4）。option：010 uxtw、011 lsl（Rm 为 X）、110 sxtw、111 sxtx；其余保留。
//!   Rm 在 option 为 x11 时按 X 读，否则按 W 读；编号 31 是零寄存器。Rn 编号 31 是 SP，Rt 编号 31 是零寄存器。
//! - 数据类型与变体同 `ldst_imm.rs`（`ldr` 的 W / X 等）。
//! - 汇编：option 011 且 S = 0 时省略整段；011 且 S = 1 写 `lsl #scale`（字节访问写 `lsl #0`）；
//!   其余写扩展名，S = 1 时带 `#scale`（字节访问为 `#0`）。
//! - IR 文字：取数 ` %n, %m [option = 3] shift : !aarch64.x<1>, !aarch64.x<2> -> !aarch64.x<0>`；
//!   存数 ` %t, %n, %m [option = 3] wide : .. ->`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{StaticSingleAssignment, Ty, ValueId};

use super::common::{asm_data, asm_gpr, data_read, dname, dphys, gpr_read, name, phys};
use super::ldst_imm::Access;
use super::reg::{DataKind, DataReg, Gpr, R31};
use crate::{AsmCursor, McCursor, ParseError, PrintError, Reg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    pub(super) store: bool,
    pub(super) variants: &'static [Access],
}

/// 各成员共有的字段：`data`、`kind` 只有存数用，`rt` 只有取数用
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) data: ValueId,
    pub(super) rt: DataReg,
    pub(super) kind: DataKind,
    pub(super) rn: ValueId,
    pub(super) rm: ValueId,
    pub(super) option: u8,
    pub(super) shift: bool,
}

const MASK: u32 = 0xFFE0_0C00;

/// 扩展名，下标即 option（`None` 为保留编码）
const EXTENDS: [Option<&str>; 8] = [None, None, Some("uxtw"), Some("lsl"), None, None, Some("sxtw"), Some("sxtx")];

/// Rm 是否按 X 读
const fn rm_wide(option: u8) -> bool {
    option & 1 == 1
}

impl Form {
    const fn bits(v: Access) -> u32 {
        v.head() | 0x3820_0800
    }

    /// 第 `i` 个变体的判定表项
    pub(super) const fn pattern(&self, i: usize) -> (u64, u64) {
        (MASK as u64, Self::bits(self.variants[i]) as u64)
    }

    /// 访存事实：地址 rn + rm（不是常量），算作 rn 所指的整个对象
    pub(super) fn mem_access(&self, f: &Fields) -> alloc::vec::Vec<crate::Access> {
        alloc::vec![if self.store { crate::Access::write(f.rn, crate::AccessSize::Whole) } else { crate::Access::read(f.rn, crate::AccessSize::Whole) }]
    }

    fn variant(&self, kind: DataKind) -> Option<Access> {
        self.variants.iter().copied().find(|v| v.kind == kind)
    }

    const fn kind(&self, f: &Fields) -> DataKind {
        if self.store { f.kind } else { f.rt.kind() }
    }

    fn check(&self, f: &Fields) -> Result<Access, &'static str> {
        let v = self.variant(self.kind(f)).ok_or("该数据类型没有这种寄存器")?;
        if EXTENDS.get(usize::from(f.option)).copied().flatten().is_none() {
            return Err("option 只能是 uxtw / lsl / sxtw / sxtx");
        }
        Ok(v)
    }

    /// 字段放得进编码（op 的 `Fits` 约束用）
    pub(super) fn encodable(&self, f: &Fields) -> Result<(), String> {
        self.check(f).map(drop).map_err(String::from)
    }

    /// 读入后登记寄存器：读数据（存数）、Rn、Rm，写 Rt（取数）
    fn regs(&self, ssa: &mut StaticSingleAssignment<'_>, rt: DataReg, rn: Gpr, rm: Gpr, mut read: impl FnMut(&mut StaticSingleAssignment<'_>, u32, Ty) -> ValueId) -> (Fields, Option<u32>) {
        let data = if self.store {
            let ty = rt.ty(ssa.ctx());
            read(ssa, rt.unit(), ty)
        } else {
            ValueId::default()
        };
        let ty = rn.ty(ssa.ctx());
        let n = read(ssa, rn.unit(R31::Sp), ty);
        let ty = rm.ty(ssa.ctx());
        let m = read(ssa, rm.unit(R31::Zr), ty);
        let def = if self.store { None } else { rt.def_unit() };
        let f = Fields {
            data,
            rt: if self.store { DataReg::default() } else { rt },
            kind: if self.store { rt.kind() } else { DataKind::default() },
            rn: n,
            rm: m,
            option: 0,
            shift: false,
        };
        (f, def)
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rt = asm_data(p)?;
        let Some(v) = self.variant(rt.kind()) else { return p.err("该数据类型没有这种寄存器") };
        p.expect(",")?;
        p.expect("[")?;
        let rn = asm_gpr(p, R31::Sp)?;
        if !rn.wide {
            return p.err("基址必须是 X 寄存器或 SP");
        }
        p.expect(",")?;
        let rm = asm_gpr(p, R31::Zr)?;
        let (option, shift) = if p.eat(",") {
            let w = p.word()?;
            let Some(option) = EXTENDS.iter().position(|e| *e == Some(w)) else {
                return p.err(format!("扩展方式 `{w}` 无效"));
            };
            // `lsl` 必须带移位量；扩展名的移位量可省
            let amount = if w == "lsl" {
                Some(p.imm()?)
            } else {
                let at = p.pos();
                p.imm().map(Some).unwrap_or_else(|_| {
                    p.reset(at);
                    None
                })
            };
            let shift = match amount {
                None => false,
                Some(a) if a == i64::from(v.scale()) => true,
                // 非字节访问写 `#0` 等于不移位；字节访问的 `#0` 是 S = 1
                Some(0) => v.scale() == 0,
                Some(_) => return p.err(format!("移位量只能是 0 或 {}", v.scale())),
            };
            (option as u8, shift)
        } else {
            (3, false)
        };
        if rm.wide != rm_wide(option) {
            return p.err("Rm 位宽与扩展方式不符");
        }
        p.expect("]")?;
        p.end_line()?;
        let (f, def) = self.regs(ssa, rt, rn, rm, |ssa, u, t| p.read_reg(ssa, u, t));
        if !self.store {
            p.def_reg(def);
        }
        Ok(Fields { option, shift, ..f })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<String, PrintError> {
        let v = self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let rt = if self.store { data_read(ssa, f.data, v.kind, self.op)? } else { f.rt };
        let t = dname(rt, self.op)?;
        let n = name(gpr_read(ssa, f.rn, true, self.op)?, R31::Sp, self.op)?;
        let mm = name(gpr_read(ssa, f.rm, rm_wide(f.option), self.op)?, R31::Zr, self.op)?;
        let ext = EXTENDS[usize::from(f.option)].unwrap_or_default();
        let tail = match (f.option, f.shift) {
            (3, false) => String::new(),
            (_, false) => format!(", {ext}"),
            (_, true) => format!(", {ext} #{}", v.scale()),
        };
        Ok(format!("{} {t}, [{n}, {mm}{tail}]", self.mnemonic))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        let Some(v) = self.variants.iter().copied().find(|&v| word & MASK == Self::bits(v)) else {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        };
        let option = ((word >> 13) & 7) as u8;
        if EXTENDS[usize::from(option)].is_none() {
            return p.err("保留的 option");
        }
        p.advance(4);
        let rt = DataReg::with(v.kind, Some((word & 0x1F) as u8));
        let rn = Gpr {
            wide: true,
            num: Some(((word >> 5) & 0x1F) as u8),
        };
        let rm = Gpr {
            wide: rm_wide(option),
            num: Some(((word >> 16) & 0x1F) as u8),
        };
        let (f, def) = self.regs(ssa, rt, rn, rm, |ssa, u, t| p.read_reg(ssa, u, t));
        if !self.store {
            p.def_reg(def);
        }
        Ok(Fields {
            option,
            shift: (word >> 12) & 1 != 0,
            ..f
        })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<Vec<u8>, PrintError> {
        let v = self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let rt = if self.store { data_read(ssa, f.data, v.kind, self.op)? } else { f.rt };
        let rn = gpr_read(ssa, f.rn, true, self.op)?;
        let rm = gpr_read(ssa, f.rm, rm_wide(f.option), self.op)?;
        let word = Self::bits(v) | phys(rm, self.op)? << 16 | u32::from(f.option) << 13 | (f.shift as u32) << 12 | phys(rn, self.op)? << 5 | dphys(rt, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
