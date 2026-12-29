//! `#[mlir::op]` 生成的代码所用的运行时支持：属性字段的读写（[`PropValue`]）、枚举属性（[`Cases`]）、类型推导。
//!
//! 宏把每个属性字段的标记（`#[name = ..]`、`#[attr(dialect = .., default = .., int = ..)]`）编译进 op 的槽位表
//! （`Op::SLOTS`），读写时连同字段的值把那一项 [`Slot`] 交给 [`PropValue`]。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, Attribute, Extended, Interners, IntoStatic, Signedness, Slot, Str, Ty, Type};

use crate::{Cursor, ParseError};

/// 方言属性缺省值的 `<..>` 体：宏在编译期按同样规则拼好放进 `default_body`，这里只给手写的 `Slot` 兜底
fn dialect_body(ns: &str, d: &str) -> String {
    match ns.split_once('<') {
        Some((_, mnemonic)) => format!("<{mnemonic} {d}>"),
        None if d.starts_with('<') => String::from(d),
        None => format!("<{d}>"),
    }
}

/// 缺省值对应的属性
fn default_attr(itn: &Interners, spec: &Slot) -> Option<Attribute<'static>> {
    let d = spec.default?;
    // 最常见的 `false` / `true`（同 `Cursor` 读出的 `Attribute::Bool`）：不必每次现解析
    if spec.dialect.is_none() && spec.int.is_none() {
        match d {
            "false" => return Some(Attribute::Bool(false)),
            "true" => return Some(Attribute::Bool(true)),
            _ => {}
        }
    }
    // 完整写出的属性（`#gpu.select_object`、`false`）：既不是方言属性的 `<..>` 部分、也不是带整数类型的数字
    if d.starts_with('#') || (spec.dialect.is_none() && spec.int.is_none()) {
        return crate::text::parse_attr(itn, d).ok();
    }
    Some(match spec.dialect {
        // 方言枚举属性 `#gpu<mat_transpose_mode NON_TRANSPOSE>`（名字取 `<` 之前），`<none>`（`#arith.fastmath<none>`），
        // 或枚举的关键字 `PROPAGATE`（`#tosa.nan_mode<PROPAGATE>`）：体由宏预先拼好
        Some(ns) => {
            let name = ns.split_once('<').map_or(ns, |(n, _)| n);
            let body = match spec.default_body {
                Some(b) => Str::from(b),
                None => Str::from(dialect_body(ns, d)),
            };
            Attribute::Extended { ext: Box::new(Extended { name: Str::from(name), body: Some(body), params: Vec::new() }), ty: None }
        }
        None => {
            // 缺省值的写法：十进制 / `0x` 十六进制 / 负数 / `true` / `false`
            let (neg, digits) = d.strip_prefix('-').map_or((false, d), |x| (true, x));
            let v: i128 = match digits {
                "true" => 1,
                "false" => 0,
                _ => match digits.strip_prefix("0x") {
                    Some(h) => i128::from_str_radix(h, 16).unwrap_or_default(),
                    None => digits.parse().unwrap_or_default(),
                },
            };
            let v = if neg { -v } else { v };
            match spec.int_type() {
                Some(t) => Attribute::of_int(v, t),
                None => Attribute::bare_int(v as i64),
            }
        }
    })
}

/// `a` 是否就是缺省值对应的属性；方言属性不必现做一个来比（不分配），其余的说不准时为 `None`
fn is_default(a: &Attribute<'_>, spec: &Slot) -> Option<bool> {
    let Some(d) = spec.default else { return Some(false) };
    let Some(ns) = spec.dialect else {
        return match (d, spec.int) {
            ("false", None) => Some(*a == Attribute::Bool(false)),
            ("true", None) => Some(*a == Attribute::Bool(true)),
            _ => None,
        };
    };
    if d.starts_with('#') {
        return None;
    }
    let Attribute::Extended { ext, ty: None } = a else { return Some(false) };
    let name = ns.split_once('<').map_or(ns, |(n, _)| n);
    if *ext.name != *name || !ext.params.is_empty() {
        return Some(false);
    }
    let Some(body) = ext.body.as_deref() else { return Some(false) };
    // 同 `dialect_body`
    Some(match (spec.default_body, ns.split_once('<')) {
        (Some(b), _) => body == b,
        (None, Some((_, mnemonic))) => body.strip_prefix('<').and_then(|r| r.strip_suffix('>')).and_then(|r| r.strip_prefix(mnemonic)).and_then(|r| r.strip_prefix(' ')) == Some(d),
        (None, None) if d.starts_with('<') => body == d,
        (None, None) => body.strip_prefix('<').and_then(|r| r.strip_suffix('>')) == Some(d),
    })
}

