//! 位标志属性：`#arith.overflow<..>` / `#llvm.overflow<..>`（整数溢出标志）。
//!
//! op 结构体里存成 [`OverflowFlags`]（可复制、不分配）：从 `Operation` 转换成结构体时只读属性体里的几个词，
//! 写回成属性时才做出 `Attribute`。方言名取自字段的 `#[attr(dialect = ..)]`。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Extended, Slot, Str};

use crate::{Cursor, ParseError, PropValue};

/// 整数溢出标志（MLIR 的 `IntegerOverflowFlags`）：`nsw`、`nuw`，缺省没有
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct OverflowFlags(u8);

impl OverflowFlags {
    /// 没有标志
    pub const NONE: Self = Self(0);
    /// 有符号不溢出
    pub const NSW: Self = Self(1);
    /// 无符号不溢出
    pub const NUW: Self = Self(2);

    /// 各位的名字，按 MLIR 打印的先后
    const WORDS: [&str; 2] = ["nsw", "nuw"];

    /// 含有 `o` 的全部标志
    #[inline]
    pub const fn contains(self, o: Self) -> bool {
        self.0 & o.0 == o.0
    }

    /// 并集
    #[inline]
    pub const fn union(self, o: Self) -> Self {
        Self(self.0 | o.0)
    }

    /// 交集（MLIR 的 `mergeOverflowFlags`：两个 op 合成一个时取最保守的）
    #[inline]
    pub const fn intersection(self, o: Self) -> Self {
        Self(self.0 & o.0)
    }

    /// 没有任何标志
    #[inline]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// 属性体：`<nsw, nuw>`，没有标志时 `<none>`
    fn body(self) -> String {
        if self.is_empty() {
            return String::from("<none>");
        }
        let words: Vec<&str> = Self::WORDS.iter().enumerate().filter(|(i, _)| self.0 & (1 << i) != 0).map(|(_, w)| *w).collect();
        format!("<{}>", words.join(", "))
    }

    /// 从属性体读（词之间逗号分隔，先后不限）
    fn from_body(body: &str) -> Option<Self> {
        // 最常见的没有标志，直接比对，不逐词切分
        if body == "<none>" {
            return Some(Self::NONE);
        }
        let inner = body.trim().strip_prefix('<')?.strip_suffix('>')?;
        let mut bits = 0u8;
        for w in inner.split(',').map(str::trim) {
            bits |= match w {
                "none" => 0,
                w => 1 << Self::WORDS.iter().position(|x| *x == w)?,
            };
        }
        Some(Self(bits))
    }

    /// 从属性读：方言属性 `#arith.overflow<..>`，或位的整数值（MLIR 通用格式里 `llvm` 方言写 `3 : i32`）
    fn from_attribute(a: &Attribute<'_>) -> Option<Self> {
        match a {
            Attribute::Extended { ext, ty: None } if ext.params.is_empty() => Self::from_body(ext.body.as_deref()?),
            Attribute::Int { lit, .. } => lit.parse::<u8>().ok().filter(|b| *b < 1 << Self::WORDS.len()).map(Self),
            _ => None,
        }
    }
}

impl PropValue for OverflowFlags {
    fn from_attr(a: Option<&Attribute<'_>>, _: &Slot) -> Result<Self, ()> {
        match a {
            None => Ok(Self::NONE),
            Some(a) => Self::from_attribute(a).ok_or(()),
        }
    }

    fn to_attr(&self, spec: &Slot) -> Option<Attribute<'static>> {
        let name = spec.dialect.unwrap_or("arith.overflow");
        Some(Attribute::Extended { ext: Box::new(Extended { name: Str::from(name), body: Some(Str::from(self.body())), params: Vec::new() }), ty: None })
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        p.ws();
        if p.peek() == Some(b'#') {
            let a = p.attr()?;
            return Self::from_attribute(&a).map_or_else(|| p.err("不认识的溢出标志"), Ok);
        }
        let body = p.group_text()?;
        Self::from_body(body).map_or_else(|| p.err(format!("不认识的溢出标志 {body}")), Ok)
    }

    fn print(&self, _: &Slot) -> String {
        self.body()
    }

    fn present(&self, _: &Slot) -> bool {
        !self.is_empty()
    }

    fn absent(_: &Slot) -> Self {
        Self::NONE
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.ws();
        matches!(p.peek(), Some(b'<' | b'#'))
    }
}
