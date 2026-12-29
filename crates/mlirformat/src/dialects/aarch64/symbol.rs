//! 符号引用（SPEC 6.9）：[`Symbol`]（名字 + addend）与 PC 相对目标 [`PcRel`]（符号或已知偏移），
//! 以及它们在汇编、IR 文字、属性里的读写。不是 op。
//!
//! - 汇编：`foo`、`foo+16`、`foo-8`；`:lo12:foo+16`；已知偏移 `#8`。
//! - IR 文字：`@foo`、`@foo+16`；已知偏移 `+8` / `-8`。
//! - 属性：`symbol = @foo`、`addend = 16`（为 0 时省略）；已知偏移 `offset = 8`。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlircontext::{Attribute, NamedAttr, Operation, Slot, Str};


use crate::{AsmCursor, Cursor, ParseError, PropValue};

/// 符号 + addend
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Symbol {
    /// 符号名（不带 `@`）
    pub name: String,
    pub addend: i64,
}

/// PC 相对的目标：符号（经 fixup 由 mlirtarget 回填），或已知的字节偏移（反汇编得到，直接编码）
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

    pub(super) fn attrs<'a>(&self) -> Vec<NamedAttr<'a>> {
        let mut a = alloc::vec![NamedAttr { name: Str::from("symbol"), value: Some(Attribute::SymbolRef(alloc::vec![Str::from(self.name.clone())])) }];
        if self.addend != 0 {
            a.push(NamedAttr::int("addend", self.addend));
        }
        a
    }

    /// 从属性取回；没有 `symbol` 属性时为 `None`
    pub(super) fn from_attrs(op: &Operation<'_>, itn: &mlircontext::Interners) -> Result<Option<Self>, ()> {
        match op.attr(itn, "symbol") {
            Some(Attribute::SymbolRef(s)) if s.len() == 1 => {
                let addend = if op.attr(itn, "addend").is_some() { op.int_attr(itn, "addend").ok_or(())? } else { 0 };
                Ok(Some(Self { name: s[0].to_string(), addend }))
            }
            Some(_) => Err(()),
            None => Ok(None),
        }
    }

    /// 读汇编 `foo`、`foo+16`、`foo-8`
    pub(super) fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let name = p.ident()?.to_string();
        if name.starts_with(|c: char| c.is_ascii_digit()) {
            return p.err("符号名不能以数字开头");
        }
        let addend = if p.eat("+") {
            addend(p)?
        } else if p.eat("-") {
            -addend(p)?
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
}

/// 汇编里 `+` / `-` 之后的十进制或 `0x` 数
fn addend(p: &mut AsmCursor<'_>) -> Result<i64, ParseError> {
    let w = p.word()?;
    let v = match w.strip_prefix("0x").or_else(|| w.strip_prefix("0X")) {
        Some(h) => i64::from_str_radix(h, 16),
        None => w.parse(),
    };
    v.or_else(|_| p.err(format!("addend `{w}` 无效")))
}

impl PcRel {
    pub(super) fn attrs<'a>(&self) -> Vec<NamedAttr<'a>> {
        match self {
            Self::Symbol(s) => s.attrs(),
            Self::Offset(o) => alloc::vec![NamedAttr::int("offset", *o)],
        }
    }

    pub(super) fn from_attrs(op: &Operation<'_>, itn: &mlircontext::Interners) -> Result<Self, ()> {
        match Symbol::from_attrs(op, itn)? {
            Some(s) => Ok(Self::Symbol(s)),
            None => Ok(Self::Offset(op.int_attr(itn, "offset").ok_or(())?)),
        }
    }

    /// 汇编：`foo+16` 或 `#8`
    pub(super) fn asm(&self) -> String {
        match self {
            Self::Symbol(s) => s.asm(),
            Self::Offset(o) => format!("#{o}"),
        }
    }

    pub(super) fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.ws();
        let save = p.pos();
        if p.eat("#") {
            p.reset(save);
            Ok(Self::Offset(p.imm()?))
        } else {
            Symbol::asm_parse(p).map(Self::Symbol)
        }
    }

    /// IR：`@foo+16` 或 `+8`
    pub(super) fn ir(&self) -> String {
        match self {
            Self::Symbol(s) => s.ir(),
            Self::Offset(o) => format!("{o:+}"),
        }
    }

    pub(super) fn ir_parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        if p.at(b'@') {
            return Symbol::ir_parse(p).map(Self::Symbol);
        }
        let neg = p.eat("-");
        if !neg {
            p.expect("+")?;
        }
        let v = p.number::<i64>()?;
        Ok(Self::Offset(if neg { -v } else { v }))
    }
}

