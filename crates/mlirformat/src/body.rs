//! 属性与类型的正文：方言属性 `#ns.名字<..>`、方言类型 `!ns.名字<..>`、内建属性 `dense<..>` 等的读取与建造。
//!
//! 方言属性、方言类型的正文连同 `<` `>` 原样存成唯一的一个字符串参数，没写正文的没有参数；都经 [`Body`] 读写。
//!
//! `struct(params)` 写法的正文逐项查见 [`StructParams`]，fastmath 标志见 [`FastMathFlags`]。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, AttrTrait, Dim, FloatKind, Interners, ShapedKind, Ty, TypeData};
use crate::{AffineMap, ApFloat, Const, Scalar};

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
    fn inner(itn: &Interners, a: Attr) -> Option<&str> {
        Body::text(itn, a)?.strip_prefix('<')?.strip_suffix('>')
    }
}

impl StructParams for Attr {
    fn struct_params(self, itn: &Interners) -> Option<Vec<(&str, &str)>> {
        Body::inner(itn, self).map(Body::items)
    }

    fn struct_param<'i>(self, itn: &'i Interners, key: &str) -> Option<&'i str> {
        self.struct_params(itn)?.into_iter().find(|(k, _)| *k == key).map(|(_, v)| v)
    }

    fn struct_any_param(self, itn: &Interners, pred: &dyn Fn(&str, &str) -> bool) -> bool {
        Body::inner(itn, self).is_some_and(|b| Body::any_in(b, pred))
    }

    fn struct_nested_param<'i>(self, itn: &'i Interners, key: &str, inner: &str) -> Option<&'i str> {
        let v = self.struct_param(itn, key)?;
        Body::items(Body::nested(v)?).into_iter().find(|(k, _)| *k == inner).map(|(_, v)| v)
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

impl Body {
    /// `#arith.fastmath<..>` / `#llvm.fastmath<..>` 的体按 MLIR 位枚举的打印规范：标志按声明顺序（分隔符 arith `,`、llvm `, `），全有写 `fast`，
    /// 全无写 `none`。已经规范（或不是这两个属性、写法不认识）时为 `None`
    pub(crate) fn fastmath(name: &str, body: &str) -> Option<String> {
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
    /// 方言属性缺省值的 `<..>` 体：宏在编译期按同样规则拼好放进 `default_body`，这里只给手写的 `Slot` 兜底
    pub(crate) fn wrapped(ns: &str, d: &str) -> String {
        match ns.split_once('<') {
            Some((_, mnemonic)) => format!("<{mnemonic} {d}>"),
            None if d.starts_with('<') => String::from(d),
            None => format!("<{d}>"),
        }
    }

    /// 名为 `name`、不带类型的方言属性的正文（没写正文为空串）
    pub(crate) fn untyped<'i>(itn: &'i Interners, a: Attr, name: &str) -> Option<&'i str> {
        match itn.attr_data(a) {
            AttrData::Extended { ty: None, .. } => Body::of(itn, a, name),
            _ => None,
        }
    }

    /// 方言类型 `!方言.名字<..>` 的名字（带方言前缀）；不是方言类型为 `None`
    pub(crate) fn name_ty(itn: &Interners, t: Ty) -> Option<&str> {
        match itn.ty_data(t) {
            TypeData::Extended { name, .. } => Some(itn.sym_str(*name)),
            _ => None,
        }
    }
}

// ---- 读入时的规整写法 ----

impl Body {
    /// `sparse<下标, 取值>` 的取值部分按元素类型规整（同 dense：浮点用 APFloat 写法、相同的合成 splat）；
    /// 取值不是一层列表或标量时不动
    pub(crate) fn sparse_values(itn: &Interners, body: &str, ty: Ty) -> Option<String> {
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
        let dense_ty = itn.ty(TypeData::Shaped { kind: ShapedKind::Tensor, shape: Some(Box::from([Dim::Static(n as i64)])), elem: itn.elem(ty), extras: Box::default() });
        let dense = Const::of(itn, Body::builtin_attr(itn, "dense", &format!("<{values}>"), Some(dense_ty)))?.into_attr(itn);
        let v = Body::builtin(itn, dense, "dense")?.strip_prefix('<')?.strip_suffix('>')?;
        let out = format!("<{indices}, {v}>");
        (out != body).then_some(out)
    }

    /// `dense_resource<"键">`：键是合法的 bare-id 时同 MLIR 不加引号（`dense_resource<blob1>`）。已经规范时为 `None`
    pub(crate) fn dense_resource(body: &str) -> Option<String> {
        let key = body.strip_prefix("<\"")?.strip_suffix("\">")?;
        Body::is_bare_id(key).then(|| format!("<{key}>"))
    }

