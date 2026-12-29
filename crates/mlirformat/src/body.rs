//! 属性与类型的正文：方言属性 `#ns.名字<..>`、方言类型 `!ns.名字<..>`、内建属性 `dense<..>` 等的读取与建造。
//!
//! 方言属性、方言类型的正文连同 `<` `>` 原样存成唯一的一个字符串参数，没写正文的没有参数；都经 [`Body`] 读写。
//!
//! `struct(params)` 写法的正文逐项查见 [`StructParams`]，fastmath 标志见 [`FastMathFlags`]。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, AttrTrait, Interners, Ty, TypeData};

use crate::cursor::split_top;
use crate::{AffineMap, Scalar};

/// 正文的读写，都是关联函数
pub struct Body;

impl Body {
    /// 参数里的正文；没有参数为 `""`
    fn read<'t>(itn: &'t Interners, params: &[Attr]) -> Option<&'t str> {
        match params {
            [] => Some(""),
            &[p] => Self::str(itn, p),
            _ => None,
        }
    }

    /// 正文 `body` 存成的参数
    fn params(itn: &Interners, body: &str) -> Box<[Attr]> {
        if body.is_empty() { Box::default() } else { Box::from([Self::str_attr(itn, body)]) }
    }

    /// 名为 `name`（带方言前缀，不带 `#`）的方言属性的正文，含 `<` `>`；没写正文为 `""`，不是它为 `None`
    pub fn of<'t>(itn: &'t Interners, a: Attr, name: &str) -> Option<&'t str> {
        Self::text(itn, a).filter(|_| Self::name(itn, a) == Some(name))
    }

    /// 名为 `name`（带方言前缀，不带 `!`）的方言类型的正文，同 [`Self::of`]
    pub fn of_ty<'t>(itn: &'t Interners, t: Ty, name: &str) -> Option<&'t str> {
        match itn.ty_data(t) {
            TypeData::Extended { name: n, params } if itn.sym_str(*n) == name => Self::read(itn, params),
            _ => None,
        }
    }

    /// 方言属性的名字，带方言前缀
    pub fn name(itn: &Interners, a: Attr) -> Option<&str> {
        match itn.attr_data(a) {
            AttrData::Extended { name, .. } => Some(itn.sym_str(*name)),
            _ => None,
        }
    }

    /// 方言属性的正文，不管名字
    pub fn text(itn: &Interners, a: Attr) -> Option<&str> {
        match itn.attr_data(a) {
            AttrData::Extended { params, .. } => Self::read(itn, params),
            _ => None,
        }
    }

    /// 方言类型的正文，不管名字
    pub fn text_ty(itn: &Interners, t: Ty) -> Option<&str> {
        match itn.ty_data(t) {
            TypeData::Extended { params, .. } => Self::read(itn, params),
            _ => None,
        }
    }

    /// 名为 `name` 的内建属性的正文，含 `<` `>`
    pub fn builtin<'t>(itn: &'t Interners, a: Attr, name: &str) -> Option<&'t str> {
        Self::builtin_in(itn, itn.attr_data(a), name)
    }

    /// 同 [`Self::builtin`]，从属性的内容读
    pub(crate) fn builtin_in<'t>(itn: &'t Interners, a: &AttrData, name: &str) -> Option<&'t str> {
        match a {
            AttrData::Builtin { name: n, body, .. } if itn.sym_str(*n) == name => Some(itn.sym_str(*body)),
            _ => None,
        }
    }

    /// 建方言属性；`body` 含 `<` `>`，为 `""` 时没有正文
    pub fn attr(itn: &Interners, name: &str, body: &str) -> Attr {
        itn.attr(AttrData::Extended { name: itn.sym(name), params: Self::params(itn, body), ty: None })
    }

    /// 建方言类型，同 [`Self::attr`]
    pub fn ty(itn: &Interners, name: &str, body: &str) -> Ty {
        itn.ty(TypeData::Extended { name: itn.sym(name), params: Self::params(itn, body) })
    }

    /// 建内建属性；`body` 含 `<` `>`
    pub fn builtin_attr(itn: &Interners, name: &str, body: &str, ty: Option<Ty>) -> Attr {
        itn.attr(AttrData::Builtin { name: itn.sym(name), body: itn.sym(body), ty })
    }

    /// 字符串属性的内容
    pub fn str(itn: &Interners, a: Attr) -> Option<&str> {
        match itn.attr_data(a) {
            AttrData::Str { text, .. } => Some(itn.sym_str(*text)),
            _ => None,
        }
    }

    /// 内容为 `s` 的字符串属性
    pub fn str_attr(itn: &Interners, s: &str) -> Attr {
        itn.attr(AttrData::Str { text: itn.sym(s), ty: None })
    }

    /// 类型为 `ty` 的整数属性（`i1` 也存成整数，不是 `true` / `false`）
    pub fn int_attr(itn: &Interners, v: i64, ty: Ty) -> Attr {
        itn.attr(AttrData::Int { value: v, ty: Some(ty) })
    }

    /// 数组属性的各元素
    pub fn array(itn: &Interners, a: Attr) -> Option<&[Attr]> {
        match itn.attr_data(a) {
            AttrData::Array(xs) => Some(xs),
            _ => None,
        }
    }

    /// 换成类型 `ty`（`None` 为去掉类型）。整数、浮点按新类型换算（`1.5` 换成 `f32`、整数换成 `i1` 得 `true` / `false`），
    /// 按新类型读不出时只换类型；不带类型的属性原样
    pub fn retyped(itn: &Interners, a: Attr, ty: Option<Ty>) -> Attr {
        let mut data = itn.attr_data(a).clone();
        if let Some(t) = ty
            && let Some(v) = Scalar::of_data(itn, &data, t)
        {
            return v.into_attr(itn, t);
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
        itn.attr(data)
    }

    /// 布局属性：`strided<..>`、`affine_map<..>`
    pub fn is_layout(itn: &Interners, a: Attr) -> bool {
        matches!(itn.attr_data(a), AttrData::Builtin { name, .. } if matches!(itn.sym_str(*name), "strided" | "affine_map"))
    }

    /// 恒等的 `affine_map<..>`
    pub fn is_identity_map(itn: &Interners, a: Attr) -> bool {
        AffineMap::of(a, itn).is_some_and(|m| m.is_identity())
    }
}

