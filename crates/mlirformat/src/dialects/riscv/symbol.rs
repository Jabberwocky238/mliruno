//! 符号引用（SPEC 6.9）：[`Symbol`]（名字 + addend），立即数字段"数或符号"的 [`Lo12`] / [`Hi20`]，
//! 跳转目标 [`PcRel`]（符号或已知偏移），以及它们在汇编、IR 文字、属性里的读写。不是 op。
//!
//! - 汇编：`foo`、`foo+16`；`%lo(foo+8)`、`%hi(foo)`、`%tprel_hi(x)`、`%tprel_lo(x)`（相对线程指针 `tp`）、`%pcrel_hi(foo)`、`%pcrel_lo(.Lpcrel_hi0)`；已知偏移就是数。
//! - `%pcrel_lo` 同 LLVM（`setPreInstrSymbol`）：引用配对的 `auipc` 这条指令（汇编里是挂在它前面的指令标签，
//!   不开块）；IR 里是配对 `auipc` 的结果值（多一个 operand，写作 `pcrel_lo(%v)`），fixup 目标是那条 op。
//! - IR 文字：`@foo`、`@foo+16`（operand 之后），相对 `tp` 的写 `tprel @foo`；已知偏移是属性 `offset`。
//! - 属性：`symbol = @foo`、`addend = 16`（为 0 时省略）；相对 `tp` 的是 `["tprel", 符号]`；数为各 op 自己的属性（`imm`、`offset`）。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};

use mlircontext::{Attr, AttrData, Context, Slot, StaticSingleAssignment, ValueId};

use super::common::asm_int;
use super::fixups::{LO12_I, LO12_S, PCREL_LO12_I, PCREL_LO12_S, TPREL_LO12_I, TPREL_LO12_S};
use crate::{AsmCursor, AsmPrinter, Cursor, ImpliesReg, McOut, ParseError, PrintError, PropValue, Target};

/// 符号 + addend
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Symbol {
    /// 符号名（不带 `@`）
    pub name: String,
    pub addend: i64,
}

impl Symbol {
    /// 汇编写法：`foo`、`foo+16`、`foo-8`
    pub(super) fn asm(&self) -> String {
        match self.addend {
            0 => self.name.clone(),
            a => format!("{}{a:+}", self.name),
        }
    }

    /// IR 写法：`@foo`、`@foo+16`
    pub(super) fn ir(&self) -> String {
        format!("@{}", self.asm())
    }

    /// 读汇编 `foo`、`foo+16`、`foo-8`
    pub(super) fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let name = p.ident()?.to_string();
        if name.starts_with(|c: char| c.is_ascii_digit()) {
            return p.err("符号名不能以数字开头");
        }
        let addend = if p.eat("+") {
            asm_int(p)?
        } else if p.eat("-") {
            -asm_int(p)?
        } else {
            0
        };
        Ok(Self { name, addend })
    }

    /// 读 IR `@foo`、`@foo+16`
    pub(super) fn ir_parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        let name = p.symbol()?.to_string();
        let addend = if p.eat("+") {
            p.number::<i64>()?
        } else if p.eat("-") {
            -p.number::<i64>()?
        } else {
            0
        };
        Ok(Self { name, addend })
    }

    /// 相对 `tp` 的符号的属性：`["tprel", 符号]`
    fn tprel_to_attr(&self, ctx: &Context, spec: &Slot) -> Option<Attr> {
        let tag = ctx.attr(AttrData::Str { text: ctx.sym(TPREL), ty: None });
        Some(ctx.attr(AttrData::Array(Box::from([tag, self.to_attr(ctx, spec)?]))))
    }

    /// [`Self::tprel_to_attr`] 的逆；不是这种属性为 `None`
    fn tprel_from_attr(ctx: &Context, a: Option<Attr>, spec: &Slot) -> Option<Self> {
        let AttrData::Array(v) = ctx.attr_data(a?) else { return None };
        let [tag, s] = **v else { return None };
        matches!(ctx.attr_data(tag), AttrData::Str { text, .. } if ctx.sym_str(*text) == TPREL).then(|| Self::from_attr(ctx, Some(s), spec).ok())?
    }

    /// 汇编里读 `%<modifier>(foo+8)`；不是这个修饰符时返回 `None`，游标不动
    pub(super) fn asm_parse_modified(p: &mut AsmCursor<'_>, modifier: &str) -> Result<Option<Self>, ParseError> {
        p.ws();
        let save = p.pos();
        if !(p.eat("%") && p.eat(modifier) && p.eat("(")) {
            p.reset(save);
            return Ok(None);
        }
        let s = Self::asm_parse(p)?;
        p.expect(")")?;
        Ok(Some(s))
    }
}