/// 属性字段的值：从 `Operation` 读、写回、custom 形式的读与写、是否“出现”（可选组的锚点）
#[allow(clippy::result_unit_err)]
pub trait PropValue: Sized {
    /// 从 op 的属性读（`None`：op 没有这个属性）；值不合法时为 `Err`
    fn from_attr(itn: &Interners, a: Option<&Attribute<'_>>, spec: &Slot) -> Result<Self, ()>;

    /// 写回成属性；`None` 表示不写
    fn to_attr(&self, itn: &Interners, spec: &Slot) -> Option<Attribute<'static>>;

    /// 写回成驻留句柄（`Op::state` 走这里）：须与 `to_attr` 再驻留给出同一个句柄。缺省就是那样做；
    /// 每个 op 都写一次的类型另给不建临时属性的做法
    fn to_attr_id(&self, itn: &Interners, spec: &Slot) -> Option<Attr> {
        self.to_attr(itn, spec).map(|a| itn.legacy_attr_id(&a))
    }

    /// custom 形式读
    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError>;

    /// custom 形式写
    fn print(&self, itn: &Interners, spec: &Slot) -> String;

    /// 作为可选组锚点时是否出现
    fn present(&self, itn: &Interners, spec: &Slot) -> bool;

    /// 可选组缺席时的值
    fn absent(itn: &Interners, spec: &Slot) -> Self;

    /// custom 形式下当前位置是否像是这个属性（可选组的判断）
    fn ahead(p: &mut Cursor<'_, '_>, spec: &Slot) -> bool;
}

/// 整数数组 `[1, -2]` 读成 `array<iN: 1, -2>`（`el` 为 `i64` 等）
fn parse_dense(p: &mut Cursor<'_, '_>, el: &str) -> Result<Attribute<'static>, ParseError> {
    let width: u32 = el.strip_prefix('i').and_then(|w| w.parse().ok()).unwrap_or(64);
    p.expect("[")?;
    let values = p.list("]", |p| {
        let neg = p.eat("-");
        let n: u64 = p.number()?;
        Ok(if neg { (n as i64).wrapping_neg() } else { n as i64 })
    })?;
    Ok(Attribute::DenseArray { ty: Type::Integer { signedness: Signedness::Signless, width }, values: values.into() })
}

/// 方言属性在 custom 形式里只写 `<..>` 的部分；完整写法 `#ns<..>` 也接受。
/// 方言枚举属性（`ns = "gpu<all_reduce_op"`，即 `#gpu<all_reduce_op add>`）只写取值的关键字（`add`）。
fn parse_dialect_attr(p: &mut Cursor<'_, '_>, ns: &str) -> Result<Attribute<'static>, ParseError> {
    p.ws();
    if p.peek() == Some(b'#') {
        return Ok(p.attr()?.into_static());
    }
    if let Some((name, mnemonic)) = ns.split_once('<') {
        // 位枚举写成 `a|b`
        let mut word = String::from(p.ident()?);
        while p.eat("|") {
            word.push('|');
            word.push_str(p.ident()?);
        }
        // 参数带关键字的写成 `键 = 值`（如 xevm 的 `src_etype = f16`）
        if p.eat("=") {
            word.push_str(" = ");
            word.push_str(p.ident()?);
        }
        return Ok(Attribute::Extended { ext: Box::new(Extended { name: Str::from(String::from(name)), body: Some(Str::from(format!("<{mnemonic} {word}>"))), params: Vec::new() }), ty: None });
    }
    let body = p.group_text()?;
    let body = crate::text::fastmath_body(ns, body).unwrap_or_else(|| String::from(body));
    Ok(Attribute::Extended { ext: Box::new(Extended { name: Str::from(String::from(ns)), body: Some(Str::from(body)), params: Vec::new() }), ty: None })
}

