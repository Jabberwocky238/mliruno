//! 单寄存器访存（寄存器偏移寻址）一族的共用实现：`ldr_reg`、`strb_reg` 等。不是 op。
//!
//! ```text
//! 31 30 29 27 26 25 24 23 22 21 20  16 15  13 12 11 10 9   5 4   0
//!  size  111  0  00   opc   1    Rm   option  S  1  0   Rn    Rt
//! ```
//!
//! - 地址 = Rn + extend(Rm) << (S ? size : 0)。option：010 uxtw、011 lsl（Rm 为 X）、110 sxtw、111 sxtx；其余保留。
//!   Rm 在 option 为 x11 时按 X 读，否则按 W 读；编号 31 是零寄存器。Rn 编号 31 是 SP，Rt 编号 31 是零寄存器。
//! - 数据类型与变体同 `ldst_imm.rs`（`ldr` 的 W / X 等）。
//! - 汇编：option 011 且 S = 0 时省略整段；011 且 S = 1 写 `lsl #size`（字节访问写 `lsl #0`）；
//!   其余写扩展名，S = 1 时带 `#size`（字节访问为 `#0`）。
//! - IR 文字：取数 ` %n, %m [option = 3, shift = 1] : !aarch64.x<1>, !aarch64.x<2> -> !aarch64.x<0>`；
//!   存数 ` %t, %n, %m [sf = 1, option = 3, shift = 0] : .. ->`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Interners, OperationState, Ty, Type, ValueId, NamedAttr};

use super::common::{IrParts, asm_gpr, gpr_read, ir_parse, ir_print, name, phys};
use super::ldst_imm::Variant;
use super::reg::{Gpr, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    pub(super) store: bool,
    pub(super) variants: &'static [Variant],
}

