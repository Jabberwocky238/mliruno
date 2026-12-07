//! `#[mlir::op]` 生成的代码所用的运行时支持：属性字段的读写（[`PropValue`]）、枚举属性（[`Cases`]）、类型推导。
//!
//! 宏把每个属性字段的标记（`#[name = ..]`、`#[attr(dialect = .., default = .., int = ..)]`）编译成一个 [`PropSpec`] 常量，
//! 读写时连同字段的值一起交给 [`PropValue`]。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Extended, IntoStatic, Signedness, Str, Type};

use crate::{Cursor, ParseError};

/// 一个属性字段的静态描述
#[derive(Debug, Clone, Copy)]
pub struct PropSpec {
    /// 属性名（通用格式里的名字）
    pub name: &'static str,
    /// 方言属性（`arith.fastmath`）：custom 形式只写 `<..>` 部分
    pub dialect: Option<&'static str>,
    /// 缺省值：方言属性写 `<..>` 部分（枚举可只写关键字），整数写数字
    pub default: Option<&'static str>,
    /// 方言属性缺省值的完整 `<..>` 体（宏按 `dialect` 与 `default` 预先拼好）
    pub default_body: Option<&'static str>,
    /// 枚举 / 整数属性在通用格式里的整数类型（`i32`、`i64`）
    pub int: Option<&'static str>,
    /// 符号名：custom 形式写 `@name`，通用格式里是字符串
    pub symbol: bool,
    /// 格式里它后面紧跟 `:`：读时不读属性自带的 `: type`（那个 `:` 属于格式）
    pub bare: bool,
    /// 整数数组属性（`dense = "i64"`）：custom 形式写 `[1, 0]`，通用格式是 `array<i64: 1, 0>`
    pub dense: Option<&'static str>,
}

/// 方言属性缺省值的 `<..>` 体：宏在编译期按同样规则拼好放进 `default_body`，这里只给手写的 `PropSpec` 兜底
fn dialect_body(ns: &str, d: &str) -> String {
    match ns.split_once('<') {
        Some((_, mnemonic)) => format!("<{mnemonic} {d}>"),
        None if d.starts_with('<') => String::from(d),
        None => format!("<{d}>"),
    }
}

impl PropSpec {
    /// 缺省值对应的属性
    pub fn default_attr(&self) -> Option<Attribute<'static>> {
        let d = self.default?;
        // 完整写出的属性（`#gpu.select_object`、`false`）：既不是方言属性的 `<..>` 部分、也不是带整数类型的数字
        if d.starts_with('#') || (self.dialect.is_none() && self.int.is_none()) {
            return crate::text::parse_attr(d).ok();
        }
        Some(match self.dialect {
            // 方言枚举属性 `#gpu<mat_transpose_mode NON_TRANSPOSE>`（名字取 `<` 之前），`<none>`（`#arith.fastmath<none>`），
            // 或枚举的关键字 `PROPAGATE`（`#tosa.nan_mode<PROPAGATE>`）：体由宏预先拼好
            Some(ns) => {
                let name = ns.split_once('<').map_or(ns, |(n, _)| n);
                let body = match self.default_body {
                    Some(b) => Str::from(b),
                    None => Str::from(dialect_body(ns, d)),
                };
                Attribute::Extended { ext: Box::new(Extended { name: Str::from(name), body: Some(body), params: Vec::new() }), ty: None }
            }
            None => Attribute::Int { lit: Str::from(d), ty: self.int_type() },
        })
    }

    fn int_type(&self) -> Option<Type<'static>> {
        Self::int_type_of(self.int?)
    }

    /// `i32`、`ui8`、`index` 等写法对应的类型
    pub(crate) fn int_type_of(t: &str) -> Option<Type<'static>> {
        if t == "index" {
            return Some(Type::Index);
        }
        let (signedness, w) = if let Some(w) = t.strip_prefix("ui") {
            (Signedness::Unsigned, w)
        } else if let Some(w) = t.strip_prefix("si") {
            (Signedness::Signed, w)
        } else {
            (Signedness::Signless, t.strip_prefix('i')?)
        };
        Some(Type::Integer { signedness, width: w.parse().ok()? })
    }
}