fn print_dialect_attr(a: &Attribute<'_>, ns: &str) -> String {
    if let Some((name, mnemonic)) = ns.split_once('<')
        && let Attribute::Extended { ext, ty: None } = a
        && &*ext.name == name
        && let Some(word) = ext.body.as_deref().and_then(|b| b.strip_prefix('<')?.strip_prefix(mnemonic)?.strip_prefix(' ')?.strip_suffix('>'))
    {
        return String::from(word);
    }
    match a {
        Attribute::Extended { ext, ty: None } if &*ext.name == ns => match ext.body.as_deref() {
            // `#ns<..>`：别名优先，取不到别名时才去前缀
            Some(b) if b.starts_with('<') => crate::Printer::stripped(&format!("{a}")),
            b => b.map_or_else(String::new, String::from),
        },
        a => format!("{a}"),
    }
}

impl PropValue for Attribute<'static> {
    fn from_attr(itn: &Interners, a: Option<&Attribute<'_>>, spec: &Slot) -> Result<Self, ()> {
        match a {
            Some(a) => Ok(a.clone().into_static()),
            None => default_attr(itn, spec).ok_or(()),
        }
    }

    fn to_attr(&self, _: &Interners, _: &Slot) -> Option<Attribute<'static>> {
        Some(self.clone())
    }

    fn to_attr_id(&self, itn: &Interners, _: &Slot) -> Option<Attr> {
        Some(itn.legacy_attr_id(self))
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
        if let Some(el) = spec.dense {
            return parse_dense(p, el);
        }
        if spec.symbol {
            p.ws();
            let name = p.symbol_name()?;
            return Ok(Attribute::Str { lit: Str::from(String::from(name)), ty: None });
        }
        match spec.dialect {
            Some(ns) => parse_dialect_attr(p, ns),
            None => {
                // 带整数类型的属性（`#[attr(int = "i32")]`）：custom 形式只写数字
                Ok(match spec.int_type() {
                    Some(t) => p.int_attr(t)?,
                    None => p.attr()?,
                }
                .into_static())
            }
        }
    }

    fn print(&self, _: &Interners, spec: &Slot) -> String {
        if spec.dense.is_some()
            && let Attribute::DenseArray { values, .. } = self
        {
            return format!("[{}]", values.iter().map(|v| format!("{v}")).collect::<Vec<_>>().join(", "));
        }
        if spec.symbol
            && let Attribute::Str { lit, .. } = self
        {
            return crate::Printer::symbol_text(lit);
        }
        match (spec.dialect, self) {
            (Some(ns), _) => print_dialect_attr(self, ns),
            (None, Attribute::Int { ty: Some(t), .. }) if spec.int_type().as_ref() == Some(t) => format!("{}", mlircontext::Untyped(self)),
            (None, _) => format!("{self}"),
        }
    }

    fn present(&self, itn: &Interners, spec: &Slot) -> bool {
        default_attr(itn, spec).as_ref() != Some(self)
    }

    fn absent(itn: &Interners, spec: &Slot) -> Self {
        default_attr(itn, spec).unwrap_or(Attribute::Unit)
    }

    fn ahead(p: &mut Cursor<'_, '_>, spec: &Slot) -> bool {
        p.ws();
        if spec.dense.is_some() {
            return p.peek() == Some(b'[');
        }
        match spec.dialect {
            Some(ns) if ns.contains('<') => p.peek().is_some_and(|c| c.is_ascii_alphabetic() || c == b'#'),
            Some(_) => matches!(p.peek(), Some(b'<' | b'#')),
            // 属性的开头（MLIR 的 `parseOptionalAttribute`）：不把 region 的 `{`、`attributes` 之类的关键字当成属性
            None => match p.peek() {
                Some(b'[' | b'#' | b'"' | b'@' | b'!' | b'-' | b'+' | b'0'..=b'9') => true,
                Some(c) if c.is_ascii_alphabetic() => {
                    let at = p.pos();
                    let w = p.ident().unwrap_or("");
                    p.seek(at);
                    matches!(w, "true" | "false" | "unit" | "dense" | "dense_resource" | "sparse" | "opaque" | "array" | "affine_map" | "affine_set" | "strided" | "distinct" | "loc")
                }
                _ => false,
            },
        }
    }
}

