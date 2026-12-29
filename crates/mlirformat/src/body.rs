//! 属性与类型的正文：方言属性 `#ns.名字<..>`、方言类型 `!ns.名字<..>`、内建属性 `dense<..>` 等的读取与建造。
//!
//! 方言属性、方言类型的正文连同 `<` `>` 原样存成唯一的一个字符串参数，没写正文的没有参数；都经 [`Body`] 读写。
//!
//! `struct(params)` 写法的正文逐项查见 [`StructParams`]，fastmath 标志见 [`FastMathFlags`]。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, AttrTrait, Dim, Context, ShapedKind, Ty, TypeData};
use crate::{AffineMap, Const, Scalar};

/// 正文的读写，都是关联函数
pub struct Body;

impl Body {
    /// 参数里的正文；没有参数为 `""`
    fn read<'t>(ctx: &'t Context, params: &[Attr]) -> Option<&'t str> {
        match params {
            [] => Some(""),
            &[p] => Self::str(ctx, p),
            _ => None,
        }
    }

    /// 正文 `body` 存成的参数
    fn params(ctx: &Context, body: &str) -> Box<[Attr]> {
        if body.is_empty() { Box::default() } else { Box::from([Self::str_attr(ctx, body)]) }
    }

    /// 名为 `name`（带方言前缀，不带 `#`）的方言属性的正文，含 `<` `>`；没写正文为 `""`，不是它为 `None`
    pub fn of<'t>(ctx: &'t Context, a: Attr, name: &str) -> Option<&'t str> {
        Self::text(ctx, a).filter(|_| Self::name(ctx, a) == Some(name))
    }

    /// 名为 `name`（带方言前缀，不带 `!`）的方言类型的正文，同 [`Self::of`]
    pub fn of_ty<'t>(ctx: &'t Context, t: Ty, name: &str) -> Option<&'t str> {
        match ctx.ty_data(t) {
            TypeData::Extended { name: n, params } if ctx.sym_str(*n) == name => Self::read(ctx, params),
            _ => None,
        }
    }

    /// 方言属性的名字，带方言前缀
    pub fn name(ctx: &Context, a: Attr) -> Option<&str> {
        match ctx.attr_data(a) {
            AttrData::Extended { name, .. } => Some(ctx.sym_str(*name)),
            _ => None,
        }
    }

    /// 方言属性的正文，不管名字
    pub fn text(ctx: &Context, a: Attr) -> Option<&str> {
        match ctx.attr_data(a) {
            AttrData::Extended { params, .. } => Self::read(ctx, params),
            _ => None,
        }
    }

    /// 方言类型的正文，不管名字
    pub fn text_ty(ctx: &Context, t: Ty) -> Option<&str> {
        match ctx.ty_data(t) {
            TypeData::Extended { params, .. } => Self::read(ctx, params),
            _ => None,
        }
    }

    /// 名为 `name` 的内建属性的正文，含 `<` `>`
    pub fn builtin<'t>(ctx: &'t Context, a: Attr, name: &str) -> Option<&'t str> {
        Self::builtin_in(ctx, ctx.attr_data(a), name)
    }

    /// 同 [`Self::builtin`]，从属性的内容读
    pub(crate) fn builtin_in<'t>(ctx: &'t Context, a: &AttrData, name: &str) -> Option<&'t str> {
        match a {
            AttrData::Builtin { name: n, body, .. } if ctx.sym_str(*n) == name => Some(ctx.sym_str(*body)),
            _ => None,
        }
    }

    /// 建方言属性；`body` 含 `<` `>`，为 `""` 时没有正文
    pub fn attr(ctx: &Context, name: &str, body: &str) -> Attr {
        ctx.attr(AttrData::Extended { name: ctx.sym(name), params: Self::params(ctx, body), ty: None })
    }

    /// 建方言类型，同 [`Self::attr`]
    pub fn ty(ctx: &Context, name: &str, body: &str) -> Ty {
        ctx.ty(TypeData::Extended { name: ctx.sym(name), params: Self::params(ctx, body) })
    }

    /// 建内建属性；`body` 含 `<` `>`
    pub fn builtin_attr(ctx: &Context, name: &str, body: &str, ty: Option<Ty>) -> Attr {
        ctx.attr(AttrData::Builtin { name: ctx.sym(name), body: ctx.sym(body), ty })
    }

    /// 字符串属性的内容
    pub fn str(ctx: &Context, a: Attr) -> Option<&str> {
        match ctx.attr_data(a) {
            AttrData::Str { text, .. } => Some(ctx.sym_str(*text)),
            _ => None,
        }
    }

    /// 内容为 `s` 的字符串属性
    pub fn str_attr(ctx: &Context, s: &str) -> Attr {
        ctx.attr(AttrData::Str { text: ctx.sym(s), ty: None })
    }

    /// 类型为 `ty` 的整数属性（`i1` 也存成整数，不是 `true` / `false`）
    pub fn int_attr(ctx: &Context, v: i64, ty: Ty) -> Attr {
        ctx.attr(AttrData::Int { value: v, ty: Some(ty) })
    }

    /// 数组属性的各元素
    pub fn array(ctx: &Context, a: Attr) -> Option<&[Attr]> {
        match ctx.attr_data(a) {
            AttrData::Array(xs) => Some(xs),
            _ => None,
        }
    }

    /// 换成类型 `ty`（`None` 为去掉类型）。整数、浮点按新类型换算（`1.5` 换成 `f32`、整数换成 `i1` 得 `true` / `false`），
    /// 按新类型读不出时只换类型；不带类型的属性原样
    pub fn retyped(ctx: &Context, a: Attr, ty: Option<Ty>) -> Attr {
        let mut data = ctx.attr_data(a).clone();
        if let Some(t) = ty
            && let Some(v) = Scalar::of_data(ctx, &data, t)
        {
            return v.into_attr(ctx, t);
        }
        match &mut data {
            AttrData::Int { ty: own, .. }
            | AttrData::WideInt { ty: own, .. }
            | AttrData::Float { ty: own, .. }
            | AttrData::Str { ty: own, .. }
            | AttrData::Builtin { ty: own, .. }
            | AttrData::Extended { ty: own, .. } => *own = ty,
            _ => return a,
        }
        ctx.attr(data)
    }

    /// 布局属性：`strided<..>`、`affine_map<..>`
    pub fn is_layout(ctx: &Context, a: Attr) -> bool {
        matches!(ctx.attr_data(a), AttrData::Builtin { name, .. } if matches!(ctx.sym_str(*name), "strided" | "affine_map"))
    }

    /// 恒等的 `affine_map<..>`
    pub fn is_identity_map(ctx: &Context, a: Attr) -> bool {
        AffineMap::of(a, ctx).is_some_and(|m| m.is_identity())
    }
}

