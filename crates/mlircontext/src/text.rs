//! The IR's values as text (`Display`), moved from mlirformat by `scripts/restructure/mlircontext_values.py`

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::{self, Display, Formatter, Write};

use crate::{Attribute, Dim, Extended, FloatKind, FunctionType, NamedAttr, Shaped, ShapedKind, Signedness, Type};

// ---- from printer ----

pub struct Sep<'x, T>(pub &'x [T], pub &'x str);

impl<T: Display> Display for Sep<'_, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for (i, x) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(self.1)?;
            }
            x.fmt(f)?;
        }
        Ok(())
    }
}

impl Display for NamedAttr<'_> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)?;
        // `x = unit` is `x`
        match &self.value {
            None | Some(Attribute::Unit) => Ok(()),
            Some(v) => write!(f, " = {v}"),
        }
    }
}

pub struct Signature<'s, 'a>(pub &'s [Type<'a>], pub &'s [Type<'a>]);

impl Display for Signature<'_, '_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "({}) -> ", Sep(self.0, ", "))?;
        match self.1 {
            [t] if !matches!(t, Type::Function(_)) => t.fmt(f),
            ts => write!(f, "({})", Sep(ts, ", ")),
        }
    }
}

impl Display for FunctionType<'_> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Signature(&self.inputs, &self.results).fmt(f)
    }
}

impl Display for Dim {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Static(n) => write!(f, "{n}"),
            Self::Dynamic => f.write_str("?"),
            Self::Scalable(n) => write!(f, "[{n}]"),
        }
    }
}

impl Display for Shaped<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}<", self.kind)?;
        match &self.shape {
            None => f.write_str("*x")?,
            Some(dims) => dims.iter().try_for_each(|d| write!(f, "{d}x"))?,
        }
        self.elem.fmt(f)?;
        // as MLIR keeps a memref: no identity layout, no memory space 0, a strided layout's
        // offset 0 left out; its memory space without the integer's `i64`; a tensor's integer
        // encoding with it
        let memref = self.kind == ShapedKind::MemRef;
        let i64_or_none = |ty: &Option<Type<'_>>| matches!(ty, None | Some(Type::Integer { width: 64, signedness: Signedness::Signless }));
        for a in &self.extras {
            match a {
                _ if memref && a.is_identity_map() => {}
                Attribute::Int { value, ty } if memref && i64_or_none(ty) && value.value() == Some(0) => {}
                Attribute::Int { value, ty } if memref && i64_or_none(ty) => write!(f, ", {}", value.text(ty.as_ref()))?,
                Attribute::Int { value, ty: None } if !memref => write!(f, ", {} : i64", value.text(None))?,
                Attribute::Builtin { name, body, ty: None } if memref && name == "strided" => write!(f, ", strided{}", strided_body(body))?,
                a => write!(f, ", {a}")?,
            }
        }
        f.write_char('>')
    }
}

/// A strided layout's `<[..], offset: ..>` as MLIR's StridedLayoutAttr prints it: the strides
/// joined by `, `, the offset only where it is not 0
fn strided_body(body: &str) -> String {
    let canon = || -> Option<String> {
        let inner = body.trim().strip_prefix('<')?.strip_suffix('>')?.trim();
        let (strides, rest) = inner.strip_prefix('[')?.split_once(']')?;
        let strides: Vec<&str> = strides.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
        let rest = rest.trim();
        let offset = if rest.is_empty() { "0" } else { rest.strip_prefix(',')?.trim().strip_prefix("offset")?.trim().strip_prefix(':')?.trim() };
        Some(if offset == "0" { format!("<[{}]>", strides.join(", ")) } else { format!("<[{}], offset: {offset}>", strides.join(", ")) })
    };
    canon().unwrap_or_else(|| body.to_string())
}

impl Display for Extended<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)?;
        match &self.body {
            Some(b) => f.write_str(b),
            None if !self.params.is_empty() => write!(f, "<{}>", Sep(&self.params, ", ")),
            None => Ok(()),
        }
    }
}

impl Display for Type<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Integer { signedness, width } => write!(f, "{signedness}{width}"),
            Self::Float(k) => k.fmt(f),
            Self::Index => f.write_str("index"),
            Self::NoneType => f.write_str("none"),
            Self::Token => f.write_str("token"),
            Self::Complex(t) => write!(f, "complex<{t}>"),
            Self::Tuple(ts) => write!(f, "tuple<{}>", Sep(&ts[..], ", ")),
            Self::Function(ft) => ft.fmt(f),
            Self::Shaped(s) => s.fmt(f),
            Self::Extended(e) => write!(f, "!{e}"),
        }
    }
}