/// 各成员共有的字段：`data`、`wide` 只有存数用，`rt` 只有取数用
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) data: ValueId,
    pub(super) rt: Gpr,
    pub(super) wide: bool,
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
    const fn bits(v: Variant) -> u32 {
        v.size << 30 | 0x3820_0800 | v.opc << 22
    }

    /// 第 `i` 个变体的判定表项
    pub(super) const fn pattern(&self, i: usize) -> (u64, u64) {
        (MASK as u64, Self::bits(self.variants[i]) as u64)
    }

    /// 访存事实：地址 rn + rm（不是常量），算作 rn 所指的整个对象
    pub(super) fn mem_access(&self, f: &Fields) -> alloc::vec::Vec<crate::Access> {
        alloc::vec![if self.store { crate::Access::write(f.rn, crate::AccessSize::Whole) } else { crate::Access::read(f.rn, crate::AccessSize::Whole) }]
    }

    fn variant(&self, wide: bool) -> Option<Variant> {
        self.variants.iter().copied().find(|v| v.wide == wide)
    }

    const fn width(&self, f: &Fields) -> bool {
        if self.store { f.wide } else { f.rt.wide }
    }

    fn check(&self, f: &Fields) -> Result<Variant, &'static str> {
        let v = self.variant(self.width(f)).ok_or("该数据类型没有这种位宽")?;
        if EXTENDS.get(usize::from(f.option)).copied().flatten().is_none() {
            return Err("option 只能是 uxtw / lsl / sxtw / sxtx");
        }
        Ok(v)
    }

    const fn has_sf(&self) -> bool {
        self.store && self.variants.len() > 1
    }

    fn operands(&self, f: &Fields) -> Vec<ValueId> {
        if self.store { vec![f.data, f.rn, f.rm] } else { vec![f.rn, f.rm] }
    }

    fn results<'a>(&self, f: &Fields) -> Vec<Type<'a>> {
        if self.store { Vec::new() } else { vec![f.rt.into()] }
    }

    fn attrs(&self, f: &Fields) -> Vec<(&'static str, i128)> {
        let mut a = vec![("option", f.option.into()), ("shift", f.shift.into())];
        if self.has_sf() {
            a.insert(0, ("sf", f.wide.into()));
        }
        a
    }

    pub(super) fn state<'a>(&self, f: &Fields, itn: &mlircontext::Interners) -> OperationState<'a> {
        let attrs = self.attrs(f).into_iter().map(|(k, v)| NamedAttr::int(k, v as i64)).collect::<Vec<_>>();
        let mut st = OperationState::default().with_attrs(itn, attrs);
        for v in self.operands(f) {
            st = st.operand(v);
        }
        st.results_ty((self.results(f)).into_iter().map(|t| itn.legacy_ty(&t)))
    }

    /// 由 operand、属性（依次 `sf`?、`option`、`shift`）、结果类型拼出字段
    fn assemble(&self, operands: &[ValueId], attrs: &[i128], results: &[Ty], itn: &Interners) -> Result<Fields, &'static str> {
        let (data, rn, rm) = match (self.store, operands) {
            (true, &[d, n, m]) => (d, n, m),
            (false, &[n, m]) => (ValueId::default(), n, m),
            _ => return Err("operand 个数不对"),
        };
        let rt = match (self.store, results) {
            (true, []) => Gpr::default(),
            (false, [t]) => Gpr::try_from(itn.legacy_type(*t)).map_err(|()| "结果必须是 !aarch64.x / !aarch64.w")?,
            _ => return Err("结果个数不对"),
        };
        let bit = |v: i128| match v {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err("sf / shift 只能是 0 / 1"),
        };
        let (wide, rest) = if self.has_sf() {
            (bit(attrs[0])?, &attrs[1..])
        } else {
            (self.store && self.variants[0].wide, attrs)
        };
        let option = u8::try_from(rest[0]).map_err(|_| "option 超出范围")?;
        let f = Fields {
            data,
            rt,
            wide,
            rn,
            rm,
            option,
            shift: bit(rest[1])?,
        };
        self.check(&f)?;
        Ok(f)
    }

    pub(super) fn from_op(&self, op: &mlircontext::Operation<'_>, itn: &Interners) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let mut attrs = Vec::new();
        if self.has_sf() {
            attrs.push(op.int_attr(itn, "sf").ok_or(())?.into());
        }
        attrs.push(op.int_attr(itn, "option").ok_or(())?.into());
        attrs.push(op.int_attr(itn, "shift").ok_or(())?.into());
        self.assemble(op.operands(), &attrs, op.result_types(), itn).map_err(|_| ())
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let names: &[&str] = if self.has_sf() { &["sf", "option", "shift"] } else { &["option", "shift"] };
        let IrParts { operands, attrs, results } = ir_parse(ssa, p, 2 + self.store as usize, names)?;
        self.assemble(&operands, &attrs, &results, ssa.interners()).or_else(|e| p.err(e))
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &self.operands(f), &self.attrs(f), &self.results(f))
    }

    /// 读入后登记寄存器：读数据（存数）、Rn、Rm，写 Rt（取数）
    fn regs<'a>(&self, ssa: &mut SsaCfg<'a>, rt: Gpr, rn: Gpr, rm: Gpr, mut read: impl FnMut(&mut SsaCfg<'a>, u32, Type<'a>) -> ValueId) -> (Fields, Option<u32>) {
        let data = if self.store { read(ssa, rt.unit(R31::Zr), rt.into()) } else { ValueId::default() };
        let n = read(ssa, rn.unit(R31::Sp), rn.into());
        let m = read(ssa, rm.unit(R31::Zr), rm.into());
        let def = if self.store { None } else { rt.def_unit(R31::Zr) };
        let f = Fields {
            data,
            rt: if self.store { Gpr::default() } else { rt },
            wide: self.store && rt.wide,
            rn: n,
            rm: m,
            option: 0,
            shift: false,
        };
        (f, def)
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rt = asm_gpr(p, R31::Zr)?;
        let Some(v) = self.variant(rt.wide) else { return p.err("该数据类型没有这种位宽") };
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
                Some(a) if a == i64::from(v.size) => true,
                // 非字节访问写 `#0` 等于不移位；字节访问的 `#0` 是 S = 1
                Some(0) => v.size == 0,
                Some(_) => return p.err(format!("移位量只能是 0 或 {}", v.size)),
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

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let v = self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let rt = if self.store { gpr_read(ssa, f.data, v.wide, self.op)? } else { f.rt };
        let t = name(rt, R31::Zr, self.op)?;
        let n = name(gpr_read(ssa, f.rn, true, self.op)?, R31::Sp, self.op)?;
        let mm = name(gpr_read(ssa, f.rm, rm_wide(f.option), self.op)?, R31::Zr, self.op)?;
        let ext = EXTENDS[usize::from(f.option)].unwrap_or_default();
        let tail = match (f.option, f.shift) {
            (3, false) => String::new(),
            (_, false) => format!(", {ext}"),
            (_, true) => format!(", {ext} #{}", v.size),
        };
        Ok(format!("{} {t}, [{n}, {mm}{tail}]", self.mnemonic))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        let Some(v) = self.variants.iter().copied().find(|&v| word & MASK == Self::bits(v)) else {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        };
        let option = ((word >> 13) & 7) as u8;
        if EXTENDS[usize::from(option)].is_none() {
            return p.err("保留的 option");
        }
        p.advance(4);
        let rt = Gpr {
            wide: v.wide,
            num: Some((word & 0x1F) as u8),
        };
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

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let v = self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let rt = if self.store { gpr_read(ssa, f.data, v.wide, self.op)? } else { f.rt };
        let rn = gpr_read(ssa, f.rn, true, self.op)?;
        let rm = gpr_read(ssa, f.rm, rm_wide(f.option), self.op)?;
        let word = Self::bits(v) | phys(rm, self.op)? << 16 | u32::from(f.option) << 13 | (f.shift as u32) << 12 | phys(rn, self.op)? << 5 | phys(rt, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