// ---- 查询 ----

/// `struct(params)` 写法的方言属性的查询，实现在 [`Attr`] 上
pub trait StructParams {
    /// 各项（键，值的写法）；不是方言属性为 `None`
    fn struct_params(self, ctx: &Context) -> Option<Vec<(&str, &str)>>;

    /// 某一项的值的写法（如 `#llvm.memory_effects<.., argMem = read>` 的 `argMem` 为 `read`）
    fn struct_param<'i>(self, ctx: &'i Context, key: &str) -> Option<&'i str>;

    /// 有一项满足 `pred`（键，值的写法）；值是嵌套属性（`#名字<..>` 或省略名字的 `<..>`）时也往里找
    fn struct_any_param(self, ctx: &Context, pred: &dyn Fn(&str, &str) -> bool) -> bool;

    /// 值是嵌套属性的项 `key` 里的项 `inner`（如 `#llvm.blockaddress<.., tag = <id = 1>>` 的 tag 里的 id 为 `1`）
    fn struct_nested_param<'i>(self, ctx: &'i Context, key: &str, inner: &str) -> Option<&'i str>;
}

impl Body {
    /// 正文（不含尖括号）的各项
    fn items(body: &str) -> Vec<(&str, &str)> {
        let mut out = Vec::new();
        let mut rest = body.trim();
        while !rest.is_empty() {
            let (item, after) = Body::split_top(rest).unwrap_or((rest, ""));
            if let Some((k, v)) = item.split_once('=') {
                out.push((k.trim(), v.trim()));
            }
            rest = after.trim();
        }
        out
    }

    /// 值是嵌套属性（`#名字<..>` 或 `<..>`）时的正文
    fn nested(v: &str) -> Option<&str> {
        let v = if v.starts_with('#') { &v[v.find('<')?..] } else { v };
        v.strip_prefix('<')?.strip_suffix('>')
    }

    /// 正文里有一项满足 `pred`，嵌套属性也找
    fn any_in(body: &str, pred: &dyn Fn(&str, &str) -> bool) -> bool {
        Body::items(body).into_iter().any(|(k, v)| pred(k, v) || Body::nested(v).is_some_and(|b| Body::any_in(b, pred)))
    }