struct TySuffix<'x, 'a>(&'x Option<Type<'a>>);

impl Display for TySuffix<'_, '_> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.as_ref().map_or(Ok(()), |t| write!(f, " : {t}"))
    }
}

impl Display for Attribute<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unit => f.write_str("unit"),
            Self::Bool(b) => b.fmt(f),
            Self::Int { value, ty } => write!(f, "{}{}", value.text(ty.as_ref()), TySuffix(ty)),
            Self::Float { value, ty } => write!(f, "{}{}", value.text(), TySuffix(ty)),
            Self::Str { lit, ty } => write!(f, "\"{}\"{}", Escaped(lit), TySuffix(ty)),
            Self::Type(t) => t.fmt(f),
            Self::Array(xs) => {
                f.write_str("[")?;
                for (i, x) in xs.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    // 同 MLIR：数组元素里 i64 整数、f64 浮点不写类型
                    match x {
                        Self::Int { value, ty: t @ Some(Type::Integer { signedness: Signedness::Signless, width: 64 }) } => f.write_str(&value.text(t.as_ref()))?,
                        Self::Float { value, ty: Some(Type::Float(FloatKind::F64)) } => f.write_str(&value.text())?,
                        x => x.fmt(f)?,
                    }
                }
                f.write_str("]")
            }
            Self::Dict(xs) => write!(f, "{{{}}}", Sep(xs, ", ")),
            Self::SymbolRef(path) => {
                for (i, s) in path.iter().enumerate() {
                    write!(f, "{}@{s}", if i > 0 { "::" } else { "" })?;
                }
                Ok(())
            }
            Self::DenseArray { ty, values } if values.is_empty() => write!(f, "array<{ty}>"),
            Self::DenseArray { ty, values } => {
                write!(f, "array<{ty}: ")?;
                for (i, &v) in values.iter().enumerate() {
                    write!(f, "{}{}", if i > 0 { ", " } else { "" }, Attribute::dense_elem(ty, v))?;
                }
                f.write_str(">")
            }
            Self::Builtin { name, body, ty } => write!(f, "{name}{body}{}", TySuffix(ty)),
            Self::Extended { ext, ty } => write!(f, "#{ext}{}", TySuffix(ty)),
        }
    }
}

/// 字符串字面量（存的是原文，转义未展开）按 MLIR 的写法重写（`llvm::printEscapedString`）：先展开 `\n`、`\t`、
/// `\"`、`\\`、`\XX`，再把 `\` 写成 `\\`、可打印且不是 `"` 的字节原样写、其余写成 `\XX`（大写十六进制）
struct Escaped<'s>(&'s str);

impl Display for Escaped<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let b = self.0.as_bytes();
        // 常见情形：没有反斜杠、全是可打印 ASCII 且没有 `"`，原样写
        if b.iter().all(|&c| (0x20..0x7f).contains(&c) && c != b'\\' && c != b'"') {
            return f.write_str(self.0);
        }
        let hex = |c: u8| -> Option<u8> { (c as char).to_digit(16).map(|d| d as u8) };
        let mut i = 0;
        while i < b.len() {
            let mut c = b[i];
            i += 1;
            if c == b'\\' && i < b.len() {
                let n = b[i];
                i += 1;
                c = match n {
                    b'n' => b'\n',
                    b't' => b'\t',
                    b'"' => b'"',
                    b'\\' => b'\\',
                    _ => match (hex(n), b.get(i).copied().and_then(hex)) {
                        (Some(h), Some(l)) => {
                            i += 1;
                            (h << 4) | l
                        }
                        _ => {
                            i -= 1;
                            b'\\'
                        }
                    },
                };
            }
            match c {
                b'\\' => f.write_str("\\\\")?,
                0x20..=0x7e if c != b'"' => write!(f, "{}", c as char)?,
                _ => write!(f, "\\{c:02X}")?,
            }
        }
        Ok(())
    }
}

pub struct Untyped<'s, 'a>(pub &'s Attribute<'a>);

impl Display for Untyped<'_, '_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            Attribute::Int { value, ty } => f.write_str(&value.text(ty.as_ref())),
            Attribute::Float { value, .. } => f.write_str(&value.text()),
            Attribute::Str { lit, .. } => write!(f, "\"{}\"", Escaped(lit)),
            Attribute::Builtin { name, body, .. } => write!(f, "{name}{body}"),
            Attribute::Extended { ext, .. } => write!(f, "#{ext}"),
            other => other.fmt(f),
        }
    }
}
