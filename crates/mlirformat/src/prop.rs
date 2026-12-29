//! `#[mlir::op]` 生成的代码所用的运行时支持：属性字段的读写（[`PropValue`]）、枚举属性（[`Cases`]）、类型推导。
//!
//! 宏把每个属性字段的标记（`#[name = ..]`、`#[attr(dialect = .., default = .., int = ..)]`）编译进 op 的槽位表
//! （`Op::SLOTS`），读写时连同字段的值把那一项 [`Slot`] 交给 [`PropValue`]。
//!
//! `#[mlir::op]` 生成的代码调用的公共部分：几千个 op 各写一行调用，不各抄一份。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, AttrTrait, Context, OpId, Operation, Part, Slot, SlotArity, StaticSingleAssignment, Sym, Ty, ValueId};

use crate::{AffineMap, Body, Cursor, ParseError, Printer};

impl OpField {
    /// 缺省值对应的属性
    fn default_attr(ctx: &Context, spec: &Slot) -> Option<Attr> {
        let d = spec.default?;
        // 最常见的 `false` / `true`（同 `Cursor` 读出的 `AttrData::Bool`）：不必每次现解析
        if spec.dialect.is_none() && spec.int.is_none() {
            match d {
                "false" => return Some(ctx.attr(AttrData::Bool(false))),
                "true" => return Some(ctx.attr(AttrData::Bool(true))),
                _ => {}
            }
        }
        // 完整写出的属性（`#gpu.select_object`、`false`）：既不是方言属性的 `<..>` 部分、也不是带整数类型的数字
        if d.starts_with('#') || (spec.dialect.is_none() && spec.int.is_none()) {
            return crate::Cursor::parse_attr(ctx, d).ok();
        }
        Some(match spec.dialect {
            // 方言枚举属性 `#gpu<mat_transpose_mode NON_TRANSPOSE>`（名字取 `<` 之前），`<none>`（`#arith.fastmath<none>`），
            // 或枚举的关键字 `PROPAGATE`（`#tosa.nan_mode<PROPAGATE>`）：体由宏预先拼好
            Some(ns) => {
                let name = ns.split_once('<').map_or(ns, |(n, _)| n);
                match spec.default_body {
                    Some(b) => Body::attr(ctx, name, b),
                    None => Body::attr(ctx, name, &Body::wrapped(ns, d)),
                }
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
                ctx.attr(AttrData::int(if neg { -v } else { v }, spec.int_type(ctx)))
            }
        })
    }

    /// `a` 是否就是缺省值对应的属性；常见写法直接比内容，不必现做一个缺省值来比
    fn is_default(ctx: &Context, a: Attr, spec: &Slot) -> bool {
        let Some(d) = spec.default else { return false };
        let Some(ns) = spec.dialect.filter(|_| !d.starts_with('#')) else {
            return match (d, spec.dialect, spec.int) {
                ("false", None, None) => *ctx.attr_data(a) == AttrData::Bool(false),
                ("true", None, None) => *ctx.attr_data(a) == AttrData::Bool(true),
                _ => OpField::default_attr(ctx, spec) == Some(a),
            };
        };
        let name = ns.split_once('<').map_or(ns, |(n, _)| n);
        let Some(body) = Body::untyped(ctx, a, name) else { return false };
        let inner = || body.strip_prefix('<')?.strip_suffix('>');
        // 同 `dialect_body`
        match (spec.default_body, ns.split_once('<')) {
            (Some(b), _) => body == b,
            (None, Some((_, mnemonic))) => inner().and_then(|r| r.strip_prefix(mnemonic)?.strip_prefix(' ')) == Some(d),
            (None, None) if d.starts_with('<') => body == d,
            (None, None) => inner() == Some(d),
        }
    }
}

/// 属性字段的值：从 `Operation` 读、写回、custom 形式的读与写、是否“出现”（可选组的锚点）
#[allow(clippy::result_unit_err)]
pub trait PropValue: Sized {
    /// 从 op 的属性读（`None`：op 没有这个属性）；值不合法时为 `Err`
    fn from_attr(ctx: &Context, a: Option<Attr>, spec: &Slot) -> Result<Self, ()>;

    /// 写回成属性；`None` 表示不写
    fn to_attr(&self, ctx: &Context, spec: &Slot) -> Option<Attr>;