/// 属性字段的值：从 `Operation` 读、写回、custom 形式的读与写、是否“出现”（可选组的锚点）
#[allow(clippy::result_unit_err)]
pub trait PropValue: Sized {
    /// 从 op 的属性读（`None`：op 没有这个属性）；值不合法时为 `Err`
    fn from_attr(a: Option<&Attribute<'_>>, spec: &PropSpec) -> Result<Self, ()>;

    /// 写回成属性；`None` 表示不写
    fn to_attr(&self, spec: &PropSpec) -> Option<Attribute<'static>>;

    /// custom 形式读
    fn parse(p: &mut Cursor<'_, '_>, spec: &PropSpec) -> Result<Self, ParseError>;

    /// custom 形式写
    fn print(&self, spec: &PropSpec) -> String;

    /// 作为可选组锚点时是否出现
    fn present(&self, spec: &PropSpec) -> bool;

    /// 可选组缺席时的值
    fn absent(spec: &PropSpec) -> Self;

    /// custom 形式下当前位置是否像是这个属性（可选组的判断）
    fn ahead(p: &mut Cursor<'_, '_>, spec: &PropSpec) -> bool;
}

/// 整数数组 `[1, -2]` 读成 `array<iN: 1, -2>`（`el` 为 `i64` 等）
fn parse_dense(p: &mut Cursor<'_, '_>, el: &str) -> Result<Attribute<'static>, ParseError> {
    let width: u32 = el.strip_prefix('i').and_then(|w| w.parse().ok()).unwrap_or(64);
    p.expect("[")?;
    let values = p.list("]", |p| {
        let neg = p.eat("-");
        let n: u64 = p.number()?;
        Ok(Str::from(if neg { format!("-{n}") } else { format!("{n}") }))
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
        let word = p.ident()?;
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
        Attribute::Extended { ext, ty: None } if &*ext.name == ns => ext.body.as_deref().map_or_else(String::new, String::from),
        a => format!("{a}"),
    }
}

impl PropValue for Attribute<'static> {
    fn from_attr(a: Option<&Attribute<'_>>, spec: &PropSpec) -> Result<Self, ()> {
        match a {
            Some(a) => Ok(a.clone().into_static()),
            None => spec.default_attr().ok_or(()),
        }
    }

    fn to_attr(&self, _: &PropSpec) -> Option<Attribute<'static>> {
        Some(self.clone())
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &PropSpec) -> Result<Self, ParseError> {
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
                    Some(t) => p.int_attr(t, spec.bare)?,
                    None if spec.bare => p.attr_bare()?,
                    None => p.attr()?,
                }
                .into_static())
            }
        }
    }

    fn print(&self, spec: &PropSpec) -> String {
        if spec.dense.is_some()
            && let Attribute::DenseArray { values, .. } = self
        {
            return format!("[{}]", values.iter().map(|v| String::from(&**v)).collect::<Vec<_>>().join(", "));
        }
        if spec.symbol
            && let Attribute::Str { lit, .. } = self
        {
            return crate::Printer::symbol_text(lit);
        }
        match (spec.dialect, self) {
            (Some(ns), _) => print_dialect_attr(self, ns),
            (None, Attribute::Int { lit, ty: Some(t) }) if spec.int_type().as_ref() == Some(t) => String::from(&**lit),
            (None, _) => format!("{self}"),
        }
    }

    fn present(&self, spec: &PropSpec) -> bool {
        spec.default_attr().as_ref() != Some(self)
    }

    fn absent(spec: &PropSpec) -> Self {
        spec.default_attr().unwrap_or(Attribute::Unit)
    }

    fn ahead(p: &mut Cursor<'_, '_>, spec: &PropSpec) -> bool {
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
    fn from_attr(a: Option<&Attribute<'_>>, spec: &PropSpec) -> Result<Self, ()> {
        Ok(a.map(|a| a.clone().into_static()).or_else(|| spec.default_attr()))
    }

    fn to_attr(&self, spec: &PropSpec) -> Option<Attribute<'static>> {
        self.clone().or_else(|| spec.default_attr())
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &PropSpec) -> Result<Self, ParseError> {
        <Attribute<'static> as PropValue>::parse(p, spec).map(Some)
    }

    fn print(&self, spec: &PropSpec) -> String {
        self.as_ref().map_or_else(String::new, |a| <Attribute<'static> as PropValue>::print(a, spec))
    }

    fn present(&self, spec: &PropSpec) -> bool {
        self.as_ref().is_some_and(|a| spec.default_attr().as_ref() != Some(a))
    }

    fn absent(spec: &PropSpec) -> Self {
        spec.default_attr()
    }

    fn ahead(p: &mut Cursor<'_, '_>, spec: &PropSpec) -> bool {
        <Attribute<'static> as PropValue>::ahead(p, spec)
    }
}