// ---- 查询 ----

/// `struct(params)` 写法的方言属性的查询，实现在 [`Attr`] 上
pub trait StructParams {
    /// 各项（键，值的写法）；不是方言属性为 `None`
    fn struct_params(self, itn: &Interners) -> Option<Vec<(&str, &str)>>;

    /// 某一项的值的写法（如 `#llvm.memory_effects<.., argMem = read>` 的 `argMem` 为 `read`）
    fn struct_param<'i>(self, itn: &'i Interners, key: &str) -> Option<&'i str>;

    /// 有一项满足 `pred`（键，值的写法）；值是嵌套属性（`#名字<..>` 或省略名字的 `<..>`）时也往里找
    fn struct_any_param(self, itn: &Interners, pred: &dyn Fn(&str, &str) -> bool) -> bool;

    /// 值是嵌套属性的项 `key` 里的项 `inner`（如 `#llvm.blockaddress<.., tag = <id = 1>>` 的 tag 里的 id 为 `1`）
    fn struct_nested_param<'i>(self, itn: &'i Interners, key: &str, inner: &str) -> Option<&'i str>;
}

/// 正文（不含尖括号）的各项
fn items(body: &str) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    let mut rest = body.trim();
    while !rest.is_empty() {
        let (item, after) = split_top(rest).unwrap_or((rest, ""));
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
    items(body).into_iter().any(|(k, v)| pred(k, v) || nested(v).is_some_and(|b| any_in(b, pred)))
}

/// 方言属性的正文，不含尖括号
fn inner(itn: &Interners, a: Attr) -> Option<&str> {
    Body::text(itn, a)?.strip_prefix('<')?.strip_suffix('>')
}

impl StructParams for Attr {
    fn struct_params(self, itn: &Interners) -> Option<Vec<(&str, &str)>> {
        inner(itn, self).map(items)
    }

    fn struct_param<'i>(self, itn: &'i Interners, key: &str) -> Option<&'i str> {
        self.struct_params(itn)?.into_iter().find(|(k, _)| *k == key).map(|(_, v)| v)
    }

    fn struct_any_param(self, itn: &Interners, pred: &dyn Fn(&str, &str) -> bool) -> bool {
        inner(itn, self).is_some_and(|b| any_in(b, pred))
    }

    fn struct_nested_param<'i>(self, itn: &'i Interners, key: &str, inner: &str) -> Option<&'i str> {
        let v = self.struct_param(itn, key)?;
        items(nested(v)?).into_iter().find(|(k, _)| *k == inner).map(|(_, v)| v)
    }
}

/// fastmath 属性的查询，实现在 [`Attr`] 上
pub trait FastMathFlags {
    /// 含标志 `flag`（`nnan`、`contract` 等；写成 `fast` 时都含）；不是 fastmath 属性为假
    fn fastmath_flag(self, itn: &Interners, flag: &str) -> bool;
}