    /// custom 形式读
    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError>;

    /// custom 形式写
    fn print(&self, ctx: &Context, spec: &Slot) -> String;

    /// 作为可选组锚点时是否出现
    fn present(&self, ctx: &Context, spec: &Slot) -> bool;

    /// 可选组缺席时的值
    fn absent(ctx: &Context, spec: &Slot) -> Self;

    /// custom 形式下当前位置是否像是这个属性（可选组的判断）
    fn ahead(p: &mut Cursor<'_, '_>, spec: &Slot) -> bool;
}

impl Cursor<'_, '_> {
    /// 整数数组 `[1, -2]` 读成 `array<iN: 1, -2>`（`el` 为 `i64` 等）
    fn parse_dense(p: &mut Cursor<'_, '_>, el: &str) -> Result<Attr, ParseError> {
        let width: u32 = el.strip_prefix('i').and_then(|w| w.parse().ok()).unwrap_or(64);
        p.expect("[")?;
        let values = p.list("]", |p| {
            let neg = p.eat("-");
            let n: u64 = p.number()?;
            Ok(if neg { (n as i64).wrapping_neg() } else { n as i64 })
        })?;
        let ctx = p.ctx();
        Ok(ctx.attr(AttrData::DenseArray { elem: ctx.int(width), values: values.into() }))
    }

    /// 方言属性在 custom 形式里只写 `<..>` 的部分；完整写法 `#ns<..>` 也接受。
    /// 方言枚举属性（`ns = "gpu<all_reduce_op"`，即 `#gpu<all_reduce_op add>`）只写取值的关键字（`add`）。
    fn parse_dialect_attr(p: &mut Cursor<'_, '_>, ns: &str) -> Result<Attr, ParseError> {
        p.ws();
        if p.peek() == Some(b'#') {
            return p.attr();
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
            return Ok(Body::attr(p.ctx(), name, &format!("<{mnemonic} {word}>")));
        }
        let body = p.group_text()?;
        Ok(match crate::Body::fastmath(ns, body) {
            Some(b) => Body::attr(p.ctx(), ns, &b),
            None => Body::attr(p.ctx(), ns, body),
        })
    }
}

impl Printer<'_> {
    fn dialect_attr(ctx: &Context, a: Attr, ns: &str) -> String {
        if let Some((name, mnemonic)) = ns.split_once('<')
            && let Some(word) = Body::untyped(ctx, a, name).and_then(|b| b.strip_prefix('<')?.strip_prefix(mnemonic)?.strip_prefix(' ')?.strip_suffix('>'))
        {
            return String::from(word);
        }
        match Body::untyped(ctx, a, ns) {
            // `#ns<..>`：别名优先，取不到别名时才去前缀
            Some(b) if b.starts_with('<') => Printer::stripped(&Printer::attr_text(ctx, a)),
            Some(b) => String::from(b),
            None => Printer::attr_text(ctx, a),
        }
    }
}

/// 原样存的属性
impl PropValue for Attr {
    fn from_attr(ctx: &Context, a: Option<Attr>, spec: &Slot) -> Result<Self, ()> {
        a.or_else(|| OpField::default_attr(ctx, spec)).ok_or(())
    }

    fn to_attr(&self, _: &Context, _: &Slot) -> Option<Attr> {
        Some(*self)
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
        if let Some(el) = spec.dense {
            return Cursor::parse_dense(p, el);
        }
        if spec.symbol {
            p.ws();
            let name = p.symbol_name()?;
            return Ok(Body::str_attr(p.ctx(), &name));
        }
        match spec.dialect {
            Some(ns) => Cursor::parse_dialect_attr(p, ns),
            // 带整数类型的属性（`#[attr(int = "i32")]`）：custom 形式只写数字
            None => match spec.int_type(p.ctx()) {
                Some(t) => p.int_attr(t),
                None => p.attr(),
            },
        }
    }