impl PropValue for Option<Attribute<'static>> {
    fn from_attr(itn: &Interners, a: Option<&Attribute<'_>>, spec: &Slot) -> Result<Self, ()> {
        // 等于默认值时直接用现做的默认值（字符串是静态的），不把借自 IR 的字符串逐个复制成静态的
        Ok(match a {
            None => default_attr(itn, spec),
            Some(a) => match is_default(a, spec) {
                Some(true) => default_attr(itn, spec),
                Some(false) => Some(a.clone().into_static()),
                None => {
                    let d = default_attr(itn, spec);
                    if d.as_ref() == Some(a) { d } else { Some(a.clone().into_static()) }
                }
            },
        })
    }

    fn to_attr(&self, itn: &Interners, spec: &Slot) -> Option<Attribute<'static>> {
        self.clone().or_else(|| default_attr(itn, spec))
    }

    fn to_attr_id(&self, itn: &Interners, spec: &Slot) -> Option<Attr> {
        match self {
            Some(a) => Some(itn.legacy_attr_id(a)),
            None => default_attr(itn, spec).map(|a| itn.legacy_attr_id(&a)),
        }
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
        <Attribute<'static> as PropValue>::parse(p, spec).map(Some)
    }

    fn print(&self, itn: &Interners, spec: &Slot) -> String {
        self.as_ref().map_or_else(String::new, |a| <Attribute<'static> as PropValue>::print(a, itn, spec))
    }

    fn present(&self, itn: &Interners, spec: &Slot) -> bool {
        self.as_ref().is_some_and(|a| default_attr(itn, spec).as_ref() != Some(a))
    }

    fn absent(itn: &Interners, spec: &Slot) -> Self {
        default_attr(itn, spec)
    }

    fn ahead(p: &mut Cursor<'_, '_>, spec: &Slot) -> bool {
        <Attribute<'static> as PropValue>::ahead(p, spec)
    }
}

/// 字符串属性：custom 形式写 `"text"`（存的是源码写法；打印时同字符串属性规整转义，如换行写成 `\0A`）
impl PropValue for String {
    fn from_attr(_: &Interners, a: Option<&Attribute<'_>>, _: &Slot) -> Result<Self, ()> {
        match a {
            Some(Attribute::Str { lit, .. }) => Ok(String::from(&**lit)),
            _ => Err(()),
        }
    }

    fn to_attr(&self, _: &Interners, _: &Slot) -> Option<Attribute<'static>> {
        Some(Attribute::Str { lit: Str::from(self.clone()), ty: None })
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        p.string().map(String::from)
    }

    fn print(&self, _: &Interners, _: &Slot) -> String {
        format!("{}", Attribute::Str { lit: Str::from(self.as_str()), ty: None })
    }

    fn present(&self, _: &Interners, _: &Slot) -> bool {
        true
    }

    fn absent(_: &Interners, _: &Slot) -> Self {
        String::new()
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.ws();
        p.peek() == Some(b'"')
    }
}

impl PropValue for Option<String> {
    fn from_attr(itn: &Interners, a: Option<&Attribute<'_>>, spec: &Slot) -> Result<Self, ()> {
        match a {
            None => Ok(None),
            a => <String as PropValue>::from_attr(itn, a, spec).map(Some),
        }
    }

    fn to_attr(&self, itn: &Interners, spec: &Slot) -> Option<Attribute<'static>> {
        self.as_ref().and_then(|s| s.to_attr(itn, spec))
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
        <String as PropValue>::parse(p, spec).map(Some)
    }

    fn print(&self, itn: &Interners, spec: &Slot) -> String {
        self.as_ref().map_or_else(String::new, |s| s.print(itn, spec))
    }

    fn present(&self, _: &Interners, _: &Slot) -> bool {
        self.is_some()
    }

    fn absent(_: &Interners, _: &Slot) -> Self {
        None
    }

    fn ahead(p: &mut Cursor<'_, '_>, spec: &Slot) -> bool {
        <String as PropValue>::ahead(p, spec)
    }
}

/// 类型属性（`function_type = (i32) -> i32`）
impl PropValue for Ty {
    fn from_attr(itn: &Interners, a: Option<&Attribute<'_>>, _: &Slot) -> Result<Self, ()> {
        match a {
            Some(Attribute::Type(t)) => Ok(itn.legacy_ty(t)),
            _ => Err(()),
        }
    }

    fn to_attr(&self, itn: &Interners, _: &Slot) -> Option<Attribute<'static>> {
        Some(Attribute::Type(itn.legacy_type(*self).clone()))
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        p.ty()
    }

    fn print(&self, itn: &Interners, _: &Slot) -> String {
        crate::Printer::type_text(itn, *self)
    }

    fn present(&self, _: &Interners, _: &Slot) -> bool {
        true
    }

    fn absent(_: &Interners, _: &Slot) -> Self {
        Ty::NONE
    }

    fn ahead(_: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        true
    }
}