    /// 方言属性的正文，不含尖括号
    fn inner(ctx: &Context, a: Attr) -> Option<&str> {
        Body::text(ctx, a)?.strip_prefix('<')?.strip_suffix('>')
    }
}

impl StructParams for Attr {
    fn struct_params(self, ctx: &Context) -> Option<Vec<(&str, &str)>> {
        Body::inner(ctx, self).map(Body::items)
    }

    fn struct_param<'i>(self, ctx: &'i Context, key: &str) -> Option<&'i str> {
        self.struct_params(ctx)?.into_iter().find(|(k, _)| *k == key).map(|(_, v)| v)
    }

    fn struct_any_param(self, ctx: &Context, pred: &dyn Fn(&str, &str) -> bool) -> bool {
        Body::inner(ctx, self).is_some_and(|b| Body::any_in(b, pred))
    }

    fn struct_nested_param<'i>(self, ctx: &'i Context, key: &str, inner: &str) -> Option<&'i str> {
        let v = self.struct_param(ctx, key)?;
        Body::items(Body::nested(v)?).into_iter().find(|(k, _)| *k == inner).map(|(_, v)| v)
    }
}

/// fastmath 属性的查询，实现在 [`Attr`] 上
pub trait FastMathFlags {
    /// 含标志 `flag`（`nnan`、`contract` 等；写成 `fast` 时都含）；不是 fastmath 属性为假
    fn fastmath_flag(self, ctx: &Context, flag: &str) -> bool;
}

impl FastMathFlags for Attr {
    fn fastmath_flag(self, ctx: &Context, flag: &str) -> bool {
        let Some(body) = Body::of(ctx, self, "arith.fastmath").or_else(|| Body::of(ctx, self, "llvm.fastmath")) else { return false };
        let inner = body.strip_prefix('<').and_then(|b| b.strip_suffix('>'));
        inner.is_some_and(|b| b.split(',').map(str::trim).any(|f| f == flag || f == "fast"))
    }
}

// ---- 扫描 ----

impl Body {
    /// `s` 开头的字符串字面量（含引号）的长度
    pub(crate) fn string_len(s: &str) -> Option<usize> {
        let b = s.as_bytes();
        if b.first() != Some(&b'"') {
            return None;
        }
        let mut i = 1;
        while i < b.len() {
            match b[i] {
                b'\\' => i += 2,
                b'"' => return Some(i + 1),
                _ => i += 1,
            }
        }
        None
    }

    /// `s` 中第一个不在括号、引号里的 `sep` 的位置
    pub(crate) fn top_level(s: &str, sep: &str) -> Option<usize> {
        let b = s.as_bytes();
        let (mut depth, mut i) = (0i32, 0);
        while i < b.len() {
            match b[i] {
                b'"' => {
                    i += Body::string_len(&s[i..]).unwrap_or(b.len() - i);
                    continue;
                }
                b'(' | b'[' | b'{' | b'<' => depth += 1,
                b')' | b']' | b'}' | b'>' => depth -= 1,
                _ if depth == 0 && b[i..].starts_with(sep.as_bytes()) => return Some(i),
                _ => {}
            }
            i += 1;
        }
        None
    }

    /// 按最外层第一个 `,` 分成两段（括号、引号里的不算）
    pub(crate) fn split_top(s: &str) -> Option<(&str, &str)> {
        let i = Body::top_level(s, ",")?;
        Some((&s[..i], &s[i + 1..]))
    }

    /// MLIR 的 bare-id：`[A-Za-z_][A-Za-z0-9_$.]*`
    pub(crate) fn is_bare_id(s: &str) -> bool {
        let mut b = s.bytes();
        b.next().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') && b.all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'.'))
    }
}

// ---- 方言属性、方言类型 ----

impl Body {
    /// 方言类型 `!方言.名字<..>` 的名字（带方言前缀）；不是方言类型为 `None`
    pub(crate) fn name_ty(ctx: &Context, t: Ty) -> Option<&str> {
        match ctx.ty_data(t) {
            TypeData::Extended { name, .. } => Some(ctx.sym_str(*name)),
            _ => None,
        }
    }
}

// ---- 读入时的规整写法 ----

