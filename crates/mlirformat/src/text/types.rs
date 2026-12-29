//! 类型的写法：只认句柄 [`Ty`] 与驻留表，内容取自 [`TypeData`]，不经过结构化的旧类型。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

use mlircontext::{Attr, Attribute, Dim, Interners, ShapedKind, Signedness, Ty, Type, TypeData};

use super::Printer;

impl Printer<'_> {
    /// 类型 `t` 的写法
    pub fn type_text(itn: &Interners, t: Ty) -> String {
        let mut out = String::new();
        write_type(&mut out, itn, t);
        out
    }

    /// 以 `, ` 分隔的各类型
    pub fn types_text(itn: &Interners, ts: impl IntoIterator<Item = Ty>) -> String {
        let mut out = String::new();
        write_types(&mut out, itn, ts);
        out
    }

    /// 结果类型：恰有一个且不是函数类型时不加括号，其余 `(A, B)`
    pub fn results_text(itn: &Interners, results: &[Ty]) -> String {
        let mut out = String::new();
        write_results(&mut out, itn, results);
        out
    }

    /// 函数类型 `(A, B) -> C`：恰有一个结果且它不是函数类型时不加括号
    pub fn signature_text(itn: &Interners, inputs: &[Ty], results: &[Ty]) -> String {
        let mut out = String::new();
        write_signature(&mut out, itn, inputs, results);
        out
    }
}

// 写进 `String` 不会失败：`write!` 的结果不用看

fn write_types(out: &mut String, itn: &Interners, ts: impl IntoIterator<Item = Ty>) {
    for (i, t) in ts.into_iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        write_type(out, itn, t);
    }
}

fn write_signature(out: &mut String, itn: &Interners, inputs: &[Ty], results: &[Ty]) {
    out.push('(');
    write_types(out, itn, inputs.iter().copied());
    out.push_str(") -> ");
    write_results(out, itn, results);
}

fn write_results(out: &mut String, itn: &Interners, results: &[Ty]) {
    match results {
        [t] if !matches!(itn.ty_data(*t), TypeData::Function { .. }) => write_type(out, itn, *t),
        ts => {
            out.push('(');
            write_types(out, itn, ts.iter().copied());
            out.push(')');
        }
    }
}

fn write_type(out: &mut String, itn: &Interners, t: Ty) {
    match itn.ty_data(t) {
        TypeData::Integer { signedness, width } => _ = write!(out, "{signedness}{width}"),
        TypeData::Float(k) => _ = write!(out, "{k}"),
        TypeData::Index => out.push_str("index"),
        TypeData::NoneType => out.push_str("none"),
        TypeData::Token => out.push_str("token"),
        TypeData::Complex(t) => {
            out.push_str("complex<");
            write_type(out, itn, *t);
            out.push('>');
        }
        TypeData::Tuple(ts) => {
            out.push_str("tuple<");
            write_types(out, itn, ts.iter().copied());
            out.push('>');
        }
        TypeData::Function { inputs, results } => write_signature(out, itn, inputs, results),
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
            write_type(out, itn, *elem);
            write_extras(out, itn, *kind, extras);
            out.push('>');
        }
        TypeData::Extended { name, body, params } => {
            _ = write!(out, "!{}", itn.sym_str(*name));
            match body {
                Some(b) => out.push_str(itn.sym_str(*b)),
                None if !params.is_empty() => {
                    out.push('<');
                    for (i, &a) in params.iter().enumerate() {
                        _ = write!(out, "{}{}", if i > 0 { ", " } else { "" }, itn.legacy_attr(a));
                    }
                    out.push('>');
                }
                None => {}
            }
        }
    }
}

/// 布局、内存空间、编码，写法同 MLIR：memref 不写恒等布局与内存空间 0，内存空间的整数不带 `i64`；tensor 的整数编码要带
fn write_extras(out: &mut String, itn: &Interners, kind: ShapedKind, extras: &[Attr]) {
    let memref = kind == ShapedKind::MemRef;
    let i64_or_none = |ty: &Option<Type<'_>>| matches!(ty, None | Some(Type::Integer { width: 64, signedness: Signedness::Signless }));
    for &a in extras {
        _ = match itn.legacy_attr(a) {
            a if memref && a.is_identity_map() => continue,
            Attribute::Int { value, ty } if memref && i64_or_none(ty) => match value.value() {
                Some(0) => continue,
                _ => write!(out, ", {}", value.text(ty.as_ref())),
            },
            Attribute::Int { value, ty: None } if !memref => write!(out, ", {} : i64", value.text(None)),
            Attribute::Builtin { name, body, ty: None } if memref && name == "strided" => write!(out, ", strided{}", strided_body(body)),
            a => write!(out, ", {a}"),
        };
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

#[cfg(test)]
mod tests {
    use super::*;

    /// 写出的文字读回来是同一个句柄；MLIR 省掉的（恒等布局、内存空间 0、偏移 0）与要补的（编码的 `i64`）按它的写法
    #[test]
    fn canonical_text() {
        let itn = Interners::default();
        let ty = |s: &str| crate::parse_type(&itn, s).unwrap();
        for s in [
            "si8", "ui16", "f8E4M3FN", "none", "complex<f32>", "tuple<i32, tuple<>>", "vector<2x[4]xf32>", "tensor<*xf32>", "tensor<?x3xindex>",
            "memref<4xf32, strided<[?], offset: ?>, 3>", "memref<2x2xf32, affine_map<(d0, d1) -> (d1, d0)>>", "!llvm.ptr<3>", "!llvm.struct<(i32, ptr)>",
            "() -> ()", "(i32, f32) -> i1", "(i32) -> (i1, i2)", "(i32) -> (() -> i1)",
        ] {
            let t = ty(s);
            assert_eq!(Printer::type_text(&itn, t), s);
            assert_eq!(ty(&Printer::type_text(&itn, t)), t);
        }
        for (s, want) in [
            ("memref<4xf32, affine_map<(d0) -> (d0)>, 0>", "memref<4xf32>"),
            ("memref<4xf32, strided<[2], offset: 0>>", "memref<4xf32, strided<[2]>>"),
            ("tensor<4xf32, 1>", "tensor<4xf32, 1 : i64>"),
        ] {
            assert_eq!(Printer::type_text(&itn, ty(s)), want);
        }
        assert_eq!((Printer::results_text(&itn, &[]), Printer::results_text(&itn, &[Ty::I1]), Printer::results_text(&itn, &[ty("() -> i1")])), ("()".into(), "i1".into(), "(() -> i1)".into()));
    }
}