/// 字符串属性：custom 形式写 `"text"`（内容保持转义原样）
impl PropValue for String {
    fn from_attr(a: Option<&Attribute<'_>>, _: &PropSpec) -> Result<Self, ()> {
        match a {
            Some(Attribute::Str { lit, .. }) => Ok(String::from(&**lit)),
            _ => Err(()),
        }
    }

    fn to_attr(&self, _: &PropSpec) -> Option<Attribute<'static>> {
        Some(Attribute::Str { lit: Str::from(self.clone()), ty: None })
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &PropSpec) -> Result<Self, ParseError> {
        p.string().map(String::from)
    }

    fn print(&self, _: &PropSpec) -> String {
        format!("\"{self}\"")
    }

    fn present(&self, _: &PropSpec) -> bool {
        true
    }

    fn absent(_: &PropSpec) -> Self {
        String::new()
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &PropSpec) -> bool {
        p.ws();
        p.peek() == Some(b'"')
    }
}

impl PropValue for Option<String> {
    fn from_attr(a: Option<&Attribute<'_>>, spec: &PropSpec) -> Result<Self, ()> {
        match a {
            None => Ok(None),
            a => <String as PropValue>::from_attr(a, spec).map(Some),
        }
    }

    fn to_attr(&self, spec: &PropSpec) -> Option<Attribute<'static>> {
        self.as_ref().and_then(|s| s.to_attr(spec))
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &PropSpec) -> Result<Self, ParseError> {
        <String as PropValue>::parse(p, spec).map(Some)
    }

    fn print(&self, spec: &PropSpec) -> String {
        self.as_ref().map_or_else(String::new, |s| s.print(spec))
    }

    fn present(&self, _: &PropSpec) -> bool {
        self.is_some()
    }

    fn absent(_: &PropSpec) -> Self {
        None
    }

    fn ahead(p: &mut Cursor<'_, '_>, spec: &PropSpec) -> bool {
        <String as PropValue>::ahead(p, spec)
    }
}

/// 类型属性（`function_type = (i32) -> i32`）
impl PropValue for Type<'static> {
    fn from_attr(a: Option<&Attribute<'_>>, _: &PropSpec) -> Result<Self, ()> {
        match a {
            Some(Attribute::Type(t)) => Ok(t.clone().into_static()),
            _ => Err(()),
        }
    }

    fn to_attr(&self, _: &PropSpec) -> Option<Attribute<'static>> {
        Some(Attribute::Type(self.clone()))
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &PropSpec) -> Result<Self, ParseError> {
        Ok(p.ty()?.into_static())
    }

    fn print(&self, _: &PropSpec) -> String {
        format!("{self}")
    }

    fn present(&self, _: &PropSpec) -> bool {
        true
    }

    fn absent(_: &PropSpec) -> Self {
        Type::NoneType
    }

    fn ahead(_: &mut Cursor<'_, '_>, _: &PropSpec) -> bool {
        true
    }
}

/// unit 属性：出现即为真
/// unit 属性：为真时为 `unit`，为假时不写。`#[attr(default = "false")]` 时是 MLIR 的 `UnitProp`：
/// 为假时也写出 `= false`
impl PropValue for bool {
    fn from_attr(a: Option<&Attribute<'_>>, _: &PropSpec) -> Result<Self, ()> {
        match a {
            None | Some(Attribute::Bool(false)) => Ok(false),
            Some(Attribute::Unit | Attribute::Bool(true)) => Ok(true),
            Some(_) => Err(()),
        }
    }