    /// `!llvm.struct` / `array` / `func` 与 `#llvm.md_node` 的 body 按上游打印规整：空白（[`Body::llvm_ws`]），以及具名结构体体里对自己的
    /// 引用（[`Body::llvm_struct_self_refs`]）；本已规整时返回 `None`
    pub(crate) fn llvm(name: &str, body: &str) -> Option<String> {
        let ws = Body::llvm_ws(name, body);
        let refs = Body::llvm_struct_self_refs(name, ws.as_deref().unwrap_or(body));
        refs.or(ws)
    }

    /// 具名结构体的元素里有 llvm 不兼容的类型（`index`、tensor、memref 等）时，它本身也不兼容；上游打印体的元素时不兼容的类型
    /// 带方言前缀（`dispatchPrint`），所以体里对自己的引用写成 `!llvm.struct<"名">`。没有要改的为 `None`
    pub(crate) fn llvm_struct_self_refs(name: &str, body: &str) -> Option<String> {
        if name != "llvm.struct" {
            return None;
        }
        let inner = body.strip_prefix("<\"")?.strip_suffix('>')?;
        let (id, rest) = inner.split_once('"')?;
        let rest = rest.strip_prefix(", ")?;
        let (packed, rest) = match rest.strip_prefix("packed ") {
            Some(r) => ("packed ", r),
            None => ("", rest),
        };
        let elems_text = rest.strip_prefix('(')?.strip_suffix(')')?;
        // 顶层逗号切开
        let (mut elems, mut depth, mut quoted, mut start) = (Vec::new(), 0i32, false, 0);
        for (i, c) in elems_text.char_indices() {
            match c {
                '"' => quoted = !quoted,
                _ if quoted => {}
                '<' | '(' | '[' => depth += 1,
                '>' | ')' | ']' => depth -= 1,
                ',' if depth == 0 => {
                    elems.push(elems_text[start..i].trim());
                    start = i + 1;
                }
                _ => {}
            }
        }
        elems.push(elems_text[start..].trim());
        let incompatible = |e: &str| ["index", "tensor<", "memref<", "complex<", "tuple<", "none"].iter().any(|p| e.starts_with(p)) || (e.starts_with('!') && !e.starts_with("!llvm."));
        if !elems.iter().any(|e| incompatible(e)) {
            return None;
        }
        let me = format!("struct<\"{id}\">");
        if !elems.iter().any(|e| *e == me) {
            return None;
        }
        let out: Vec<String> = elems.iter().map(|e| if *e == me { format!("!llvm.{me}") } else { String::from(*e) }).collect();
        Some(format!("<\"{id}\", {packed}({})>", out.join(", ")))
    }

    /// 空白按上游打印规整：连续空白并成一个空格，括号内侧与逗号前不留空格，逗号后恰好一个空格（`(i32,i32)` → `(i32, i32)`，
    /// 同上游 `LLVMStructType` 的打印；字符串字面量里不动）；本已规整时返回 `None`
    pub(crate) fn llvm_ws(name: &str, body: &str) -> Option<String> {
        if !matches!(name, "llvm.struct" | "llvm.array" | "llvm.func" | "llvm.md_node") || !body.contains(['\n', '\t', '\r']) && !body.contains("  ") && !body.contains("( ") && !body.contains(" )") && !Body::tight_comma(body) {
            return None;
        }
        let mut out = String::with_capacity(body.len());
        let mut quoted = false;
        let mut pending = false;
        let mut prev = '\0';
        for c in body.chars() {
            if quoted {
                out.push(c);
                if c == '"' && prev != '\\' {
                    quoted = false;
                }
                prev = c;
                continue;
            }
            if c.is_whitespace() {
                pending = true;
                continue;
            }
            if pending && !matches!(out.chars().last(), Some('(' | '<' | '[' | ' ') | None) && !matches!(c, ')' | '>' | ']' | ',') {
                out.push(' ');
            }
            pending = false;
            if c == ',' {
                out.push_str(", ");
                prev = c;
                continue;
            }
            if c == '"' {
                quoted = true;
            }
            out.push(c);
            prev = c;
        }
        (out != body).then_some(out)
    }

    /// 有后面紧跟非空白的逗号（不看字符串字面量里的）
    pub(crate) fn tight_comma(body: &str) -> bool {
        let mut quoted = false;
        let mut prev = '\0';
        let mut it = body.chars().peekable();
        while let Some(c) = it.next() {
            if quoted {
                quoted = !(c == '"' && prev != '\\');
            } else if c == '"' {
                quoted = true;
            } else if c == ',' && it.peek().is_some_and(|n| !n.is_whitespace()) {
                return true;
            }
            prev = c;
        }
        false
    }