/// IR 文字与属性里相对线程指针的符号的标记
const TPREL: &str = "tprel";

/// 低 12 位的立即数字段：数，`%lo(..)` 符号，或 `%pcrel_lo(..)`（写符号时编码填 0，登记 fixup，由 mlirtarget 回填）。
///
/// 用在 `addi`、取数 / 存数的偏移、`jalr` 的偏移。机器码读回只会得到数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lo12 {
    /// 已知的数（-2048..2048）
    Imm(i64),
    /// `%lo(foo+8)`
    Symbol(Symbol),
    /// `%tprel_lo(x)`：线程局部量 `x` 相对线程指针的偏移的低 12 位
    Tprel(Symbol),
    /// `%pcrel_lo(..)`：配对 `auipc` 的结果值是 op 的另一个字段 `pair`
    PcrelLo,
}

impl Default for Lo12 {
    fn default() -> Self {
        Self::Imm(0)
    }
}

impl Lo12 {
    /// 已知的数；符号为 `None`
    pub(super) const fn imm(&self) -> Option<i64> {
        match self {
            Self::Imm(v) => Some(*v),
            _ => None,
        }
    }

    /// 汇编：数、`%lo(foo+8)` 或 `%pcrel_lo(.Lpcrel_hi0)`（给配对的 `auipc` 要一个指令标签）
    pub(super) fn asm(&self, ssa: &StaticSingleAssignment<'_>, pr: &AsmPrinter, pair: Option<ValueId>) -> Result<String, PrintError> {
        Ok(match self {
            Self::Imm(v) => format!("{v}"),
            Self::Symbol(s) => format!("%lo({})", s.asm()),
            Self::Tprel(s) => format!("%tprel_lo({})", s.asm()),
            Self::PcrelLo => format!("%pcrel_lo({})", pr.insn_label(Self::auipc(ssa, pair)?, "pcrel_hi")),
        })
    }

    /// 配对值的定义 op，须为 `riscv.auipc`
    fn auipc(ssa: &StaticSingleAssignment<'_>, pair: Option<ValueId>) -> Result<mlircontext::OpId, PrintError> {
        match pair.and_then(|v| ssa.value(v).defining_op()) {
            Some(op) if ssa.op(op).is::<super::Auipc>() => Ok(op),
            _ => Err(PrintError::new("%pcrel_lo 配对的值不是 auipc 的结果")),
        }
    }

    /// 编进指令的 12 位数（符号为 0）
    pub(super) fn field(&self, op: &str) -> Result<i64, PrintError> {
        match self {
            Self::Imm(v) if (-2048..2048).contains(v) => Ok(*v),
            Self::Imm(v) => Err(PrintError::new(format!("{op}: 立即数 {v} 超出 12 位"))),
            _ => Ok(0),
        }
    }

    /// 登记符号的 fixup（`store`：S 型立即数）；数什么也不做
    pub(super) fn fixup(&self, ssa: &StaticSingleAssignment<'_>, out: &mut McOut, store: bool, pair: Option<ValueId>) -> Result<(), PrintError> {
        match self {
            Self::Imm(_) => {}
            Self::Symbol(s) => out.fixup(0, if store { LO12_S } else { LO12_I }, Target::Symbol(s.name.clone()), s.addend),
            Self::Tprel(s) => out.fixup(0, if store { TPREL_LO12_S } else { TPREL_LO12_I }, Target::Symbol(s.name.clone()), s.addend),
            Self::PcrelLo => out.fixup(0, if store { PCREL_LO12_S } else { PCREL_LO12_I }, Target::Op(Self::auipc(ssa, pair)?), 0),
        }
        Ok(())
    }