impl Body {
    /// `sparse<下标, 取值>` 的取值部分按元素类型规整（同 dense：浮点用 APFloat 写法、相同的合成 splat）；
    /// 取值不是一层列表或标量时不动
    pub(crate) fn sparse_values(ctx: &Context, body: &str, ty: Ty) -> Option<String> {
        let inner = body.strip_prefix('<')?.strip_suffix('>')?;
        // 下标与取值之间的顶层逗号
        let mut depth = 0i32;
        let mut cut = None;
        for (i, c) in inner.char_indices() {
            match c {
                '[' | '(' | '<' => depth += 1,
                ']' | ')' | '>' => depth -= 1,
                ',' if depth == 0 => {
                    cut = Some(i);
                    break;
                }
                _ => {}
            }
        }
        let cut = cut?;
        let (indices, values) = (inner[..cut].trim(), inner[cut + 1..].trim());
        let n = match values.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
            Some(list) if !list.contains('[') && !list.contains('(') => list.split(',').filter(|x| !x.trim().is_empty()).count(),
            Some(_) => return None,
            None => 1,
        };
        let dense_ty = ctx.ty(TypeData::Shaped { kind: ShapedKind::Tensor, shape: Some(Box::from([Dim::Static(n as i64)])), elem: ctx.elem(ty), extras: Box::default() });
        let dense = Const::of(ctx, Body::builtin_attr(ctx, "dense", &format!("<{values}>"), Some(dense_ty)))?.into_attr(ctx);
        let v = Body::builtin(ctx, dense, "dense")?.strip_prefix('<')?.strip_suffix('>')?;
        let out = format!("<{indices}, {v}>");
        (out != body).then_some(out)
    }

    /// `dense_resource<"键">`：键是合法的 bare-id 时同 MLIR 不加引号（`dense_resource<blob1>`）。已经规范时为 `None`
    pub(crate) fn dense_resource(body: &str) -> Option<String> {
        let key = body.strip_prefix("<\"")?.strip_suffix("\">")?;
        Body::is_bare_id(key).then(|| format!("<{key}>"))
    }

}

#[cfg(test)]
mod tests {
    use mlircontext::{Attr, AttrData, Context, Ty};

    use super::Body;

    #[test]
    fn dialect_bodies() {
        let ctx = Context::new();
        let (a, bare) = (Body::attr(&ctx, "gpu.kind", "<\"a\\n\", 1>"), Body::attr(&ctx, "gpu.kind", ""));
        assert_eq!((Body::of(&ctx, a, "gpu.kind"), Body::name(&ctx, a)), (Some("<\"a\\n\", 1>"), Some("gpu.kind")));
        assert_eq!((Body::of(&ctx, bare, "gpu.kind"), Body::text(&ctx, bare)), (Some(""), Some("")));
        assert_eq!((Body::of(&ctx, a, "gpu.other"), Body::text(&ctx, Attr::UNIT), Body::builtin(&ctx, a, "gpu.kind")), (None, None, None));
        let t = Body::ty(&ctx, "llvm.ptr", "<3>");
        assert_eq!((Body::of_ty(&ctx, t, "llvm.ptr"), Body::text_ty(&ctx, t)), (Some("<3>"), Some("<3>")));
        assert_eq!((Body::of_ty(&ctx, t, "llvm.array"), Body::text_ty(&ctx, Ty::I32)), (None, None));
    }

    #[test]
    fn retyping() {
        let ctx = Context::new();
        let bare = ctx.attr(AttrData::int(255, None));
        assert_eq!(Body::retyped(&ctx, bare, Some(Ty::I8)), Body::int_attr(&ctx, -1, Ty::I8));
        assert_eq!(Body::retyped(&ctx, bare, Some(Ty::I1)), ctx.attr(AttrData::Bool(true)));
        assert_eq!(Body::retyped(&ctx, Body::int_attr(&ctx, 255, Ty::I32), None), bare);
        // 读不成的只换类型；没有类型的原样
        assert_eq!(Body::retyped(&ctx, bare, Some(Ty::NONE)), Body::int_attr(&ctx, 255, Ty::NONE));
        assert_eq!(Body::retyped(&ctx, Attr::UNIT, Some(Ty::I8)), Attr::UNIT);
    }

    #[test]
    fn layouts() {
        let ctx = Context::new();
        let map = |body| Body::builtin_attr(&ctx, "affine_map", body, None);
        let (id, swap) = (map("<(d0, d1) -> (d0, d1)>"), map("<(d0, d1) -> (d1, d0)>"));
        assert!(Body::is_layout(&ctx, id) && Body::is_identity_map(&ctx, id));
        assert!(Body::is_layout(&ctx, swap) && !Body::is_identity_map(&ctx, swap));
        let strided = Body::builtin_attr(&ctx, "strided", "<[1]>", None);
        assert!(Body::is_layout(&ctx, strided) && !Body::is_identity_map(&ctx, strided));
        assert!(!Body::is_layout(&ctx, Attr::UNIT));
    }
}