/// unit 属性：出现即为真
/// unit 属性：为真时为 `unit`，为假时不写。`#[attr(default = "false")]` 时是 MLIR 的 `UnitProp`：
/// 为假时也写出 `= false`
impl PropValue for bool {
    fn from_attr(_: &Interners, a: Option<&Attribute<'_>>, _: &Slot) -> Result<Self, ()> {
        match a {
            None | Some(Attribute::Bool(false)) => Ok(false),
            Some(Attribute::Unit | Attribute::Bool(true)) => Ok(true),
            Some(_) => Err(()),
        }
    }

    fn to_attr(&self, _: &Interners, spec: &Slot) -> Option<Attribute<'static>> {
        match (*self, spec.default) {
            (true, _) => Some(Attribute::Unit),
            (false, Some("false")) => Some(Attribute::Bool(false)),
            (false, _) => None,
        }
    }

    fn parse(_: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        Ok(true)
    }

    fn print(&self, _: &Interners, _: &Slot) -> String {
        String::new()
    }

    fn present(&self, _: &Interners, _: &Slot) -> bool {
        *self
    }

    fn absent(_: &Interners, _: &Slot) -> Self {
        false
    }

    fn ahead(_: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        false
    }
}

/// 枚举属性：custom 形式写关键字，通用格式写整数（`2 : i64`），
/// 或方言枚举属性（`#[attr(dialect = "index<cmp_predicate")]`：`#index<cmp_predicate slt>`）。`#[derive(mlir::Cases)]` 生成。
pub trait Cases: Copy + Sized {
    /// 每个取值的关键字与整数
    const CASES: &'static [(&'static str, i64)];
    /// 作属性时是方言枚举属性（`#[cases(dialect = "tosa.nan_mode")]`）；字段上的 `dialect` 优先
    const DIALECT: Option<&'static str> = None;
    /// 作属性时的整数类型（`#[cases(int = "i32")]`）；字段上的 `int` 优先
    const INT: Option<&'static str> = None;

    fn index(self) -> i64;

    fn from_index(i: i64) -> Option<Self>;

    fn word(self) -> &'static str {
        let i = self.index();
        Self::CASES.iter().find(|(_, v)| *v == i).map_or("", |(w, _)| w)
    }

    fn from_word(w: &str) -> Option<Self> {
        Self::CASES.iter().find(|(k, _)| *k == w).and_then(|(_, v)| Self::from_index(*v))
    }
}

/// 方言枚举属性的属性名与它 `<..>` 里关键字前的助记符：
/// `dialect = "index<cmp_predicate"` 得 `("index", "cmp_predicate ")`（`#index<cmp_predicate slt>`），
/// `dialect = "tosa.nan_mode"` 得 `("tosa.nan_mode", "")`（`#tosa.nan_mode<PROPAGATE>`）
fn enum_dialect<E: Cases>(spec: &Slot) -> Option<(&'static str, String)> {
    let d = spec.dialect.or(E::DIALECT)?;
    Some(match d.split_once('<') {
        Some((ns, mn)) => (ns, format!("{mn} ")),
        None => (d, String::new()),
    })
}

/// 读枚举：方言枚举属性取关键字，否则取整数
fn enum_of<E: Cases>(a: &Attribute<'_>, spec: &Slot) -> Option<E> {
    match (enum_dialect::<E>(spec), a) {
        (Some((ns, mn)), Attribute::Extended { ext, ty: None }) if &*ext.name == ns => {
            let w = ext.body.as_deref()?.strip_prefix('<')?.strip_suffix('>')?.strip_prefix(mn.as_str())?.trim();
            E::from_word(w)
        }
        (Some(_), _) => None,
        (None, a) => a.as_i64().and_then(E::from_index),
    }
}

fn enum_attr<E: Cases>(e: E, spec: &Slot) -> Attribute<'static> {
    if let Some((ns, mn)) = enum_dialect::<E>(spec) {
        let body = Some(Str::from(format!("<{mn}{}>", e.word())));
        return Attribute::Extended { ext: Box::new(Extended { name: Str::from(ns), body, params: Vec::new() }), ty: None };
    }
    let ty = spec.int.or(E::INT).and_then(Slot::int_type_of).unwrap_or(Type::Integer { signedness: Signedness::Signless, width: 64 });
    Attribute::of_int(e.index() as i128, ty)
}

