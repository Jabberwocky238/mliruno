//! 属性、类型、字符串的写法：从句柄直接写成文字，内容取自 [`Context`](mlircontext::Context)。

use alloc::borrow::Cow;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

use mlircontext::{Attr, AttrData, Dim, Context, ShapedKind, Sym, Syntax, Ty, TypeData};
use crate::alias::Mark;
use crate::{ApFloat, ApInt, Cursor, Printer, Scalar};
use crate::AffineMap;

// ---- 属性 ----

impl Printer<'_> {
    /// 属性的完整文字，别名不用
    pub fn attr_text(ctx: &Context, a: Attr) -> String {
        Printer::plain(ctx, Printer::attr(ctx, a))
    }

    /// 同 [`attr_text`](Self::attr_text)，不写最外层自带的 `: type`
    pub fn attr_untyped(ctx: &Context, a: Attr) -> String {
        Printer::plain(ctx, Printer::attr_bare(ctx, a))
    }

    /// 打印 op、类型、属性时用：能取别名的属性留下标记（见 `alias.rs`）；拿文字去报错、比较的用 [`attr_text`](Self::attr_text)
    pub fn attr(ctx: &Context, a: Attr) -> String {
        let mut out = String::new();
        Printer::write_attr(&mut out, ctx, a);
        out
    }

    /// 同 [`attr`](Self::attr)，不写最外层自带的 `: type`
    pub fn attr_bare(ctx: &Context, a: Attr) -> String {
        let mut out = String::new();
        Printer::write_untyped(&mut out, ctx, a);
        out
    }

    /// 打印时带名字的属性：`x = v`，单元属性只写 `x`
    pub fn named(ctx: &Context, n: Sym, a: Attr) -> String {
        let mut out = String::new();
        Printer::write_named(&mut out, ctx, [(ctx.sym_str(n), a)]);
        out
    }

    /// 字符串字面量 `"..."`，转义同 MLIR（`llvm::printEscapedString`）
    pub fn quoted(s: &str) -> String {
        let mut out = String::with_capacity(s.len() + 2);
        Printer::write_quoted(&mut out, s);
        out
    }
}

// 写进 `String` 不会失败：`write!` 的结果不用看