/// 低 12 位的立即数字段：数，或 `:lo12:` 符号（写符号时编码填 0，登记 fixup，由 mlirtarget 回填）。
///
/// 用在 `add`（立即数）与无符号偏移的访存（SPEC 6.9）。机器码读回只会得到数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lo12 {
    /// 已知的数（访存为字节偏移，`add` 为加数）
    Imm(i64),
    /// `:lo12:foo+8`
    Symbol(Symbol),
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
            Self::Symbol(_) => None,
        }
    }

    /// 汇编：`:lo12:foo+8`；数的写法由各 op 自己打印
    pub(super) fn asm_symbol(s: &Symbol) -> String {
        format!(":lo12:{}", s.asm())
    }

    /// 汇编里读 `:lo12:foo+8`；不是 `:lo12:` 时返回 `None`，游标不动
    pub(super) fn asm_parse_symbol(p: &mut AsmCursor<'_>) -> Result<Option<Symbol>, ParseError> {
        p.ws();
        if !p.eat(":lo12:") {
            return Ok(None);
        }
        Symbol::asm_parse(p).map(Some)
    }
}

/// 符号存 `@foo`，addend 不为 0 时为 `[@foo, 16]`；没有名字的不存
impl PropValue for Symbol {
    fn from_attr(itn: &mlircontext::Interners, a: Option<&Attribute<'_>>, spec: &Slot) -> Result<Self, ()> {
        let (s, addend) = match a {
            None => return Ok(Self::default()),
            Some(Attribute::SymbolRef(s)) => (s, 0),
            Some(Attribute::Array(v)) => match v.as_slice() {
                [Attribute::SymbolRef(s), k] => (s, <i64 as PropValue>::from_attr(itn, Some(k), spec)?),
                _ => return Err(()),
            },
            Some(_) => return Err(()),
        };
        let [name] = s.as_slice() else { return Err(()) };
        Ok(Self { name: name.to_string(), addend })
    }

    fn to_attr(&self, _: &mlircontext::Interners, _: &Slot) -> Option<Attribute<'static>> {
        if self.name.is_empty() {
            return None;
        }
        let r = Attribute::SymbolRef(alloc::vec![Str::from(self.name.clone())]);
        Some(if self.addend == 0 { r } else { Attribute::Array(alloc::vec![r, Attribute::bare_int(self.addend)]) })
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        Self::ir_parse(p)
    }

    fn print(&self, _: &mlircontext::Interners, _: &Slot) -> String {
        self.ir()
    }

    fn present(&self, _: &mlircontext::Interners, _: &Slot) -> bool {
        !self.name.is_empty()
    }

    fn absent(_: &mlircontext::Interners, _: &Slot) -> Self {
        Self::default()
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.at(b'@')
    }
}

/// 数存整数，符号存成符号属性（见 [`Symbol`]）；custom 形式为 `8` 或 `@foo+8`
impl PropValue for Lo12 {
    fn from_attr(itn: &mlircontext::Interners, a: Option<&Attribute<'_>>, spec: &Slot) -> Result<Self, ()> {
        match a {
            Some(Attribute::SymbolRef(_) | Attribute::Array(_)) => Symbol::from_attr(itn, a, spec).map(Self::Symbol),
            _ => <i64 as PropValue>::from_attr(itn, a, spec).map(Self::Imm),
        }
    }

    fn to_attr(&self, itn: &mlircontext::Interners, spec: &Slot) -> Option<Attribute<'static>> {
        match self {
            Self::Imm(v) => Some(Attribute::bare_int(*v)),
            Self::Symbol(s) => s.to_attr(itn, spec),
        }
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
        if p.at(b'@') { Symbol::ir_parse(p).map(Self::Symbol) } else { <i64 as PropValue>::parse(p, spec).map(Self::Imm) }
    }

    fn print(&self, _: &mlircontext::Interners, _: &Slot) -> String {
        match self {
            Self::Imm(v) => format!("{v}"),
            Self::Symbol(s) => s.ir(),
        }
    }

    fn present(&self, _: &mlircontext::Interners, _: &Slot) -> bool {
        true
    }

    fn absent(_: &mlircontext::Interners, _: &Slot) -> Self {
        Self::default()
    }

    fn ahead(p: &mut Cursor<'_, '_>, spec: &Slot) -> bool {
        p.at(b'@') || <i64 as PropValue>::ahead(p, spec)
    }
}

/// 数存整数，符号存成符号属性（见 [`Symbol`]）；custom 形式为 `+8` 或 `@foo+16`
impl PropValue for PcRel {
    fn from_attr(itn: &mlircontext::Interners, a: Option<&Attribute<'_>>, spec: &Slot) -> Result<Self, ()> {
        Ok(match Lo12::from_attr(itn, a, spec)? {
            Lo12::Imm(v) => Self::Offset(v),
            Lo12::Symbol(s) => Self::Symbol(s),
        })
    }

    fn to_attr(&self, itn: &mlircontext::Interners, spec: &Slot) -> Option<Attribute<'static>> {
        match self {
            Self::Offset(v) => Some(Attribute::bare_int(*v)),
            Self::Symbol(s) => s.to_attr(itn, spec),
        }
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        Self::ir_parse(p)
    }

    fn print(&self, _: &mlircontext::Interners, _: &Slot) -> String {
        self.ir()
    }

    fn present(&self, _: &mlircontext::Interners, _: &Slot) -> bool {
        true
    }

    fn absent(_: &mlircontext::Interners, _: &Slot) -> Self {
        Self::default()
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.at(b'@') || p.at(b'+') || p.at(b'-')
    }
}