    fn print(&self, ctx: &Context, spec: &Slot) -> String {
        let data = ctx.attr_data(*self);
        if spec.dense.is_some()
            && let AttrData::DenseArray { values, .. } = data
        {
            return format!("[{}]", values.iter().map(|v| format!("{v}")).collect::<Vec<_>>().join(", "));
        }
        if spec.symbol
            && let AttrData::Str { text, .. } = data
        {
            return Printer::symbol_text(ctx.sym_str(*text));
        }
        match (spec.dialect, data) {
            (Some(ns), _) => Printer::dialect_attr(ctx, *self, ns),
            (None, AttrData::Int { ty: Some(t), .. } | AttrData::WideInt { ty: Some(t), .. }) if spec.int_type(ctx) == Some(*t) => Printer::attr_untyped(ctx, *self),
            (None, _) => Printer::attr_text(ctx, *self),
        }
    }

    fn present(&self, ctx: &Context, spec: &Slot) -> bool {
        !OpField::is_default(ctx, *self, spec)
    }

    fn absent(ctx: &Context, spec: &Slot) -> Self {
        OpField::default_attr(ctx, spec).unwrap_or(Attr::UNIT)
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

/// 可缺的属性：缺席时取 `T` 的缺省值（写了缺省的），没有缺省为 `None`
impl<T: PropValue> PropValue for Option<T> {
    fn from_attr(ctx: &Context, a: Option<Attr>, spec: &Slot) -> Result<Self, ()> {
        match a {
            Some(_) => T::from_attr(ctx, a, spec).map(Some),
            None => Ok(Self::absent(ctx, spec)),
        }
    }

    fn to_attr(&self, ctx: &Context, spec: &Slot) -> Option<Attr> {
        match self {
            Some(v) => v.to_attr(ctx, spec),
            None => Self::absent(ctx, spec)?.to_attr(ctx, spec),
        }
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
        T::parse(p, spec).map(Some)
    }

    fn print(&self, ctx: &Context, spec: &Slot) -> String {
        self.as_ref().map_or_else(String::new, |v| v.print(ctx, spec))
    }

    fn present(&self, ctx: &Context, spec: &Slot) -> bool {
        self.as_ref().is_some_and(|v| v.present(ctx, spec))
    }

    fn absent(ctx: &Context, spec: &Slot) -> Self {
        T::from_attr(ctx, None, spec).ok()
    }

    fn ahead(p: &mut Cursor<'_, '_>, spec: &Slot) -> bool {
        T::ahead(p, spec)
    }
}

/// 字符串属性：存内容（转义已展开），custom 形式写 `"text"`
impl PropValue for String {
    fn from_attr(ctx: &Context, a: Option<Attr>, _: &Slot) -> Result<Self, ()> {
        a.and_then(|a| Body::str(ctx, a)).map(String::from).ok_or(())
    }

    fn to_attr(&self, ctx: &Context, _: &Slot) -> Option<Attr> {
        Some(Body::str_attr(ctx, self))
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        p.string()
    }

    fn print(&self, _: &Context, _: &Slot) -> String {
        Printer::quoted(self)
    }

    fn present(&self, _: &Context, _: &Slot) -> bool {
        true
    }

    fn absent(_: &Context, _: &Slot) -> Self {
        String::new()
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.ws();
        p.peek() == Some(b'"')
    }
}

/// 类型属性（`function_type = (i32) -> i32`）
impl PropValue for Ty {
    fn from_attr(ctx: &Context, a: Option<Attr>, _: &Slot) -> Result<Self, ()> {
        match a.map(|a| ctx.attr_data(a)) {
            Some(AttrData::Type(t)) => Ok(*t),
            _ => Err(()),
        }
    }

    fn to_attr(&self, ctx: &Context, _: &Slot) -> Option<Attr> {
        Some(ctx.attr(AttrData::Type(*self)))
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        p.ty()
    }

    fn print(&self, ctx: &Context, _: &Slot) -> String {
        Printer::type_text(ctx, *self)
    }

    fn present(&self, _: &Context, _: &Slot) -> bool {
        true
    }

    fn absent(_: &Context, _: &Slot) -> Self {
        Ty::NONE
    }

    fn ahead(_: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        true
    }
}

/// unit 属性：为真时为 `unit`，为假时不写。`#[attr(default = "false")]` 时是 MLIR 的 `UnitProp`：
/// 为假时也写出 `= false`
impl PropValue for bool {
    fn from_attr(ctx: &Context, a: Option<Attr>, _: &Slot) -> Result<Self, ()> {
        match a.map(|a| ctx.attr_data(a)) {
            None | Some(AttrData::Bool(false)) => Ok(false),
            Some(AttrData::Unit | AttrData::Bool(true)) => Ok(true),
            Some(_) => Err(()),
        }
    }

    fn to_attr(&self, ctx: &Context, spec: &Slot) -> Option<Attr> {
        match (*self, spec.default) {
            (true, _) => Some(Attr::UNIT),
            (false, Some("false")) => Some(ctx.attr(AttrData::Bool(false))),
            (false, _) => None,
        }
    }

    fn parse(_: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        Ok(true)
    }

    fn print(&self, _: &Context, _: &Slot) -> String {
        String::new()
    }

    fn present(&self, _: &Context, _: &Slot) -> bool {
        *self
    }

    fn absent(_: &Context, _: &Slot) -> Self {
        false
    }

    fn ahead(_: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        false
    }
}

/// `#[mlir::attr]` 放在枚举上时的写法
#[derive(Debug, Clone, Copy)]
pub struct EnumAttr {
    /// 名字，带方言前缀（`gpu.dim`）
    pub name: &'static str,
    /// 取值写在 `<..>` 里（`#gpu.address_space<global>`）；否则 `#gpu<dim x>`
    pub angle: bool,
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
    /// 是 `#[mlir::attr]` 定义的方言属性
    const ATTR: Option<EnumAttr> = None;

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

impl OpField {
    /// 方言枚举属性的属性名与它 `<..>` 里关键字前的助记符：
    /// `dialect = "index<cmp_predicate"` 得 `("index", "cmp_predicate")`（`#index<cmp_predicate slt>`），
    /// `dialect = "tosa.nan_mode"` 得 `("tosa.nan_mode", "")`（`#tosa.nan_mode<PROPAGATE>`）
    fn enum_dialect<E: Cases>(spec: &Slot) -> Option<(&'static str, &'static str)> {
        let d = spec.dialect.or(E::DIALECT)?;
        Some(d.split_once('<').unwrap_or((d, "")))
    }

    /// 读枚举：方言枚举属性取关键字，否则取整数
    fn enum_of<E: Cases>(ctx: &Context, a: Attr, spec: &Slot) -> Option<E> {
        if let Some(x) = E::ATTR {
            return OpField::case_of(ctx, ctx.attr_data(a), x.name);
        }
        let Some((ns, mn)) = OpField::enum_dialect::<E>(spec) else { return ctx.attr_data(a).as_i64().and_then(E::from_index) };
        let inner = Body::untyped(ctx, a, ns)?.strip_prefix('<')?.strip_suffix('>')?;
        let w = if mn.is_empty() { inner } else { inner.strip_prefix(mn)?.strip_prefix(' ')? };
        E::from_word(w.trim())
    }

    fn enum_attr<E: Cases>(ctx: &Context, e: E, spec: &Slot) -> Attr {
        if let Some(x) = E::ATTR {
            return ctx.attr(OpField::case_data(ctx, e, x.name));
        }
        if let Some((ns, mn)) = OpField::enum_dialect::<E>(spec) {
            let sep = if mn.is_empty() { "" } else { " " };
            return Body::attr(ctx, ns, &format!("<{mn}{sep}{}>", e.word()));
        }
        let ty = Slot { int: spec.int.or(E::INT), ..*spec }.int_type(ctx).unwrap_or(Ty::I64);
        ctx.attr(AttrData::int(e.index().into(), Some(ty)))
    }
}

impl Printer<'_> {
    /// 关键字的写法：不是合法标识符（`vector-transfer`）时加引号（MLIR 的 `printKeywordOrString`）
    fn word_text(w: &str) -> String {
        if Body::is_bare_id(w) { String::from(w) } else { format!("\"{w}\"") }
    }
}

impl Cursor<'_, '_> {
    fn parse_word<E: Cases>(p: &mut Cursor<'_, '_>) -> Result<E, ParseError> {
        p.ws();
        if p.peek() == Some(b'"') {
            let w = p.string()?;
            return E::from_word(&w).ok_or_else(|| ParseError::new(0, format!("`{w}` is not a case")));
        }
        let w = p.ident()?;
        E::from_word(w).map_or_else(|| p.err(format!("`{w}` is not a case")), Ok)
    }

    fn word_ahead<E: Cases>(p: &mut Cursor<'_, '_>) -> bool {
        let at = p.pos();
        p.ws();
        let hit = if p.peek() == Some(b'"') { p.string().is_ok_and(|w| E::from_word(&w).is_some()) } else { p.ident().is_ok_and(|w| E::from_word(w).is_some()) };
        p.seek(at);
        hit
    }
}

impl<E: Cases + Default> PropValue for E {
    /// 没有这个属性时取缺省值（`#[attr(default = "PROPAGATE")]`，MLIR 的 `DefaultValuedAttr`）
    fn from_attr(ctx: &Context, a: Option<Attr>, spec: &Slot) -> Result<Self, ()> {
        match a {
            Some(a) => OpField::enum_of(ctx, a, spec).ok_or(()),
            None => spec.default.and_then(E::from_word).ok_or(()),
        }
    }

    fn to_attr(&self, ctx: &Context, spec: &Slot) -> Option<Attr> {
        Some(OpField::enum_attr(ctx, *self, spec))
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        let Some(x) = Self::ATTR else { return Cursor::parse_word(p) };
        p.ws();
        // 完整写法 `#gpu<dim x>` 也收
        if p.peek() == Some(b'#') {
            let a = p.attr()?;
            return OpField::case_of(p.ctx(), p.ctx().attr_data(a), x.name).map_or_else(|| p.err(format!("expected `#{}`", x.name)), Ok);
        }
        Cursor::parse_case(p, x.angle)
    }

    fn print(&self, _: &Context, _: &Slot) -> String {
        let word = Printer::word_text(self.word());
        if Self::ATTR.is_some_and(|x| x.angle) { format!("<{word}>") } else { word }
    }

    /// 有缺省值时，等于缺省值不算出现（MLIR 的 `genNonDefaultValueCheck`）
    fn present(&self, _: &Context, spec: &Slot) -> bool {
        spec.default.and_then(E::from_word).is_none_or(|d| d.index() != self.index())
    }

    fn absent(_: &Context, spec: &Slot) -> Self {
        spec.default.and_then(E::from_word).unwrap_or_default()
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.ws();
        match (Self::ATTR, p.peek()) {
            (Some(_), Some(b'#')) => true,
            (Some(EnumAttr { angle: true, .. }), c) => c == Some(b'<'),
            _ => Cursor::word_ahead::<E>(p),
        }
    }
}

// ---- `#[mlir::ty]`、`#[mlir::attr]` 生成的代码所用 ----

impl OpField {
    /// 参数里没写的那一项（`Option` 的 `None`、为假的 `bool`）存成它：参数是类型属性时不会是 `none`
    const ABSENT: AttrData = AttrData::Type(Ty::NONE);

    /// 字段的值存成的参数
    pub fn param_attr(ctx: &Context, a: Option<Attr>) -> Attr {
        a.unwrap_or_else(|| ctx.attr(Self::ABSENT))
    }

    /// [`Self::param_attr`] 的逆
    pub fn param(ctx: &Context, a: Attr) -> Option<Attr> {
        (*ctx.attr_data(a) != Self::ABSENT).then_some(a)
    }

    /// 枚举属性 `name` 的取值：存成一个参数，取值的整数
    pub fn case_of<E: Cases>(ctx: &Context, a: &AttrData, name: &str) -> Option<E> {
        match a {
            AttrData::Extended { name: n, params, ty: None } if ctx.sym_str(*n) == name => match **params {
                [i] => E::from_index(ctx.attr_data(i).as_i64()?),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn case_data<E: Cases>(ctx: &Context, e: E, name: &str) -> AttrData {
        AttrData::Extended { name: ctx.sym(name), params: Self::case_params(ctx, e), ty: None }
    }

    fn case_params<E: Cases>(ctx: &Context, e: E) -> Box<[Attr]> {
        Box::from([ctx.attr(AttrData::Int { value: e.index(), ty: None })])
    }
}

impl Cursor<'_, '_> {
    /// 读名字之后的文字，给出参数与读掉的长度（`Syntax::parse`）
    pub fn read_params(ctx: &Context, text: &str, f: impl FnOnce(&mut Cursor<'_, '_>) -> Result<Box<[Attr]>, ParseError>) -> Result<(Box<[Attr]>, usize), (usize, String)> {
        let d = crate::Dialects::new();
        let mut p = Cursor::new(&d, ctx, text);
        match f(&mut p) {
            Ok(params) => Ok((params, p.pos())),
            Err(e) => Err((e.offset(), String::from(e.message()))),
        }
    }

    fn parse_case<E: Cases>(p: &mut Cursor<'_, '_>, angle: bool) -> Result<E, ParseError> {
        if angle {
            p.expect("<")?;
        }
        let e = Cursor::parse_word(p)?;
        if angle {
            p.expect(">")?;
        }
        Ok(e)
    }

    /// 枚举属性的 `Syntax::parse`
    pub fn read_case<E: Cases>(ctx: &Context, text: &str) -> Result<(Box<[Attr]>, usize), (usize, String)> {
        Cursor::read_params(ctx, text, |p| Cursor::parse_case::<E>(p, E::ATTR.is_some_and(|x| x.angle)).map(|e| OpField::case_params(ctx, e)))
    }
}

impl Printer<'_> {
    /// 枚举属性的 `Syntax::print`
    pub fn write_case<E: Cases>(ctx: &Context, params: &[Attr], out: &mut String) {
        let [i] = params else { return };
        let Some(e) = ctx.attr_data(*i).as_i64().and_then(E::from_index) else { return };
        let word = Printer::word_text(e.word());
        out.push_str(&if E::ATTR.is_some_and(|x| x.angle) { format!("<{word}>") } else { format!(" {word}") });
    }

    /// 写一个参数；`lead` 时前面空一格，自己以 `<` 开头的不空
    pub fn write_param(out: &mut String, text: &str, lead: bool) {
        if lead && !text.starts_with('<') {
            out.push(' ');
        }
        out.push_str(text);
    }
}

/// 整数列表参数，写成 `[1, 2]`
impl PropValue for Vec<i64> {
    fn from_attr(ctx: &Context, a: Option<Attr>, _: &Slot) -> Result<Self, ()> {
        a.and_then(|a| crate::Const::ints_of(ctx, a)).ok_or(())
    }

    fn to_attr(&self, ctx: &Context, _: &Slot) -> Option<Attr> {
        Some(ctx.attr(AttrData::DenseArray { elem: Ty::I64, values: self.as_slice().into() }))
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
        let a = Cursor::parse_dense(p, "i64")?;
        Self::from_attr(p.ctx(), Some(a), spec).map_or_else(|()| p.err("expected integers"), Ok)
    }

    fn print(&self, _: &Context, _: &Slot) -> String {
        format!("[{}]", self.iter().map(|v| format!("{v}")).collect::<Vec<_>>().join(", "))
    }

    fn present(&self, _: &Context, _: &Slot) -> bool {
        true
    }

    fn absent(_: &Context, _: &Slot) -> Self {
        Vec::new()
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.ws();
        p.peek() == Some(b'[')
    }
}

/// 仿射映射参数，不写 `affine_map<..>` 的外壳（`map = (d0) -> (d0)`）
impl PropValue for AffineMap {
    fn from_attr(ctx: &Context, a: Option<Attr>, _: &Slot) -> Result<Self, ()> {
        a.and_then(|a| AffineMap::of(a, ctx)).ok_or(())
    }

    fn to_attr(&self, ctx: &Context, _: &Slot) -> Option<Attr> {
        Some(self.attr(ctx))
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        let mut text = String::from(p.group_text()?);
        p.ws();
        if p.peek() == Some(b'[') {
            text.push_str(p.group_text()?);
        }
        p.expect("->")?;
        text.push_str(" -> ");
        text.push_str(p.group_text()?);
        AffineMap::parse(&format!("<{text}>")).map_or_else(|| p.err("expected an affine map"), Ok)
    }

    fn print(&self, _: &Context, _: &Slot) -> String {
        format!("{self}")
    }

    fn present(&self, _: &Context, _: &Slot) -> bool {
        true
    }

    fn absent(_: &Context, _: &Slot) -> Self {
        AffineMap::identity(0)
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.ws();
        p.peek() == Some(b'(')
    }
}

/// MLIR 的 `ShapedType::kDynamic`：静态数组里表示“这一项是动态值”
const DYNAMIC: i64 = i64::MIN;

impl<'a> Cursor<'_, 'a> {
    /// 固定类型（`#[dtype(is = "..")]` 的文字）读成类型；读不出时为 `none`
    pub fn fixed_type(ctx: &Context, text: &str) -> Ty {
        crate::Cursor::parse_type(ctx, text).unwrap_or(Ty::NONE)
    }

    /// 读一个符号（`@name` 或 `@"name"`），得名字本身：去掉引号，转义已展开
    pub fn symbol_name(&mut self) -> Result<String, ParseError> {
        let at = self.pos();
        self.expect("@")?;
        if self.peek() == Some(b'"') {
            return self.string();
        }
        self.seek(at);
        self.symbol().map(String::from)
    }

    /// `index_list`：`[%a, 4, %b]`（括号为 `open` / `close`，如 `scf.forall` 的 `(%a, 4)`）读成动态值与静态数组
    /// （动态处为 `i64::MIN`）；动态值的类型由格式的类型变量给出
    pub fn index_list(&mut self, ssa: &mut StaticSingleAssignment<'_>, open: &str, close: &str) -> Result<(Vec<ValueId>, Attr), ParseError> {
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
        Ok((dynamic, self.ctx().attr(AttrData::DenseArray { elem: Ty::I64, values: values.into() })))
    }
}

impl Printer<'_> {
    /// 属性字典按名字稳定排序；`#[mlir::op]` 生成的代码都调它，不为每个 op 各生成一份排序
    #[inline(never)]
    pub fn sort_by_name(ctx: &Context, attrs: &mut [(Sym, Attr)]) {
        attrs.sort_by_key(|a| ctx.sym_str(a.0));
    }

    /// 符号名在文本里的写法：合法标识符写 `@name`，否则写 `@"name"`（MLIR 的 `isBareIdentifier`）；`name` 是转义已展开的内容
    pub fn symbol_text(name: &str) -> String {
        if Body::is_bare_id(name) { format!("@{name}") } else { format!("@{}", Self::quoted(name)) }
    }

    /// `index_list` 的打印（括号为 `open` / `close`）：静态数组的 `i64::MIN` 处依次写动态值
    pub fn index_list(&self, ctx: &Context, dynamic: &[ValueId], statics: Attr, open: &str, close: &str) -> String {
        let AttrData::DenseArray { values, .. } = ctx.attr_data(statics) else { return format!("{open}{close}") };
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
// 写回成属性时才驻留。方言名取自字段的 `#[attr(dialect = ..)]`。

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

    /// 属性体：`<nsw, nuw>`，没有标志时 `<none>`。只有四种，都是静态的字符串，写回属性时不现拼
    const fn body_str(self) -> &'static str {
        match self.0 & 3 {
            0 => "<none>",
            1 => "<nsw>",
            2 => "<nuw>",
            _ => "<nsw, nuw>",
        }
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
    pub(crate) fn from_attribute(ctx: &Context, a: Attr) -> Option<Self> {
        match ctx.attr_data(a) {
            AttrData::Extended { ty: None, .. } => Self::from_body(Body::text(ctx, a)?),
            AttrData::Int { value, .. } => u8::try_from(*value).ok().filter(|b| *b < 1 << Self::WORDS.len()).map(Self),
            _ => None,
        }
    }
}

impl PropValue for OverflowFlags {
    fn from_attr(ctx: &Context, a: Option<Attr>, _: &Slot) -> Result<Self, ()> {
        match a {
            None => Ok(Self::NONE),
            Some(a) => Self::from_attribute(ctx, a).ok_or(()),
        }
    }

    fn to_attr(&self, ctx: &Context, spec: &Slot) -> Option<Attr> {
        Some(Body::attr(ctx, spec.dialect.unwrap_or("arith.overflow"), self.body_str()))
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        p.ws();
        if p.peek() == Some(b'#') {
            let a = p.attr()?;
            return Self::from_attribute(p.ctx(), a).map_or_else(|| p.err("不认识的溢出标志"), Ok);
        }
        let body = p.group_text()?;
        Self::from_body(body).map_or_else(|| p.err(format!("不认识的溢出标志 {body}")), Ok)
    }

    fn print(&self, _: &Context, _: &Slot) -> String {
        String::from(self.body_str())
    }

    fn present(&self, _: &Context, _: &Slot) -> bool {
        !self.is_empty()
    }

    fn absent(_: &Context, _: &Slot) -> Self {
        Self::NONE
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.ws();
        matches!(p.peek(), Some(b'<' | b'#'))
    }
}

// ---- op 宏生成的代码调用的公共部分 ----

impl OpField {
    /// 分组字段（operand / 结果 / successor / region）的槽
    #[doc(hidden)]
    pub const fn group_slot(part: Part, name: &'static str, arity: SlotArity, rust: &'static str) -> Slot {
        Slot { part: Some(part), arity, rust, ..Slot::prop(name) }
    }

    /// 没有另写写法（方言、缺省值、整数类型等）的属性槽
    #[doc(hidden)]
    pub const fn attr_slot(name: &'static str, arity: SlotArity, rust: &'static str) -> Slot {
        Slot { arity, rust, ..Slot::prop(name) }
    }

    /// `part` 的 `N` 组各自的区间：自带的分组个数对得上（通常如此）就直接累加，不收集各组个数、不按名字找分段属性
    #[doc(hidden)]
    #[inline]
    pub fn groups_of<const N: usize>(op: &Operation, ctx: &Context, part: Part, slots: &[Slot], segments: &str) -> Option<[(usize, usize); N]> {
        let sizes = op.group_sizes(part);
        if sizes.len() == N {
            let mut at = 0;
            return Some(core::array::from_fn(|k| {
                let start = at;
                at += sizes[k] as usize;
                (start, at)
            }));
        }
        let groups = op.groups(ctx, part, slots, segments)?;
        Some(core::array::from_fn(|k| groups[k]))
    }
}

/// 一个 operand 字段：`name` 这种 op 的 `groups` 组里的第 `at` 组
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct OpField {
    name: &'static str,
    at: usize,
    /// 组数与槽位表；每组都恰一个时没有：第 `at` 组就在第 `at` 位
    groups: Option<(usize, &'static [Slot])>,
}

impl OpField {
    pub const fn single(name: &'static str, at: usize) -> Self {
        Self { name, at, groups: None }
    }

    pub const fn grouped(name: &'static str, at: usize, groups: usize, slots: &'static [Slot]) -> Self {
        Self { name, at, groups: Some((groups, slots)) }
    }

    /// 这一组的值；`op` 不是这种 op 时为 `None`
    #[inline]
    pub fn all<'s>(self, ssa: &'s StaticSingleAssignment<'_>, op: OpId) -> Option<&'s [ValueId]> {
        let o = OpField::named(ssa, op, self.name)?;
        let (start, end) = match self.groups {
            None => (self.at, self.at + 1),
            Some((n, slots)) => {
                let sizes = o.group_sizes(Part::Operands);
                if sizes.len() == n {
                    let start = sizes[..self.at].iter().map(|&x| x as usize).sum::<usize>();
                    (start, start + sizes[self.at] as usize)
                } else {
                    o.groups(ssa.ctx(), Part::Operands, slots, "operandSegmentSizes")?[self.at]
                }
            }
        };
        o.operands().get(start..end)
    }

    #[inline]
    pub fn one(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<ValueId> {
        match self.all(ssa, op)? {
            [v] => Some(*v),
            _ => None,
        }
    }

    #[inline]
    pub fn optional(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Option<ValueId>> {
        self.all(ssa, op).map(|v| v.first().copied())
    }
}

impl OpField {
    #[inline]
    fn named<'s, 'a>(ssa: &'s StaticSingleAssignment<'_>, op: OpId, name: &str) -> Option<&'s Operation> {
        let o = ssa.op(op);
        (o.name() == name).then(|| o.data())
    }

    /// 开关字段：第 `at` 个 property；缺席时看名为 `attr` 的可丢弃属性
    #[doc(hidden)]
    #[inline]
    pub fn flag(ssa: &StaticSingleAssignment<'_>, op: OpId, name: &str, at: usize, attr: &str, slot: &Slot) -> Option<bool> {
        let o = OpField::named(ssa, op, name)?;
        let ctx = ssa.ctx();
        <bool as PropValue>::from_attr(ctx, o.prop_at(at).or_else(|| o.attr(ctx, attr)), slot).ok()
    }

    /// 原样存属性的字段：第 `at` 个 property
    #[doc(hidden)]
    #[inline]
    pub fn attr(ssa: &StaticSingleAssignment<'_>, op: OpId, name: &str, at: usize) -> Option<Attr> {
        OpField::named(ssa, op, name)?.prop_at(at)
    }
}