impl Printer<'_> {
    /// `a = v, b`：以 `, ` 分隔的带名字的属性
    pub(crate) fn write_named<'x>(out: &mut String, ctx: &Context, items: impl IntoIterator<Item = (&'x str, Attr)>) {
        for (i, (n, a)) in items.into_iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            // 同 MLIR：不是 bare-id 的名字才加引号
            if Cursor::is_bare_id(n) { out.push_str(n) } else { Printer::write_quoted(out, n) }
            if a != Attr::UNIT {
                out.push_str(" = ");
                Printer::write_attr(out, ctx, a);
            }
        }
    }

    pub(crate) fn write_attr(out: &mut String, ctx: &Context, a: Attr) {
        Printer::write_untyped(out, ctx, a);
        let data = ctx.attr_data(a);
        // `true` / `false` 不写 `i1`
        if !matches!(data, AttrData::Bool(_))
            && let Some(t) = data.own_type()
        {
            out.push_str(" : ");
            Printer::write_type(out, ctx, t);
        }
    }

    pub(crate) fn write_untyped(out: &mut String, ctx: &Context, a: Attr) {
        let bare = match ctx.attr_data(a) {
            AttrData::Builtin { name, .. } | AttrData::Extended { name, .. } if ctx.alias(*name).is_none() => None,
            AttrData::Builtin { ty: None, .. } | AttrData::Extended { ty: None, .. } => Some(a),
            // 别名只代表属性自己，后面的类型照写
            AttrData::Builtin { name, body, .. } => Some(ctx.attr(AttrData::Builtin { name: *name, body: *body, ty: None })),
            AttrData::Extended { name, params, .. } => Some(ctx.attr(AttrData::Extended { name: *name, params: params.clone(), ty: None })),
            _ => None,
        };
        match bare {
            Some(a) => Mark::Attr.put_attr(out, a),
            None => Printer::write_body(out, ctx, a),
        }
    }

    /// 属性自己的正文，不带类型；里面嵌套的能取别名的留标记
    pub(crate) fn write_body(out: &mut String, ctx: &Context, a: Attr) {
        let data = ctx.attr_data(a);
        match data {
            AttrData::Unit => out.push_str("unit"),
            AttrData::Bool(b) => _ = write!(out, "{b}"),
            AttrData::Int { value, .. } => _ = write!(out, "{value}"),
            AttrData::WideInt { .. } => out.push_str(&ApInt::text(ctx, data).unwrap_or_default()),
            AttrData::Float { kind, bits, .. } => out.push_str(&ApFloat::text(*kind, *bits)),
            AttrData::Str { text, .. } => Printer::write_quoted(out, ctx.sym_str(*text)),
            AttrData::Type(t) => Printer::write_type(out, ctx, *t),
            AttrData::Array(xs) => {
                out.push('[');
                for (i, &x) in xs.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    // 同 MLIR：数组元素里 i64 整数、f64 浮点不写类型
                    match ctx.attr_data(x) {
                        AttrData::Int { ty: Some(Ty::I64), .. } | AttrData::WideInt { ty: Some(Ty::I64), .. } | AttrData::Float { ty: Some(Ty::F64), .. } => Printer::write_untyped(out, ctx, x),
                        _ => Printer::write_attr(out, ctx, x),
                    }
                }
                out.push(']');
            }
            AttrData::Dict(xs) => {
                out.push('{');
                Printer::write_named(out, ctx, xs.iter().map(|&(n, v)| (ctx.sym_str(n), v)));
                out.push('}');
            }
            AttrData::SymbolRef(path) => {
                for (i, &s) in path.iter().enumerate() {
                    out.push_str(if i > 0 { "::@" } else { "@" });
                    let name = ctx.sym_str(s);
                    // 能不加引号读回来的不加
                    if !name.is_empty() && name.bytes().all(Cursor::is_suffix) { out.push_str(name) } else { Printer::write_quoted(out, name) }
                }
            }
            AttrData::DenseArray { elem, values } => {
                out.push_str("array<");
                Printer::write_type(out, ctx, *elem);
                for (i, &v) in values.iter().enumerate() {
                    out.push_str(if i > 0 { ", " } else { ": " });
                    out.push_str(&Scalar::dense_elem(ctx, *elem, v));
                }
                out.push('>');
            }
            AttrData::Builtin { name, body, .. } => {
                let (name, body) = (ctx.sym_str(*name), ctx.sym_str(*body));
                out.push_str(name);
                // 只有位置里面会嵌套属性；其余的（`dense<..>` 等）可以很长，不查
                if name == "loc" { Printer::write_raw(out, ctx, body) } else { out.push_str(body) }
            }
            AttrData::Extended { name, params, .. } => Printer::write_extended(out, ctx, '#', *name, params, ctx.attr_syntax(*name)),
        }
    }

    /// 方言属性、方言类型。登记过写法的，名字之后的文字整个在 `<..>` 里（或没有）时写 `#gpu.address_space<global>`，否则写
    /// `#gpu<dim x>`（MLIR 的 `printDialectSymbol`）
    fn write_extended(out: &mut String, ctx: &Context, sigil: char, name: Sym, params: &[Attr], syntax: Option<&Syntax>) {
        let name = ctx.sym_str(name);
        out.push(sigil);
        let Some(x) = syntax else {
            out.push_str(name);
            return Printer::write_params(out, ctx, params);
        };
        let mut text = String::new();
        (x.print)(ctx, params, &mut text);
        if text.is_empty() || (text.starts_with('<') && Cursor::closes_at_end(ctx, &text)) {
            out.push_str(name);
            out.push_str(&text);
        } else {
            let (ns, mnemonic) = name.split_once('.').unwrap_or((name, ""));
            _ = write!(out, "{ns}<{mnemonic}{text}>");
        }
    }

    /// 方言属性、方言类型名字后面的部分：恰有一项不带类型的字符串时它就是正文原文，否则写 `<参数, ..>`；没有参数不写
    pub(crate) fn write_params(out: &mut String, ctx: &Context, params: &[Attr]) {
        match params {
            [] => return,
            [p] => {
                if let AttrData::Str { text, ty: None } = ctx.attr_data(*p) {
                    return Printer::write_raw(out, ctx, ctx.sym_str(*text));
                }
            }
            _ => {}
        }
        for (i, &p) in params.iter().enumerate() {
            out.push_str(if i > 0 { ", " } else { "<" });
            Printer::write_attr(out, ctx, p);
        }
        out.push('>');
    }
}

