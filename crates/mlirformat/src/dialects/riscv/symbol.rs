//! 符号引用（SPEC 6.9）：[`Symbol`]（名字 + addend），立即数字段"数或符号"的 [`Lo12`] / [`Hi20`]，
//! 跳转目标 [`PcRel`]（符号或已知偏移），以及它们在汇编、IR 文字、属性里的读写。不是 op。
//!
//! - 汇编：`foo`、`foo+16`；`%lo(foo+8)`、`%hi(foo)`、`%pcrel_hi(foo)`；已知偏移就是数。
//! - IR 文字：`@foo`、`@foo+16`（operand 之后）；已知偏移是属性 `offset`。
//! - 属性：`symbol = @foo`、`addend = 16`（为 0 时省略）；数为各 op 自己的属性（`imm`、`offset`）。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlircontext::{Attribute, NamedAttr, Operation, Str};

use super::common::{asm_int, int, int_attr};
use crate::{AsmCursor, Cursor, ParseError};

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

    pub(super) fn attrs<'a>(&self) -> Vec<NamedAttr<'a>> {
        let mut a = alloc::vec![NamedAttr { name: Str::from("symbol"), value: Some(Attribute::SymbolRef(alloc::vec![Str::from(self.name.clone())])) }];
        if self.addend != 0 {
            a.push(int("addend", self.addend));
        }
        a
    }

    /// 从属性取回；没有 `symbol` 属性时为 `None`
    pub(super) fn from_attrs(op: &Operation<'_>) -> Result<Option<Self>, ()> {
        match op.attr("symbol").and_then(|a| a.value.as_ref()) {
            Some(Attribute::SymbolRef(s)) if s.len() == 1 => {
                let addend = if op.attr("addend").is_some() { int_attr(op, "addend")? } else { 0 };
                Ok(Some(Self { name: s[0].to_string(), addend }))
            }
            Some(_) => Err(()),
            None => Ok(None),
        }
    }

    /// 读汇编 `foo`、`foo+16`、`foo-8`
    pub(super) fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let name = p.word()?.to_string();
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

/// 低 12 位的立即数字段：数，或 `%lo(..)` 符号（写符号时编码填 0，登记 fixup，由 mlirtarget 回填）。
///
/// 用在 `addi`、取数 / 存数的偏移、`jalr` 的偏移。机器码读回只会得到数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lo12 {
    /// 已知的数（-2048..2048）
    Imm(i64),
    /// `%lo(foo+8)`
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

    pub(super) const fn symbol(&self) -> Option<&Symbol> {
        match self {
            Self::Imm(_) => None,
            Self::Symbol(s) => Some(s),
        }
    }

    /// 汇编：数或 `%lo(foo+8)`
    pub(super) fn asm(&self) -> String {
        match self {
            Self::Imm(v) => format!("{v}"),
            Self::Symbol(s) => format!("%lo({})", s.asm()),
        }
    }

    /// 汇编里读数或 `%lo(..)`；数须在 12 位有符号范围内
    pub(super) fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        if let Some(s) = Symbol::asm_parse_modified(p, "lo")? {
            return Ok(Self::Symbol(s));
        }
        let v = asm_int(p)?;
        if !(-2048..2048).contains(&v) {
            return p.err("立即数超出 12 位有符号范围");
        }
        Ok(Self::Imm(v))
    }
}

/// 高 20 位的立即数字段（`lui`、`auipc`）：数（0..2^20），或符号（`lui` 为 `%hi(..)`，`auipc` 为 `%pcrel_hi(..)`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hi20 {
    /// 已知的 20 位数
    Imm(i64),
    Symbol(Symbol),
}

impl Default for Hi20 {
    fn default() -> Self {
        Self::Imm(0)
    }
}

impl Hi20 {
    pub(super) const fn imm(&self) -> Option<i64> {
        match self {
            Self::Imm(v) => Some(*v),
            Self::Symbol(_) => None,
        }
    }

    pub(super) const fn symbol(&self) -> Option<&Symbol> {
        match self {
            Self::Imm(_) => None,
            Self::Symbol(s) => Some(s),
        }
    }

    /// 汇编：数或 `%<modifier>(foo)`
    pub(super) fn asm(&self, modifier: &str) -> String {
        match self {
            Self::Imm(v) => format!("{v}"),
            Self::Symbol(s) => format!("%{modifier}({})", s.asm()),
        }
    }

    /// 汇编里读数（0..2^20）或 `%<modifier>(..)`
    pub(super) fn asm_parse(p: &mut AsmCursor<'_>, modifier: &str) -> Result<Self, ParseError> {
        if let Some(s) = Symbol::asm_parse_modified(p, modifier)? {
            return Ok(Self::Symbol(s));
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
    pub(super) fn attrs<'a>(&self) -> Vec<NamedAttr<'a>> {
        match self {
            Self::Symbol(s) => s.attrs(),
            Self::Offset(o) => alloc::vec![int("offset", *o)],
        }
    }

    pub(super) fn from_attrs(op: &Operation<'_>) -> Result<Self, ()> {
        match Symbol::from_attrs(op)? {
            Some(s) => Ok(Self::Symbol(s)),
            None => Ok(Self::Offset(int_attr(op, "offset")?)),
        }
    }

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
        if p.eat("-") || p.word().is_ok_and(|w| w.starts_with(|c: char| c.is_ascii_digit())) {
            p.reset(save);
            Ok(Self::Offset(asm_int(p)?))
        } else {
            p.reset(save);
            Symbol::asm_parse(p).map(Self::Symbol)
        }
    }
}