/// 关键字的写法：不是合法标识符（`vector-transfer`）时加引号（MLIR 的 `printKeywordOrString`）
fn show_word(w: &str) -> String {
    let bare = w.bytes().next().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') && w.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'.'));
    if bare { String::from(w) } else { format!("\"{w}\"") }
}

fn parse_word<E: Cases>(p: &mut Cursor<'_, '_>) -> Result<E, ParseError> {
    p.ws();
    if p.peek() == Some(b'"') {
        let w = p.string()?;
        return E::from_word(w).ok_or_else(|| ParseError::new(0, format!("`{w}` is not a case")));
    }
    let w = p.ident()?;
    E::from_word(w).map_or_else(|| p.err(format!("`{w}` is not a case")), Ok)
}

fn word_ahead<E: Cases>(p: &mut Cursor<'_, '_>) -> bool {
    let at = p.pos();
    p.ws();
    let w = if p.peek() == Some(b'"') { p.string() } else { p.ident() };
    let hit = w.is_ok_and(|w| E::from_word(w).is_some());
    p.seek(at);
    hit
}

impl<E: Cases + Default> PropValue for E {
    /// 没有这个属性时取缺省值（`#[attr(default = "PROPAGATE")]`，MLIR 的 `DefaultValuedAttr`）
    fn from_attr(_: &Interners, a: Option<&Attribute<'_>>, spec: &Slot) -> Result<Self, ()> {
        match a {
            Some(a) => enum_of(a, spec).ok_or(()),
            None => spec.default.and_then(E::from_word).ok_or(()),
        }
    }

    fn to_attr(&self, _: &Interners, spec: &Slot) -> Option<Attribute<'static>> {
        Some(enum_attr(*self, spec))
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        parse_word(p)
    }

    fn print(&self, _: &Interners, _: &Slot) -> String {
        show_word(self.word())
    }

    /// 有缺省值时，等于缺省值不算出现（MLIR 的 `genNonDefaultValueCheck`）
    fn present(&self, _: &Interners, spec: &Slot) -> bool {
        spec.default.and_then(E::from_word).is_none_or(|d| d.index() != self.index())
    }

    fn absent(_: &Interners, spec: &Slot) -> Self {
        spec.default.and_then(E::from_word).unwrap_or_default()
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        word_ahead::<E>(p)
    }
}

impl<E: Cases> PropValue for Option<E> {
    fn from_attr(_: &Interners, a: Option<&Attribute<'_>>, spec: &Slot) -> Result<Self, ()> {
        match a {
            None => Ok(None),
            Some(a) => enum_of(a, spec).map(Some).ok_or(()),
        }
    }

    fn to_attr(&self, _: &Interners, spec: &Slot) -> Option<Attribute<'static>> {
        self.map(|e| enum_attr(e, spec))
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        parse_word(p).map(Some)
    }

    fn print(&self, _: &Interners, _: &Slot) -> String {
        self.map_or_else(String::new, |e| show_word(e.word()))
    }

    fn present(&self, _: &Interners, _: &Slot) -> bool {
        self.is_some()
    }

    fn absent(_: &Interners, _: &Slot) -> Self {
        None
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        word_ahead::<E>(p)
    }
}

/// MLIR 的 `ShapedType::kDynamic`：静态数组里表示“这一项是动态值”
const DYNAMIC: i64 = i64::MIN;

impl<'a> Cursor<'_, 'a> {
    /// 固定类型（`#[dtype(is = "..")]` 的文字）读成类型；读不出时为 `none`
    pub fn fixed_type(itn: &Interners, text: &str) -> Ty {
        crate::text::parse_type(itn, text).unwrap_or(Ty::NONE)
    }

    /// 读一个符号（`@name` 或 `@"name"`），得名字本身：去掉引号，转义保持原样
    pub fn symbol_name(&mut self) -> Result<&'a str, ParseError> {
        let raw = self.symbol()?;
        Ok(raw.strip_prefix('"').and_then(|r| r.strip_suffix('"')).unwrap_or(raw))
    }

    /// `index_list`：`[%a, 4, %b]`（括号为 `open` / `close`，如 `scf.forall` 的 `(%a, 4)`）读成动态值与静态数组
    /// （动态处为 `i64::MIN`）；动态值的类型由格式的类型变量给出
    pub fn index_list(&mut self, ssa: &mut crate::SsaCfg<'a>, open: &str, close: &str) -> Result<(Vec<mlircontext::ValueId>, Attribute<'static>), ParseError> {
        let mut dynamic = Vec::new();
        self.expect(open)?;
        let values = self.list(close, |p| {
            p.ws();
            if p.peek() == Some(b'%') {
                dynamic.push(p.value(ssa)?);
                return Ok(DYNAMIC);
            }
            let neg = p.eat("-");
            let n: u64 = p.number()?;
            Ok(if neg { (n as i64).wrapping_neg() } else { n as i64 })
        })?;
        Ok((dynamic, Attribute::DenseArray { ty: Type::Integer { signedness: Signedness::Signless, width: 64 }, values: values.into() }))
    }
}