// ---- 字符串 ----

/// 转义展开后不属于合法 UTF-8 的字节 `b`（总是 ≥ 0x80）存成字符 `RAW + b`
const RAW: u32 = 0x10_FF00;

impl Printer<'_> {
    fn raw_char(b: u8) -> char {
        char::from_u32(RAW + u32::from(b)).unwrap_or(char::REPLACEMENT_CHARACTER)
    }

    /// `c` 是 [`Printer::raw_char`] 存的字节时取回它
    fn raw_byte(c: char) -> Option<u8> {
        u32::from(c).checked_sub(RAW + 0x80).and_then(|k| u8::try_from(k + 0x80).ok())
    }

    pub(crate) fn write_quoted(out: &mut String, s: &str) {
        out.push('"');
        // 常见情形：全是可打印 ASCII，没有反斜杠与 `"`，原样写
        if s.bytes().all(|c| (0x20..0x7f).contains(&c) && c != b'\\' && c != b'"') {
            out.push_str(s);
        } else {
            for c in s.chars() {
                match Printer::raw_byte(c) {
                    Some(b) => Printer::write_escaped(out, b),
                    None => c.encode_utf8(&mut [0; 4]).bytes().for_each(|b| Printer::write_escaped(out, b)),
                }
            }
        }
        out.push('"');
    }

    /// 字符串里的一个字节：`\` 写成 `\\`，可打印且不是 `"` 的原样写，其余写成 `\XX`（大写十六进制）
    fn write_escaped(out: &mut String, b: u8) {
        match b {
            b'\\' => out.push_str("\\\\"),
            0x20..=0x7e if b != b'"' => out.push(char::from(b)),
            _ => _ = write!(out, "\\{b:02X}"),
        }
    }

    /// 展开字面量（不含引号）里的 `\n`、`\t`、`\"`、`\\`、`\XX`；别的 `\` 原样留着。[`Printer::quoted`] 写回同样的字节
    pub(crate) fn unescape(raw: &str) -> Cow<'_, str> {
        let b = raw.as_bytes();
        // 0xF4 是原文里 `RAW` 一段字符的首字节：这些字符也要逐字节存，才不与转义出的字节相混
        if !b.iter().any(|&c| c == b'\\' || c == 0xf4) {
            return Cow::Borrowed(raw);
        }
        let hex = |i: usize| b.get(i).and_then(|&c| char::from(c).to_digit(16)).map(|d| d as u8);
        let mut bytes = Vec::with_capacity(b.len());
        let mut i = 0;
        while let Some(&c) = b.get(i) {
            let (byte, used) = match (c, b.get(i + 1)) {
                (b'\\', Some(b'n')) => (b'\n', 2),
                (b'\\', Some(b't')) => (b'\t', 2),
                (b'\\', Some(&n @ (b'"' | b'\\'))) => (n, 2),
                (b'\\', _) => match (hex(i + 1), hex(i + 2)) {
                    (Some(h), Some(l)) => (h << 4 | l, 3),
                    _ => (c, 1),
                },
                _ => (c, 1),
            };
            bytes.push(byte);
            i += used;
        }
        let mut out = String::with_capacity(bytes.len());
        for chunk in bytes.utf8_chunks() {
            for c in chunk.valid().chars() {
                match Printer::raw_byte(c) {
                    Some(_) => out.extend(c.encode_utf8(&mut [0; 4]).bytes().map(Printer::raw_char)),
                    None => out.push(c),
                }
            }
            out.extend(chunk.invalid().iter().map(|&b| Printer::raw_char(b)));
        }
        Cow::Owned(out)
    }
}