    fn to_attr(&self, spec: &PropSpec) -> Option<Attribute<'static>> {
        match (*self, spec.default) {
            (true, _) => Some(Attribute::Unit),
            (false, Some("false")) => Some(Attribute::Bool(false)),
            (false, _) => None,
        }
    }

    fn parse(_: &mut Cursor<'_, '_>, _: &PropSpec) -> Result<Self, ParseError> {
        Ok(true)
    }

    fn print(&self, _: &PropSpec) -> String {
        String::new()
    }

    fn present(&self, _: &PropSpec) -> bool {
        *self
    }

    fn absent(_: &PropSpec) -> Self {
        false
    }

    fn ahead(_: &mut Cursor<'_, '_>, _: &PropSpec) -> bool {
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

fn int_of(a: &Attribute<'_>) -> Option<i64> {
    match a {
        Attribute::Int { lit, .. } => lit.trim().parse().ok(),
        _ => None,
    }
}

/// 方言枚举属性的属性名与它 `<..>` 里关键字前的助记符：
/// `dialect = "index<cmp_predicate"` 得 `("index", "cmp_predicate ")`（`#index<cmp_predicate slt>`），
/// `dialect = "tosa.nan_mode"` 得 `("tosa.nan_mode", "")`（`#tosa.nan_mode<PROPAGATE>`）
fn enum_dialect<E: Cases>(spec: &PropSpec) -> Option<(&'static str, String)> {
    let d = spec.dialect.or(E::DIALECT)?;
    Some(match d.split_once('<') {
        Some((ns, mn)) => (ns, format!("{mn} ")),
        None => (d, String::new()),
    })
}

/// 读枚举：方言枚举属性取关键字，否则取整数
fn enum_of<E: Cases>(a: &Attribute<'_>, spec: &PropSpec) -> Option<E> {
    match (enum_dialect::<E>(spec), a) {
        (Some((ns, mn)), Attribute::Extended { ext, ty: None }) if &*ext.name == ns => {
            let w = ext.body.as_deref()?.strip_prefix('<')?.strip_suffix('>')?.strip_prefix(mn.as_str())?.trim();
            E::from_word(w)
        }
        (Some(_), _) => None,
        (None, a) => int_of(a).and_then(E::from_index),
    }
}

fn enum_attr<E: Cases>(e: E, spec: &PropSpec) -> Attribute<'static> {
    if let Some((ns, mn)) = enum_dialect::<E>(spec) {
        let body = Some(Str::from(format!("<{mn}{}>", e.word())));
        return Attribute::Extended { ext: Box::new(Extended { name: Str::from(ns), body, params: Vec::new() }), ty: None };
    }
    let ty = spec.int.or(E::INT).and_then(PropSpec::int_type_of).or(Some(Type::Integer { signedness: Signedness::Signless, width: 64 }));
    Attribute::Int { lit: Str::from(format!("{}", e.index())), ty }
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
    fn from_attr(a: Option<&Attribute<'_>>, spec: &PropSpec) -> Result<Self, ()> {
        match a {
            Some(a) => enum_of(a, spec).ok_or(()),
            None => spec.default.and_then(E::from_word).ok_or(()),
        }
    }

    fn to_attr(&self, spec: &PropSpec) -> Option<Attribute<'static>> {
        Some(enum_attr(*self, spec))
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &PropSpec) -> Result<Self, ParseError> {
        parse_word(p)
    }

    fn print(&self, _: &PropSpec) -> String {
        show_word(self.word())
    }

    /// 有缺省值时，等于缺省值不算出现（MLIR 的 `genNonDefaultValueCheck`）
    fn present(&self, spec: &PropSpec) -> bool {
        spec.default.and_then(E::from_word).is_none_or(|d| d.index() != self.index())
    }

    fn absent(spec: &PropSpec) -> Self {
        spec.default.and_then(E::from_word).unwrap_or_default()
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &PropSpec) -> bool {
        word_ahead::<E>(p)
    }
}

impl<E: Cases> PropValue for Option<E> {
    fn from_attr(a: Option<&Attribute<'_>>, spec: &PropSpec) -> Result<Self, ()> {
        match a {
            None => Ok(None),
            Some(a) => enum_of(a, spec).map(Some).ok_or(()),
        }
    }

    fn to_attr(&self, spec: &PropSpec) -> Option<Attribute<'static>> {
        self.map(|e| enum_attr(e, spec))
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &PropSpec) -> Result<Self, ParseError> {
        parse_word(p).map(Some)
    }

    fn print(&self, _: &PropSpec) -> String {
        self.map_or_else(String::new, |e| show_word(e.word()))
    }

    fn present(&self, _: &PropSpec) -> bool {
        self.is_some()
    }

    fn absent(_: &PropSpec) -> Self {
        None
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &PropSpec) -> bool {
        word_ahead::<E>(p)
    }
}

/// MLIR 的 `ShapedType::kDynamic`：静态数组里表示“这一项是动态值”
const DYNAMIC: i64 = i64::MIN;

impl<'a> Cursor<'_, 'a> {
    /// 固定类型（`#[dtype(is = "..")]` 的文字）读成类型；读不出时为 `none`
    pub fn fixed_type(text: &str) -> Type<'static> {
        crate::text::parse_type(text).unwrap_or(Type::NoneType)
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
                return Ok(Str::from(format!("{DYNAMIC}")));
            }
            let neg = p.eat("-");
            let n: u64 = p.number()?;
            Ok(Str::from(if neg { format!("-{n}") } else { format!("{n}") }))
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
            .map(|v| match v.trim().parse::<i64>() {
                Ok(DYNAMIC) => d.next().map_or_else(|| String::from("?"), |x| self.value(*x)),
                _ => String::from(&**v),
            })
            .collect();
        format!("{open}{}{close}", parts.join(", "))
    }
}