impl crate::Printer<'_> {
    /// 符号名在文本里的写法：合法标识符写 `@name`，否则写 `@"name"`（MLIR 的 `isBareIdentifier`）
    pub fn symbol_text(name: &str) -> String {
        let mut cs = name.chars();
        let bare = cs.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && cs.all(|c| c.is_ascii_alphanumeric() || "_$.".contains(c));
        if bare { format!("@{name}") } else { format!("@\"{name}\"") }
    }

    /// `index_list` 的打印（括号为 `open` / `close`）：静态数组的 `i64::MIN` 处依次写动态值
    pub fn index_list(&self, dynamic: &[mlircontext::ValueId], statics: &Attribute<'_>, open: &str, close: &str) -> String {
        let Attribute::DenseArray { values, .. } = statics else { return format!("{open}{close}") };
        let mut d = dynamic.iter();
        let parts: Vec<String> = values
            .iter()
            .map(|&v| match v {
                DYNAMIC => d.next().map_or_else(|| String::from("?"), |x| self.value(*x)),
                v => format!("{v}"),
            })
            .collect();
        format!("{open}{}{close}", parts.join(", "))
    }
}

// 位标志属性：`#arith.overflow<..>` / `#llvm.overflow<..>`（整数溢出标志）。
//
// op 结构体里存成 [`OverflowFlags`]（可复制、不分配）：从 `Operation` 转换成结构体时只读属性体里的几个词，
// 写回成属性时才做出 `Attribute`。方言名取自字段的 `#[attr(dialect = ..)]`。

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

    /// 属性体：`<nsw, nuw>`，没有标志时 `<none>`。只有四种，都是静态的字符串：写回属性时不分配
    /// （编译速度：op 结构体每次写回 IR 都要做一个这样的属性，原来现拼 `String`）
    const fn body_str(self) -> &'static str {
        match self.0 & 3 {
            0 => "<none>",
            1 => "<nsw>",
            2 => "<nuw>",
            _ => "<nsw, nuw>",
        }
    }

    /// 同 [`Self::body_str`]，要 `String` 的地方用
    fn body(self) -> String {
        String::from(self.body_str())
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
            Attribute::Int { .. } => a.as_i64().and_then(|v| u8::try_from(v).ok()).filter(|b| *b < 1 << Self::WORDS.len()).map(Self),
            _ => None,
        }
    }
}

impl PropValue for OverflowFlags {
    fn from_attr(_: &Interners, a: Option<&Attribute<'_>>, _: &Slot) -> Result<Self, ()> {
        match a {
            None => Ok(Self::NONE),
            Some(a) => Self::from_attribute(a).ok_or(()),
        }
    }

    fn to_attr(&self, _: &Interners, spec: &Slot) -> Option<Attribute<'static>> {
        let name = spec.dialect.unwrap_or("arith.overflow");
        Some(Attribute::Extended { ext: Box::new(Extended { name: Str::from(name), body: Some(Str::from(self.body_str())), params: Vec::new() }), ty: None })
    }

    fn to_attr_id(&self, itn: &Interners, spec: &Slot) -> Option<Attr> {
        Some(itn.ext_attr_id(spec.dialect.unwrap_or("arith.overflow"), self.body_str()))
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

    fn print(&self, _: &Interners, _: &Slot) -> String {
        self.body()
    }

    fn present(&self, _: &Interners, _: &Slot) -> bool {
        !self.is_empty()
    }

    fn absent(_: &Interners, _: &Slot) -> Self {
        Self::NONE
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.ws();
        matches!(p.peek(), Some(b'<' | b'#'))
    }
}