    /// 汇编里读数、`%lo(..)` 或 `%pcrel_lo(<指令标签>)`（标签须标在一条 `auipc` 上，一并给出它的结果值）；数须在 12 位有符号范围内
    pub(super) fn asm_parse(ssa: &StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<(Self, Option<ValueId>), ParseError> {
        if let Some(s) = Symbol::asm_parse_modified(p, "lo")? {
            return Ok((Self::Symbol(s), None));
        }
        if let Some(s) = Symbol::asm_parse_modified(p, "tprel_lo")? {
            return Ok((Self::Tprel(s), None));
        }
        p.ws();
        if p.eat("%pcrel_lo(") {
            let op = p.insn_label()?;
            p.expect(")")?;
            if !ssa.op(op).is::<super::Auipc>() {
                return p.err("%pcrel_lo 的标签应标在 auipc 上");
            }
            return Ok((Self::PcrelLo, Some(ssa.op(op).results()[0])));
        }
        let v = asm_int(p)?;
        if !(-2048..2048).contains(&v) {
            return p.err("立即数超出 12 位有符号范围");
        }
        Ok((Self::Imm(v), None))
    }

    /// 基址就是配对的 `auipc` 结果时（选指令时如此）op 的 `pair` 字段：`%pcrel_lo` 为 `base`，其余没有
    pub fn pair_of(&self, base: ValueId) -> Option<ValueId> {
        self.implies_reg().then_some(base)
    }
}

/// `%pcrel_lo` 时 op 多一个 operand：配对的 `auipc` 的结果（op 宏 `#[dtype(reg = Gpr, when = ..)]`）
impl ImpliesReg for Lo12 {
    fn implies_reg(&self) -> bool {
        matches!(self, Self::PcrelLo)
    }
}

/// 数存整数，符号存成符号属性（见 [`Symbol`]），`%pcrel_lo` 没有属性。
/// custom 形式紧跟在 operand 之后，连分隔一起读写：` [offset = 4]`、`, @foo+16`、`, pcrel_lo`（其后是 `(%v)`）
impl PropValue for Lo12 {
    fn from_attr(ctx: &Context, a: Option<Attr>, spec: &Slot) -> Result<Self, ()> {
        if let Some(s) = Symbol::tprel_from_attr(ctx, a, spec) {
            return Ok(Self::Tprel(s));
        }
        match a {
            None => Ok(Self::PcrelLo),
            Some(_) => match num(ctx, a, spec, -2048..2048)? {
                Some(v) => Ok(Self::Imm(v)),
                None => Symbol::from_attr(ctx, a, spec).map(Self::Symbol),
            },
        }
    }

    fn to_attr(&self, ctx: &Context, spec: &Slot) -> Option<Attr> {
        match self {
            Self::Imm(v) => Some(int(ctx, *v)),
            Self::Symbol(s) => s.to_attr(ctx, spec),
            Self::Tprel(s) => s.tprel_to_attr(ctx, spec),
            Self::PcrelLo => None,
        }
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
        if p.at(b'[') {
            return bracketed(p, spec.name, -2048..2048).map(Self::Imm);
        }
        p.expect(",")?;
        if p.eat(TPREL) {
            return Symbol::ir_parse(p).map(Self::Tprel);
        }
        if p.eat("pcrel_lo") { Ok(Self::PcrelLo) } else { Symbol::ir_parse(p).map(Self::Symbol) }
    }

    fn print(&self, _: &Context, spec: &Slot) -> String {
        match self {
            Self::Imm(v) => format!(" [{} = {v}]", spec.name),
            Self::Symbol(s) => format!(", {}", s.ir()),
            Self::Tprel(s) => format!(", {TPREL} {}", s.ir()),
            Self::PcrelLo => String::from(", pcrel_lo"),
        }
    }

    fn present(&self, _: &Context, _: &Slot) -> bool {
        true
    }