impl FastMathFlags for Attr {
    fn fastmath_flag(self, itn: &Interners, flag: &str) -> bool {
        let Some(body) = Body::of(itn, self, "arith.fastmath").or_else(|| Body::of(itn, self, "llvm.fastmath")) else { return false };
        let inner = body.strip_prefix('<').and_then(|b| b.strip_suffix('>'));
        inner.is_some_and(|b| b.split(',').map(str::trim).any(|f| f == flag || f == "fast"))
    }
}

/// `#arith.fastmath<..>` / `#llvm.fastmath<..>` 的体按 MLIR 位枚举的打印规范：标志按声明顺序（分隔符 arith `,`、llvm `, `），全有写 `fast`，
/// 全无写 `none`。已经规范（或不是这两个属性、写法不认识）时为 `None`
pub(crate) fn fastmath_body(name: &str, body: &str) -> Option<String> {
    const FLAGS: [&str; 7] = ["reassoc", "nnan", "ninf", "nsz", "arcp", "contract", "afn"];
    if name != "arith.fastmath" && name != "llvm.fastmath" {
        return None;
    }
    let inner = body.strip_prefix('<')?.strip_suffix('>')?;
    let mut bits = 0u8;
    for w in inner.split(',').map(str::trim) {
        bits |= match w {
            "fast" => 0x7f,
            "none" => 0,
            w => 1 << FLAGS.iter().position(|f| *f == w)?,
        };
    }
    let out = match bits {
        0x7f => String::from("<fast>"),
        0 => String::from("<none>"),
        // 分隔符随方言：arith 写 `,`，llvm 写 `, `
        _ => format!("<{}>", FLAGS.iter().enumerate().filter(|(i, _)| bits & (1 << i) != 0).map(|(_, f)| *f).collect::<Vec<_>>().join(if name == "llvm.fastmath" { ", " } else { "," })),
    };
    (out != body).then_some(out)
}

#[cfg(test)]
mod tests {
    use mlircontext::{Attr, AttrData, Interners, Ty};

    use super::Body;

    #[test]
    fn dialect_bodies() {
        let itn = Interners::default();
        let (a, bare) = (Body::attr(&itn, "gpu.kind", "<\"a\\n\", 1>"), Body::attr(&itn, "gpu.kind", ""));
        assert_eq!((Body::of(&itn, a, "gpu.kind"), Body::name(&itn, a)), (Some("<\"a\\n\", 1>"), Some("gpu.kind")));
        assert_eq!((Body::of(&itn, bare, "gpu.kind"), Body::text(&itn, bare)), (Some(""), Some("")));
        assert_eq!((Body::of(&itn, a, "gpu.other"), Body::text(&itn, Attr::UNIT), Body::builtin(&itn, a, "gpu.kind")), (None, None, None));
        let t = Body::ty(&itn, "llvm.ptr", "<3>");
        assert_eq!((Body::of_ty(&itn, t, "llvm.ptr"), Body::text_ty(&itn, t)), (Some("<3>"), Some("<3>")));
        assert_eq!((Body::of_ty(&itn, t, "llvm.array"), Body::text_ty(&itn, Ty::I32)), (None, None));
    }

    #[test]
    fn retyping() {
        let itn = Interners::default();
        let bare = itn.attr(AttrData::int(255, None));
        assert_eq!(Body::retyped(&itn, bare, Some(Ty::I8)), Body::int_attr(&itn, -1, Ty::I8));
        assert_eq!(Body::retyped(&itn, bare, Some(Ty::I1)), itn.attr(AttrData::Bool(true)));
        assert_eq!(Body::retyped(&itn, Body::int_attr(&itn, 255, Ty::I32), None), bare);
        // 读不成的只换类型；没有类型的原样
        assert_eq!(Body::retyped(&itn, bare, Some(Ty::NONE)), Body::int_attr(&itn, 255, Ty::NONE));
        assert_eq!(Body::retyped(&itn, Attr::UNIT, Some(Ty::I8)), Attr::UNIT);
    }

    #[test]
    fn layouts() {
        let itn = Interners::default();
        let map = |body| Body::builtin_attr(&itn, "affine_map", body, None);
        let (id, swap) = (map("<(d0, d1) -> (d0, d1)>"), map("<(d0, d1) -> (d1, d0)>"));
        assert!(Body::is_layout(&itn, id) && Body::is_identity_map(&itn, id));
        assert!(Body::is_layout(&itn, swap) && !Body::is_identity_map(&itn, swap));
        let strided = Body::builtin_attr(&itn, "strided", "<[1]>", None);
        assert!(Body::is_layout(&itn, strided) && !Body::is_identity_map(&itn, strided));
        assert!(!Body::is_layout(&itn, Attr::UNIT));
    }
}
