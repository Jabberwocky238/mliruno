//! 符号引用（SPEC 6.9）：[`Symbol`]（名字 + addend）与调用目标 [`PcRel`]（符号或已知偏移），
//! 以及它们在汇编、IR 文字、属性里的读写。不是 op。
//!
//! - 汇编：`foo`、`foo+16`、`foo-8`；已知偏移就是数。
//! - IR 文字：`@foo`、`@foo+16`；已知偏移是属性 `offset`。
//! - 属性：`symbol = @foo`、`addend = 16`（为 0 时省略）。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlircontext::{Attribute, NamedAttr, Operation, Str};

use super::common::{asm_int, int, int_attr};
use crate::{AsmCursor, Cursor, ParseError, PropSpec, PropValue};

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
}

/// PC 相对的目标（`call`）：符号（经 fixup 由 mlirtarget 回填），或已知的字节偏移（反汇编得到，直接编码）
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

/// 调用目标作属性 `target`（通用格式里是字典）：`target = {symbol = @foo, addend = 8}` 或 `target = {offset = 16}`
impl PropValue for PcRel {
    fn from_attr(a: Option<&Attribute<'_>>, _: &PropSpec) -> Result<Self, ()> {
        let Some(Attribute::Dict(es)) = a else { return Err(()) };
        let get = |n: &str| es.iter().find(|e| &*e.name == n).and_then(|e| e.value.as_ref());
        let num = |a: Option<&Attribute<'_>>| match a {
            None => Ok(0),
            Some(Attribute::Int { lit, .. }) => lit.trim().parse::<i64>().map_err(|_| ()),
            Some(_) => Err(()),
        };
        if es.iter().any(|e| !matches!(&*e.name, "symbol" | "addend" | "offset")) {
            return Err(());
        }
        match (get("symbol"), get("offset")) {
            (Some(Attribute::SymbolRef(s)), None) if s.len() == 1 => Ok(Self::Symbol(Symbol { name: s[0].to_string(), addend: num(get("addend"))? })),
            (None, Some(o)) if get("addend").is_none() => Ok(Self::Offset(num(Some(o))?)),
            _ => Err(()),
        }
    }

    fn to_attr(&self, _: &PropSpec) -> Option<Attribute<'static>> {
        Some(Attribute::Dict(self.attrs()))
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &PropSpec) -> Result<Self, ParseError> {
        let at = p.pos();
        let a = p.attr()?;
        Self::from_attr(Some(&a), spec).or_else(|()| Err(ParseError::new(at, "调用目标应为 {symbol = @f[, addend = n]} 或 {offset = n}")))
    }

    fn print(&self, spec: &PropSpec) -> String {
        self.to_attr(spec).map(|a| format!("{a}")).unwrap_or_default()
    }

    fn present(&self, _: &PropSpec) -> bool {
        true
    }

    fn absent(_: &PropSpec) -> Self {
        Self::default()
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &PropSpec) -> bool {
        p.ws();
        p.peek() == Some(b'{')
    }
}