    fn absent(_: &Context, _: &Slot) -> Self {
        Self::default()
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.at(b'[') || p.at(b',')
    }
}

/// 不带类型的整数属性
fn int(ctx: &Context, v: i64) -> Attr {
    ctx.attr(AttrData::int(v.into(), None))
}

/// 整数属性，须在 `range` 内；不是整数（符号）为 `None`
fn num(ctx: &Context, a: Option<Attr>, spec: &Slot, range: core::ops::Range<i64>) -> Result<Option<i64>, ()> {
    if matches!(a.map(|a| ctx.attr_data(a)), Some(AttrData::SymbolRef(_) | AttrData::Array(_))) {
        return Ok(None);
    }
    let v = <i64 as PropValue>::from_attr(ctx, a, spec)?;
    if range.contains(&v) { Ok(Some(v)) } else { Err(()) }
}

/// IR 里的 `[name = 4]`，数须在 `range` 内
fn bracketed(p: &mut Cursor<'_, '_>, name: &str, range: core::ops::Range<i64>) -> Result<i64, ParseError> {
    p.expect("[")?;
    p.expect(name)?;
    p.expect("=")?;
    let neg = p.eat("-");
    let v = p.number::<i64>()?;
    let v = if neg { -v } else { v };
    p.expect("]")?;
    if range.contains(&v) { Ok(v) } else { p.err(format!("`{name}` 的值 {v} 超出范围")) }
}

/// 符号存 `@foo`，addend 不为 0 时为 `[@foo, 16]`；没有名字的（`invoke` 经寄存器调用时）不存
impl PropValue for Symbol {
    fn from_attr(ctx: &Context, a: Option<Attr>, spec: &Slot) -> Result<Self, ()> {
        let Some(a) = a else { return Ok(Self::default()) };
        let (s, addend) = match ctx.attr_data(a) {
            AttrData::Array(v) => {
                let [s, k] = **v else { return Err(()) };
                (ctx.attr_data(s), <i64 as PropValue>::from_attr(ctx, Some(k), spec)?)
            }
            s => (s, 0),
        };
        let AttrData::SymbolRef(s) = s else { return Err(()) };
        let [name] = **s else { return Err(()) };
        Ok(Self { name: ctx.sym_str(name).to_string(), addend })
    }

    fn to_attr(&self, ctx: &Context, _: &Slot) -> Option<Attr> {
        if self.name.is_empty() {
            return None;
        }
        let r = ctx.attr(AttrData::SymbolRef(Box::from([ctx.sym(&self.name)])));
        Some(if self.addend == 0 { r } else { ctx.attr(AttrData::Array(Box::from([r, int(ctx, self.addend)]))) })
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        Self::ir_parse(p)
    }

    fn print(&self, _: &Context, _: &Slot) -> String {
        self.ir()
    }

    fn present(&self, _: &Context, _: &Slot) -> bool {
        !self.name.is_empty()
    }

    fn absent(_: &Context, _: &Slot) -> Self {
        Self::default()
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.at(b'@')
    }
}

/// 高 20 位的立即数字段（`lui`、`auipc`）：数（0..2^20），或符号（`lui` 为 `%hi(..)`，`auipc` 为 `%pcrel_hi(..)`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hi20 {
    /// 已知的 20 位数
    Imm(i64),
    Symbol(Symbol),
    /// `%tprel_hi(x)`：线程局部量 `x` 相对线程指针的偏移的高 20 位（只有 `lui`）
    Tprel(Symbol),
}

impl Default for Hi20 {
    fn default() -> Self {
        Self::Imm(0)
    }
}

impl Hi20 {
    /// 汇编：数或 `%<modifier>(foo)`
    pub(super) fn asm(&self, modifier: &str) -> String {
        match self {
            Self::Imm(v) => format!("{v}"),
            Self::Symbol(s) => format!("%{modifier}({})", s.asm()),
            Self::Tprel(s) => format!("%tprel_hi({})", s.asm()),
        }
    }

    /// 汇编里读数（0..2^20）或 `%<modifier>(..)`
    pub(super) fn asm_parse(p: &mut AsmCursor<'_>, modifier: &str) -> Result<Self, ParseError> {
        if let Some(s) = Symbol::asm_parse_modified(p, modifier)? {
            return Ok(Self::Symbol(s));
        }
        if modifier == "hi" && let Some(s) = Symbol::asm_parse_modified(p, "tprel_hi")? {
            return Ok(Self::Tprel(s));
        }
        let v = asm_int(p)?;
        if !(0..1 << 20).contains(&v) {
            return p.err("立即数超出 20 位无符号范围");
        }
        Ok(Self::Imm(v))
    }
}