    /// `!quant.uniform<..>` 的体按 MLIR `printUniformQuantizedType` / `printUniformQuantizedPerAxisType` 的写法：存储类型的上下界
    /// 是缺省范围时省掉；scale 同浮点属性的写法；零点为 0 时省掉；逐轴参数用 `,` 分隔。写法不认识
    /// （如分块量化）或已经规范时为 `None`
    pub(crate) fn quant_uniform(name: &str, body: &str) -> Option<String> {
        if name != "quant.uniform" {
            return None;
        }
        let inner = body.strip_prefix('<')?.strip_suffix('>')?.trim();
        let (head, params) = Body::split_top(inner)?;
        // 存储类型（可带 `<min:max>`）
        let sname_end = head.find(|c| c == ':' || c == '<')?;
        let (storage, mut rest) = head.split_at(sname_end);
        let signed = storage.starts_with('i');
        let width: u32 = storage.get(1..)?.parse().ok()?;
        if !(storage.starts_with('i') || storage.starts_with('u')) || width == 0 || width > 64 {
            return None;
        }
        let mut storage = String::from(storage);
        if let Some(r) = rest.strip_prefix('<') {
            let (bounds, after) = r.split_once('>')?;
            let (lo, hi) = bounds.split_once(':')?;
            let (lo, hi): (i128, i128) = (lo.trim().parse().ok()?, hi.trim().parse().ok()?);
            let (dlo, dhi) = if signed { (-(1i128 << (width - 1)), (1i128 << (width - 1)) - 1) } else { (0, (1i128 << width) - 1) };
            if (lo, hi) != (dlo, dhi) {
                storage = format!("{storage}<{lo}:{hi}>");
            }
            rest = after;
        }
        let rest = rest.strip_prefix(':')?.trim();
        let params = params.trim();
        let out = if let Some((expressed, blocks)) = rest.split_once(":{") {
            // sub-channel：`{维:块大小, ..}` 与嵌套的参数表（上游 `UniformQuantizedSubChannelType` 的打印用 `, ` 分隔）
            let blocks = blocks.strip_suffix('}')?;
            let blocks = blocks
                .split(',')
                .map(|b| b.split_once(':').and_then(|(d, k)| Some(format!("{}:{}", d.trim().parse::<i64>().ok()?, k.trim().parse::<i64>().ok()?))))
                .collect::<Option<Vec<_>>>()?;
            format!("<{storage}:{}:{{{}}}, {}>", expressed.trim(), blocks.join(", "), Body::quant_nested(params)?)
        } else if let Some(list) = params.strip_prefix('{') {
            let list = list.strip_suffix('}')?;
            if list.contains('{') {
                return None;
            }
            let (expressed, axis) = rest.rsplit_once(':')?;
            let axis: i64 = axis.trim().parse().ok()?;
            let ps = list.split(',').map(Body::quant_param).collect::<Option<Vec<_>>>()?;
            format!("<{storage}:{}:{axis}, {{{}}}>", expressed.trim(), ps.join(","))
        } else {
            format!("<{storage}:{rest}, {}>", Body::quant_param(params)?)
        };
        (out != body).then_some(out)
    }

    /// sub-channel 的嵌套参数表：各层用 `, ` 分隔，叶子按 [`Body::quant_param`] 规整
    pub(crate) fn quant_nested(s: &str) -> Option<String> {
        let s = s.trim();
        let Some(inner) = s.strip_prefix('{') else { return Body::quant_param(s) };
        let mut rest = inner.strip_suffix('}')?;
        let mut parts = Vec::new();
        while let Some((a, b)) = Body::split_top(rest) {
            parts.push(Body::quant_nested(a)?);
            rest = b;
        }
        parts.push(Body::quant_nested(rest)?);
        Some(format!("{{{}}}", parts.join(", ")))
    }

    /// 量化参数 `scale[:zero_point]`
    pub(crate) fn quant_param(p: &str) -> Option<String> {
        let (scale, zp) = match p.trim().split_once(':') {
            Some((s, z)) => (s.trim(), z.trim().parse::<i64>().ok()?),
            None => (p.trim(), 0),
        };
        scale.parse::<f64>().ok()?;
        let s = Body::float_text(scale)?;
        Some(if zp == 0 { s } else { format!("{s}:{zp}") })
    }

    /// scale 的写法：同 MLIR `AsmPrinter::printFloat`（与 f64 浮点属性一样：6 位有效数字能还原时写 `5.000000e-01`，否则写全精度）
    pub(crate) fn float_text(lit: &str) -> Option<String> {
        ApFloat::parse(FloatKind::F64, lit).map(ApFloat::print)
    }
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