// ---- 类型 ----

impl Printer<'_> {
    /// 类型 `t` 的写法
    pub fn type_text(ctx: &Context, t: Ty) -> String {
        Printer::plain(ctx, Printer::ty(ctx, t))
    }

    /// 打印时类型的写法：里面能取别名的属性留下标记（同 [`attr`](Self::attr)），下面几个也是
    pub fn ty(ctx: &Context, t: Ty) -> String {
        let mut out = String::new();
        Printer::write_type(&mut out, ctx, t);
        out
    }

    /// 以 `, ` 分隔的各类型
    pub fn tys(ctx: &Context, ts: impl IntoIterator<Item = Ty>) -> String {
        let mut out = String::new();
        Printer::write_types(&mut out, ctx, ts);
        out
    }

    /// 结果类型：恰有一个且不是函数类型时不加括号，其余 `(A, B)`
    pub fn results(ctx: &Context, results: &[Ty]) -> String {
        let mut out = String::new();
        Printer::write_results(&mut out, ctx, results);
        out
    }

    /// 函数类型 `(A, B) -> C`：恰有一个结果且它不是函数类型时不加括号
    pub fn signature(ctx: &Context, inputs: &[Ty], results: &[Ty]) -> String {
        let mut out = String::new();
        Printer::write_signature(&mut out, ctx, inputs, results);
        out
    }
}