/// PC 相对的目标（`jal`、`call`）：符号（经 fixup 由 mlirtarget 回填），或已知的字节偏移（反汇编得到，直接编码）
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PcRel {
    Symbol(Symbol),
    Offset(i64),
}

impl Default for PcRel {
    fn default() -> Self {
        Self::Offset(0)
    }
}

impl PcRel {
    /// 汇编：`foo+16` 或数
    pub(super) fn asm(&self) -> String {
        match self {
            Self::Symbol(s) => s.asm(),
            Self::Offset(o) => format!("{o}"),
        }
    }

    pub(super) fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.ws();
        let save = p.pos();
        if p.eat("-") || p.eat("+") || p.word().is_ok_and(|w| w.starts_with(|c: char| c.is_ascii_digit())) {
            p.reset(save);
            Ok(Self::Offset(asm_int(p)?))
        } else {
            p.reset(save);
            Symbol::asm_parse(p).map(Self::Symbol)
        }
    }
}

/// 数存整数，符号存成符号属性（见 [`Symbol`]）；custom 形式为 `[imm = 4]` 或 `@foo+16`
impl PropValue for Hi20 {
    fn from_attr(ctx: &Context, a: Option<Attr>, spec: &Slot) -> Result<Self, ()> {
        if let Some(s) = Symbol::tprel_from_attr(ctx, a, spec) {
            return Ok(Self::Tprel(s));
        }
        match num(ctx, a, spec, 0..1 << 20)? {
            Some(v) => Ok(Self::Imm(v)),
            None => Symbol::from_attr(ctx, a, spec).map(Self::Symbol),
        }
    }

    fn to_attr(&self, ctx: &Context, spec: &Slot) -> Option<Attr> {
        match self {
            Self::Imm(v) => Some(int(ctx, *v)),
            Self::Symbol(s) => s.to_attr(ctx, spec),
            Self::Tprel(s) => s.tprel_to_attr(ctx, spec),
        }
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        if p.eat(TPREL) {
            return Symbol::ir_parse(p).map(Self::Tprel);
        }
        if p.at(b'[') { bracketed(p, "imm", 0..1 << 20).map(Self::Imm) } else { Symbol::ir_parse(p).map(Self::Symbol) }
    }

    fn print(&self, _: &Context, _: &Slot) -> String {
        match self {
            Self::Imm(v) => format!("[imm = {v}]"),
            Self::Symbol(s) => s.ir(),
            Self::Tprel(s) => format!("{TPREL} {}", s.ir()),
        }
    }

    fn present(&self, _: &Context, _: &Slot) -> bool {
        true
    }

    fn absent(_: &Context, _: &Slot) -> Self {
        Self::default()
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.at(b'[') || p.at(b'@') || p.at(b't')
    }
}

/// 数存整数，符号存成符号属性（见 [`Symbol`]）；custom 形式为 `[offset = 4]` 或 `@foo+16`
impl PropValue for PcRel {
    fn from_attr(ctx: &Context, a: Option<Attr>, spec: &Slot) -> Result<Self, ()> {
        match num(ctx, a, spec, i64::MIN..i64::MAX)? {
            Some(v) => Ok(Self::Offset(v)),
            None => Symbol::from_attr(ctx, a, spec).map(Self::Symbol),
        }
    }

    fn to_attr(&self, ctx: &Context, spec: &Slot) -> Option<Attr> {
        match self {
            Self::Offset(v) => Some(int(ctx, *v)),
            Self::Symbol(s) => s.to_attr(ctx, spec),
        }
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        if p.at(b'[') { bracketed(p, "offset", i64::MIN..i64::MAX).map(Self::Offset) } else { Symbol::ir_parse(p).map(Self::Symbol) }
    }

    fn print(&self, _: &Context, _: &Slot) -> String {
        match self {
            Self::Offset(v) => format!("[offset = {v}]"),
            Self::Symbol(s) => s.ir(),
        }
    }

    fn present(&self, _: &Context, _: &Slot) -> bool {
        true
    }

    fn absent(_: &Context, _: &Slot) -> Self {
        Self::default()
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.at(b'[') || p.at(b'@')
    }
}