impl Printer<'_> {
    fn write_types(out: &mut String, ctx: &Context, ts: impl IntoIterator<Item = Ty>) {
        for (i, t) in ts.into_iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            Printer::write_type(out, ctx, t);
        }
    }

    pub(crate) fn write_signature(out: &mut String, ctx: &Context, inputs: &[Ty], results: &[Ty]) {
        out.push('(');
        Printer::write_types(out, ctx, inputs.iter().copied());
        out.push_str(") -> ");
        Printer::write_results(out, ctx, results);
    }

    fn write_results(out: &mut String, ctx: &Context, results: &[Ty]) {
        match results {
            [t] if !matches!(ctx.ty_data(*t), TypeData::Function { .. }) => Printer::write_type(out, ctx, *t),
            ts => {
                out.push('(');
                Printer::write_types(out, ctx, ts.iter().copied());
                out.push(')');
            }
        }
    }

    pub(crate) fn write_type(out: &mut String, ctx: &Context, t: Ty) {
        match ctx.ty_data(t) {
            TypeData::Integer { signedness, width } => _ = write!(out, "{signedness}{width}"),
            TypeData::Float(k) => _ = write!(out, "{k}"),
            TypeData::Index => out.push_str("index"),
            TypeData::NoneType => out.push_str("none"),
            TypeData::Token => out.push_str("token"),
            TypeData::Complex(t) => {
                out.push_str("complex<");
                Printer::write_type(out, ctx, *t);
                out.push('>');
            }
            TypeData::Tuple(ts) => {
                out.push_str("tuple<");
                Printer::write_types(out, ctx, ts.iter().copied());
                out.push('>');
            }
            TypeData::Function { inputs, results } => Printer::write_signature(out, ctx, inputs, results),
            TypeData::Shaped { kind, shape, elem, extras } => {
                _ = write!(out, "{kind}<");
                match shape {
                    None => out.push_str("*x"),
                    Some(dims) => {
                        for d in dims {
                            _ = match d {
                                Dim::Static(n) => write!(out, "{n}x"),
                                Dim::Dynamic => write!(out, "?x"),
                                Dim::Scalable(n) => write!(out, "[{n}]x"),
                            };
                        }
                    }
                }
                Printer::write_type(out, ctx, *elem);
                Printer::write_extras(out, ctx, *kind, extras);
                out.push('>');
            }
            TypeData::Extended { name, params } => Printer::write_extended(out, ctx, '!', *name, params, ctx.type_syntax(*name)),
        }
    }

    /// 布局、内存空间、编码，写法同 MLIR：memref 不写恒等布局与内存空间 0，内存空间的整数不带 `i64`；tensor 的整数编码要带
    fn write_extras(out: &mut String, ctx: &Context, kind: ShapedKind, extras: &[Attr]) {
        let memref = kind == ShapedKind::MemRef;
        for &a in extras {
            let data = ctx.attr_data(a);
            if memref && (matches!(data, AttrData::Int { value: 0, ty: None | Some(Ty::I64) }) || AffineMap::is_identity_attr(ctx, a)) {
                continue;
            }
            out.push_str(", ");
            match data {
                AttrData::Int { ty: None | Some(Ty::I64), .. } | AttrData::WideInt { ty: None | Some(Ty::I64), .. } if memref => Printer::write_untyped(out, ctx, a),
                AttrData::Int { ty: None, .. } | AttrData::WideInt { ty: None, .. } => {
                    Printer::write_untyped(out, ctx, a);
                    out.push_str(" : i64");
                }
                AttrData::Builtin { name, body, ty: None } if memref && ctx.sym_str(*name) == "strided" => {
                    out.push_str("strided");
                    out.push_str(&Printer::strided_body(ctx.sym_str(*body)));
                }
                _ => Printer::write_attr(out, ctx, a),
            }
        }
    }

    /// `strided` 布局的 `<[..], offset: ..>`，写法同 `StridedLayoutAttr`：步长以 `, ` 分隔，偏移为 0 时不写
    fn strided_body(body: &str) -> String {
        let canon = || -> Option<String> {
            let inner = body.trim().strip_prefix('<')?.strip_suffix('>')?.trim();
            let (strides, rest) = inner.strip_prefix('[')?.split_once(']')?;
            let strides: Vec<&str> = strides.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
            let rest = rest.trim();
            let offset = if rest.is_empty() { "0" } else { rest.strip_prefix(',')?.trim().strip_prefix("offset")?.trim().strip_prefix(':')?.trim() };
            Some(if offset == "0" { format!("<[{}]>", strides.join(", ")) } else { format!("<[{}], offset: {offset}>", strides.join(", ")) })
        };
        canon().unwrap_or_else(|| String::from(body))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 写出的文字读回来是同一个句柄；MLIR 省掉类型的地方照省
    #[test]
    fn canonical_attrs() {
        let ctx = Context::new();
        let attr = |s: &str| crate::Cursor::parse_attr(&ctx, s).unwrap_or_else(|e| panic!("{s}: {e}"));
        for s in [
            "unit", "true", "-5 : i64", "7 : index", "18446744073709551615 : ui64", "170141183460469231731687303715884105728 : ui128", "1.500000e+00 : f64", "0x7FC00000 : f32",
            "\"a\" : i32", "[1, 2.000000e+00, 3 : i32, true, unit]", "{a, b = 1 : i64}", "@a::@b", r#"@a::@"x y\22""#, "array<i32>", "array<i1: true, false>", "array<f32: 1.000000e+00>",
            "dense<1> : tensor<4xi32>", "affine_map<(d0) -> (d0)>", "#llvm.cconv<fastcc>", "#ub.poison", "tensor<4xf32>",
        ] {
            let a = attr(s);
            assert_eq!(Printer::attr_text(&ctx, a), s);
            assert_eq!(attr(&Printer::attr_text(&ctx, a)), a);
        }
        for (s, want) in [("5", "5 : i64"), ("{a = unit}", "{a}"), ("[1 : i64]", "[1]"), ("1 : i1", "true"), (r#"@"a"::@"b\n""#, r#"@a::@"b\0A""#), (r#"@"""#, r#"@"""#)] {
            assert_eq!(Printer::attr_text(&ctx, attr(s)), want);
        }
        assert_eq!(Printer::attr_untyped(&ctx, attr("5 : i32")), "5");
        assert_eq!((Printer::named(&ctx, ctx.sym("x"), Attr::UNIT), Printer::named(&ctx, ctx.sym("x"), attr("5"))), ("x".into(), "x = 5 : i64".into()));
        assert!(crate::Cursor::parse_attr(&ctx, "[1").is_err() && crate::Cursor::parse_attr(&ctx, "array<i32: x>").is_err());
    }

    /// 转义：存展开后的内容，写回同样的字节；同样的内容是同一个属性；非法 UTF-8 的字节不丢，也不与原文里的字符相混
    #[test]
    fn string_escapes() {
        for (raw, content, want) in [
            ("plain", "plain", "\"plain\""),
            (r"a\nb\t", "a\nb\t", r#""a\0Ab\09""#),
            (r#"\"\\"#, "\"\\", r#""\22\\""#),
            (r"\0a\e4\bd\a0", "\n你", r#""\0A\E4\BD\A0""#),
            ("你", "你", r#""\E4\BD\A0""#),
            (r"\q\0", r"\q\0", r#""\\q\\0""#),
            (r"\ff\80", "\u{10ffff}\u{10ff80}", r#""\FF\80""#),
            ("\u{10ffff}", "\u{10fff4}\u{10ff8f}\u{10ffbf}\u{10ffbf}", r#""\F4\8F\BF\BF""#),
        ] {
            assert_eq!(Printer::unescape(raw), content, "{raw}");
            assert_eq!(Printer::quoted(content), want, "{raw}");
            // 写出的再读回来内容不变
            assert_eq!(Printer::unescape(want.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap()), content, "{raw}");
        }
        let ctx = Context::new();
        assert_eq!(crate::Cursor::parse_attr(&ctx, r#""\0A""#), crate::Cursor::parse_attr(&ctx, r#""\n""#));
        assert_ne!(crate::Cursor::parse_attr(&ctx, r#""\0A""#), crate::Cursor::parse_attr(&ctx, r#""n""#));
    }

    /// 写出的文字读回来是同一个句柄；MLIR 省掉的（恒等布局、内存空间 0、偏移 0）与要补的（编码的 `i64`）按它的写法
    #[test]
    fn canonical_types() {
        let ctx = Context::new();
        let ty = |s: &str| crate::Cursor::parse_type(&ctx, s).unwrap();
        for s in [
            "si8", "ui16", "f8E4M3FN", "none", "complex<f32>", "tuple<i32, tuple<>>", "vector<2x[4]xf32>", "tensor<*xf32>", "tensor<?x3xindex>",
            "memref<4xf32, strided<[?], offset: ?>, 3>", "memref<2x2xf32, affine_map<(d0, d1) -> (d1, d0)>>", "!llvm.ptr<3>", "!llvm.struct<(i32, ptr)>",
            "() -> ()", "(i32, f32) -> i1", "(i32) -> (i1, i2)", "(i32) -> (() -> i1)",
        ] {
            let t = ty(s);
            assert_eq!(Printer::type_text(&ctx, t), s);
            assert_eq!(ty(&Printer::type_text(&ctx, t)), t);
        }
        for (s, want) in [
            ("memref<4xf32, affine_map<(d0) -> (d0)>, 0>", "memref<4xf32>"),
            ("memref<4xf32, strided<[2], offset: 0>>", "memref<4xf32, strided<[2]>>"),
            ("tensor<4xf32, 1>", "tensor<4xf32, 1 : i64>"),
        ] {
            assert_eq!(Printer::type_text(&ctx, ty(s)), want);
        }
        assert_eq!((Printer::results(&ctx, &[]), Printer::results(&ctx, &[Ty::I1]), Printer::results(&ctx, &[ty("() -> i1")])), ("()".into(), "i1".into(), "(() -> i1)".into()));
    }
}
