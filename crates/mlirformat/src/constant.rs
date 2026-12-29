//! 常量的值：一个元素 [`Scalar`]，标量或稠密常量 [`Const`]；从属性读出、写回属性、`dense<..>` 的写法都在这里。
//!
//! 常量 op 的值（MLIR `ConstantLike`）：常量类 op 的结构体实现；[`ConstQuery`] 只经它取值（pass 层与方言层共用这一份）

use alloc::{format, vec};
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, Context, Op, Signedness, StaticSingleAssignment, Ty, TypeData, ValueId, ShapedKind};

use crate::{ApFloat, ApInt, Shaped, WideFloat, Cursor};
use crate::dialects::{arith, index, llvm};
#[cfg(feature = "dialect-x86")]
use crate::dialects::x86;

/// 一个元素的值
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scalar {
    Int(ApInt),
    Float(ApFloat),
    Complex(ApInt, ApInt),
    ComplexFloat(ApFloat, ApFloat),
    Wide(WideFloat),
}

impl Scalar {
    pub fn int(self) -> Option<ApInt> {
        match self {
            Scalar::Int(i) => Some(i),
            _ => None,
        }
    }

    pub fn float(self) -> Option<ApFloat> {
        match self {
            Scalar::Float(f) => Some(f),
            _ => None,
        }
    }

    fn complex(re: Scalar, im: Scalar) -> Option<Self> {
        match (re, im) {
            (Scalar::Int(a), Scalar::Int(b)) => Some(Scalar::Complex(a, b)),
            (Scalar::Float(a), Scalar::Float(b)) => Some(Scalar::ComplexFloat(a, b)),
            _ => None,
        }
    }

    fn parts(self) -> Option<[Scalar; 2]> {
        match self {
            Scalar::Complex(a, b) => Some([Scalar::Int(a), Scalar::Int(b)]),
            Scalar::ComplexFloat(a, b) => Some([Scalar::Float(a), Scalar::Float(b)]),
            _ => None,
        }
    }

    /// 类型 `ty` 的零
    pub fn zero(ctx: &Context, ty: Ty) -> Option<Self> {
        match ctx.ty_data(ty) {
            TypeData::Complex(part) => Self::complex(Self::zero(ctx, *part)?, Self::zero(ctx, *part)?),
            TypeData::Float(k) if WideFloat::wide(*k) => WideFloat::of(*k, 0.0).map(Scalar::Wide),
            TypeData::Float(k) => ApFloat::from_f64(*k, 0.0).map(Scalar::Float),
            _ => Shaped::int_width_of(ty, ctx).map(|(w, _)| Scalar::Int(ApInt::zero(w))),
        }
    }
}

/// 类型为 `ty` 的常量。`elements`：稠密的（`dense<..>`）；只有一个值时各元素都是它
#[derive(Debug, Clone, PartialEq)]
pub struct Const {
    pub ty: Ty,
    pub values: Vec<Scalar>,
    pub elements: bool,
}

impl Scalar {
    /// 类型为 `ty` 的元素的写法 `lit`（十进制、`0x` 位型、`true` / `false`、`(实部, 虚部)`）；读不出为 `None`
    pub fn parse(ctx: &Context, lit: &str, ty: Ty) -> Option<Self> {
        let lit = lit.trim();
        if let &TypeData::Complex(part) = ctx.ty_data(ty) {
            let (re, im) = lit.strip_prefix('(')?.strip_suffix(')')?.split_once(',')?;
            return Self::complex(Self::parse(ctx, re, part)?, Self::parse(ctx, im, part)?);
        }
        match ctx.ty_data(ty) {
            TypeData::Float(k) if WideFloat::wide(*k) => WideFloat::parse(*k, lit).map(Scalar::Wide),
            TypeData::Float(k) => {
                let f = if lit.starts_with("0x") || lit.contains(['.', 'e', 'E']) || lit.contains("inf") || lit.contains("nan") {
                    ApFloat::parse(*k, lit)?
                } else {
                    ApFloat::from_f64(*k, lit.parse::<f64>().ok()?)?
                };
                Some(Scalar::Float(f))
            }
            _ => {
                let (w, sign) = Shaped::int_width_of(ty, ctx)?;
                if w > ApInt::NARROW {
                    return Some(Scalar::Int(match lit {
                        "true" => ApInt::from_bits(w, 1),
                        "false" => ApInt::zero(w),
                        _ => match lit.strip_prefix("0x") {
                            Some(h) => ApInt::parse_hex(w, h)?,
                            None => ApInt::parse_decimal(w, lit)?,
                        },
                    }));
                }
                let v = match lit {
                    "true" => 1,
                    "false" => 0,
                    _ => match lit.strip_prefix("0x") {
                        Some(h) => u128::from_str_radix(h, 16).ok()? as i128,
                        None if sign == Signedness::Unsigned => lit.parse::<u128>().ok()? as i128,
                        // 有符号的写成了无符号数的，按位取：`2^128 - 1` 是 `-1`
                        None => lit.parse::<i128>().ok().or_else(|| lit.parse::<u128>().ok().map(|v| v as i128))?,
                    },
                };
                Some(Scalar::Int(ApInt::new(w, v)))
            }
        }
    }

    /// 类型为 `ty` 时的写法
    pub(crate) fn print(self, ctx: &Context, ty: Ty) -> String {
        if let Some([re, im]) = self.parts() {
            let part = Self::part(ctx, ty);
            return format!("({},{})", re.print(ctx, part), im.print(ctx, part));
        }
        match self {
            Scalar::Float(f) => f.print(),
            Scalar::Wide(w) => w.print(),
            Scalar::Int(i) => match Shaped::int_width_of(ty, ctx) {
                Some((1, _)) => String::from(if i.is_zero() { "false" } else { "true" }),
                Some((w, sign)) if w > ApInt::NARROW => i.to_decimal(sign != Signedness::Unsigned),
                Some((_, Signedness::Unsigned)) => format!("{}", i.unsigned()),
                _ => format!("{}", i.signed()),
            },
            Scalar::Complex(..) | Scalar::ComplexFloat(..) => unreachable!("已按两部分写"),
        }
    }

    /// 复数类型的部分的类型，其余类型就是它自己
    fn part(ctx: &Context, ty: Ty) -> Ty {
        match ctx.ty_data(ty) {
            TypeData::Complex(p) => *p,
            _ => ty,
        }
    }

    /// 整数、浮点内容 `d` 按类型 `ty` 读成的标量：浮点类型按数值换算（同一格式的原样），整数类型截到它的位宽；读不出为 `None`
    pub(crate) fn of_data(ctx: &Context, d: &AttrData, ty: Ty) -> Option<Self> {
        let float = match ctx.ty_data(ty) {
            TypeData::Float(k) => Some(*k),
            _ => None,
        };
        let x = match (d, float) {
            (AttrData::Int { .. } | AttrData::WideInt { .. }, None) => return ApInt::of_data(d, Shaped::int_width_of(ty, ctx)?.0).map(Scalar::Int),
            (AttrData::Int { .. } | AttrData::WideInt { .. }, Some(_)) => ApInt::wide_value(d)? as f64,
            (&AttrData::Float { kind, bits, .. }, Some(k)) => {
                let v = if WideFloat::wide(kind) {
                    Scalar::Wide(WideFloat::from_bits(kind, WideFloat::join(bits))?)
                } else {
                    Scalar::Float(ApFloat { kind, bits: bits[0] })
                };
                match v {
                    _ if kind == k => return Some(v),
                    Scalar::Wide(w) => w.value,
                    Scalar::Float(f) => f.to_f64(),
                    _ => return None,
                }
            }
            _ => return None,
        };
        let k = float?;
        if WideFloat::wide(k) { WideFloat::of(k, x).map(Scalar::Wide) } else { ApFloat::from_f64(k, x).map(Scalar::Float) }
    }

    /// 元素类型为 `ty` 的稠密数组里，写成 `lit` 的元素存的数：整数存值（无符号类型与 `i1` 按无符号），浮点存位；读不出为 `None`
    pub(crate) fn dense_elem_of(ctx: &Context, ty: Ty, lit: &str) -> Option<i64> {
        match (Scalar::parse(ctx, lit, ty)?, ctx.ty_data(ty)) {
            (Scalar::Int(i), TypeData::Integer { signedness: Signedness::Unsigned, .. } | TypeData::Integer { width: 1, .. }) => Some(i.unsigned() as i64),
            (Scalar::Int(i), _) => i.as_i64(),
            (Scalar::Float(f), _) => Some(f.bits as i64),
            _ => None,
        }
    }

    /// 元素类型为 `ty` 的稠密数组里存成 `v` 的元素的写法（`i1` 写 `true` / `false`，浮点同常量）
    pub(crate) fn dense_elem(ctx: &Context, ty: Ty, v: i64) -> String {
        match ctx.ty_data(ty) {
            TypeData::Integer { width: 1, .. } => String::from(if v != 0 { "true" } else { "false" }),
            TypeData::Integer { signedness: Signedness::Unsigned, .. } => format!("{}", v as u64),
            TypeData::Float(kind) => ApFloat { kind: *kind, bits: v as u64 }.print(),
            _ => format!("{v}"),
        }
    }

    /// 列表里的各个元素的写法，不管嵌套
    fn literals(inner: &str) -> Vec<&str> {
        let mut out = Vec::new();
        let (mut depth, mut start) = (0usize, 0);
        for (i, c) in inner.char_indices() {
            match c {
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                '[' | ']' | ',' if depth == 0 => {
                    out.push(inner[start..i].trim());
                    start = i + 1;
                }
                _ => {}
            }
        }
        out.push(inner[start..].trim());
        out.retain(|l| !l.is_empty());
        out
    }
}

impl Const {
    #[inline]
    pub fn scalar(value: Scalar, ty: Ty) -> Self {
        Self { ty, values: vec![value], elements: false }
    }

    #[inline]
    pub fn splat(value: Scalar, ty: Ty) -> Self {
        Self { ty, values: vec![value], elements: true }
    }

    #[inline]
    pub fn int(value: ApInt, ty: Ty) -> Self {
        Self::scalar(Scalar::Int(value), ty)
    }

    /// 只有一个值（标量或各元素相同的）
    #[inline]
    pub fn is_splat(&self) -> bool {
        self.values.len() == 1
    }

    #[inline]
    pub fn splat_value(&self) -> Option<Scalar> {
        self.is_splat().then(|| self.values[0])
    }

    #[inline]
    pub fn as_int(&self) -> Option<ApInt> {
        self.splat_value()?.int()
    }

    #[inline]
    pub fn as_float(&self) -> Option<ApFloat> {
        self.splat_value()?.float()
    }

    /// 标量整数常量（不是 dense / splat）的值（MLIR `m_ConstantInt` 对标量）
    #[inline]
    pub fn scalar_int(&self, ctx: &Context) -> Option<ApInt> {
        if self.elements || Shaped::int_width_of(self.ty, ctx).is_none() {
            return None;
        }
        self.values.first()?.int()
    }

    /// index 标量常量的值（扩成 64 位）
    #[inline]
    pub fn scalar_index(&self) -> Option<ApInt> {
        if self.elements || self.ty != Ty::INDEX {
            return None;
        }
        let x = self.values.first()?.int()?;
        Some(if x.width == 64 { x } else { x.sext(64).trunc(64) })
    }

    /// 整数或 index 标量常量的值（按有符号；放不进 i64 为 `None`，MLIR `getConstantIntValue`）
    #[inline]
    pub fn scalar_i64(&self) -> Option<i64> {
        if self.elements {
            return None;
        }
        i64::try_from(self.values.first()?.int()?.signed()).ok()
    }

    /// `i1` 标量常量的值（MLIR `m_Constant(&BoolAttr)`）
    #[inline]
    pub fn scalar_bool(&self) -> Option<bool> {
        if self.elements || self.ty != Ty::I1 {
            return None;
        }
        Some(self.values.first()?.int()?.unsigned() != 0)
    }

    /// 整数常量 1（标量或 splat，MLIR `m_One`）
    #[inline]
    pub fn is_one(&self) -> bool {
        self.values.first().and_then(|s| s.int()).is_some_and(|v| v.unsigned() == 1)
    }

    /// 各值经 `f` 换过、类型为 `ty` 的常量
    #[inline]
    pub fn map(&self, ty: Ty, f: impl Fn(Scalar) -> Option<Scalar>) -> Option<Self> {
        Some(Self { ty, values: self.values.iter().map(|v| f(*v)).collect::<Option<_>>()?, elements: self.elements })
    }

    /// 各元素的值（按有符号）；元素不是整数为 `None`
    #[inline]
    pub fn ints(&self, ctx: &Context) -> Option<Vec<i64>> {
        let n = if self.is_splat() { ctx.element_count(self.ty)? } else { self.values.len() };
        (0..n).map(|i| self.at(i).int().map(|v| v.signed() as i64)).collect()
    }

    /// 第 `i` 个元素
    #[inline]
    pub fn at(&self, i: usize) -> Scalar {
        if self.is_splat() { self.values[0] } else { self.values[i] }
    }

    /// 类型为 `ty` 的 `dense<"0x..">` 的值：各元素的存储（见 [`Self::hex_body`]），各元素相同时可以只写一个
    fn from_hex(ctx: &Context, hex: &str, ty: Ty) -> Option<Vec<Scalar>> {
        let elem = ctx.elem(ty);
        let part = Scalar::part(ctx, elem);
        let width = ctx.bit_width(part).filter(|w| *w <= 128)?;
        let bytes = width.div_ceil(8) as usize;
        let parts = if part != elem { 2 } else { 1 };
        if hex.len() % 2 != 0 || !hex.bytes().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let raw: Vec<u8> = (0..hex.len() / 2).map(|k| u8::from_str_radix(&hex[2 * k..2 * k + 2], 16).unwrap_or(0)).collect();
        let n = ctx.element_count(ty)?;
        let size = bytes * parts;
        if raw.len() != size * n && raw.len() != size {
            return None;
        }
        let read = |at: usize| -> u128 {
            let mut v = 0u128;
            for k in (0..bytes).rev() {
                v = (v << 8) | u128::from(raw[at + k]);
            }
            if width < 128 { v & ((1u128 << width) - 1) } else { v }
        };
        let one = |bits: u128| -> Option<Scalar> {
            Some(match ctx.ty_data(part) {
                TypeData::Float(k) if WideFloat::wide(*k) => Scalar::Wide(WideFloat::from_bits(*k, bits)?),
                TypeData::Float(k) => Scalar::Float(ApFloat::from_bits(*k, u64::try_from(bits).ok()?)?),
                TypeData::Integer { .. } | TypeData::Index => Scalar::Int(ApInt::from_bits(width, bits)),
                _ => return None,
            })
        };
        (0..raw.len() / size)
            .map(|e| {
                let at = e * size;
                match parts {
                    1 => one(read(at)),
                    _ => Scalar::complex(one(read(at))?, one(read(at + bytes))?),
                }
            })
            .collect()
    }

    /// 按 MLIR 的存储写成 `<"0x..">`：每个值按位宽进到整字节、小端，复数先实部后虚部
    fn hex_body(&self, ctx: &Context, elem: Ty) -> Option<String> {
        let bytes = ctx.bit_width(Scalar::part(ctx, elem)).filter(|w| *w <= 128)?.div_ceil(8) as usize;
        let mut out = String::from("<\"0x");
        let mut push = |bits: u128| {
            for k in 0..bytes {
                out.push_str(&format!("{:02X}", (bits >> (8 * k)) as u8));
            }
        };
        for v in &self.values {
            match *v {
                Scalar::Int(i) => push(i.bits()),
                Scalar::Float(f) => push(u128::from(f.bits)),
                Scalar::Wide(w) => push(w.bits()),
                Scalar::Complex(re, im) => {
                    push(re.bits());
                    push(im.bits());
                }
                Scalar::ComplexFloat(re, im) => {
                    push(u128::from(re.bits));
                    push(u128::from(im.bits));
                }
            }
        }
        out.push_str("\">");
        Some(out)
    }

    /// `dense<..>` 的 `<..>`：各元素相同时只写一个
    fn dense_body(&self, ctx: &Context) -> String {
        let elem = ctx.elem(self.ty);
        if self.values.len() == 1 || self.values.windows(2).all(|w| w[0] == w[1]) && !self.values.is_empty() {
            return format!("<{}>", self.values[0].print(ctx, elem));
        }
        // 同 MLIR 的缺省（`--mlir-print-elementsattrs-with-hex-if-larger`）：多于 100 个元素写成十六进制的存储
        if self.values.len() > 100
            && let Some(hex) = self.hex_body(ctx, elem)
        {
            return hex;
        }
        let Some(Shaped { shape: Some(shape), .. }) = Shaped::of(self.ty, ctx) else { return String::from("<>") };
        let dims: Vec<usize> = shape.iter().map(|d| if let Dim::Static(k) | Dim::Scalable(k) = d { *k as usize } else { 0 }).collect();
        if self.values.is_empty() {
            return String::from("<>");
        }
        let mut out = String::from("<");
        self.nest(ctx, &dims, 0, &mut 0, elem, &mut out);
        out.push('>');
        out
    }

    /// 第 `depth` 维起的嵌套列表，元素从 `at` 往后取
    fn nest(&self, ctx: &Context, dims: &[usize], depth: usize, at: &mut usize, elem: Ty, out: &mut String) {
        if depth == dims.len() {
            out.push_str(&self.values[*at].print(ctx, elem));
            *at += 1;
            return;
        }
        out.push('[');
        for i in 0..dims[depth] {
            if i > 0 {
                out.push_str(", ");
            }
            self.nest(ctx, dims, depth + 1, at, elem, out);
        }
        out.push(']');
    }
}

impl Scalar {
    /// 类型为 `ty` 的标量常量属性：`i1` 为 `true` / `false`，复数为两项的数组
    pub fn into_attr(self, ctx: &Context, ty: Ty) -> Attr {
        if let Some(parts) = self.parts() {
            let part = Self::part(ctx, ty);
            return ctx.attr(AttrData::Array(parts.iter().map(|v| v.into_attr(ctx, part)).collect()));
        }
        ctx.attr(match self {
            Scalar::Int(i) if ctx.ty_data(ty).is_int(1) => AttrData::Bool(!i.is_zero()),
            Scalar::Int(i) => i.to_data(ctx, ty),
            Scalar::Float(f) => AttrData::Float { kind: f.kind, bits: [f.bits, 0], ty: Some(ty) },
            Scalar::Wide(w) => {
                let bits = w.bits();
                AttrData::Float { kind: w.kind, bits: [bits as u64, (bits >> 64) as u64], ty: Some(ty) }
            }
            Scalar::Complex(..) | Scalar::ComplexFloat(..) => unreachable!("已按两部分建"),
        })
    }
}

/// 与属性互转
impl Const {
    /// 常量属性：稠密的写成 `dense<..>`，标量同 [`Scalar::into_attr`]
    pub fn into_attr(self, ctx: &Context) -> Attr {
        if !self.elements {
            return self.values[0].into_attr(ctx, self.ty);
        }
        let body = ctx.sym(&self.dense_body(ctx));
        ctx.attr(AttrData::Builtin { name: ctx.sym("dense"), body, ty: Some(self.ty) })
    }

    /// 常量属性 `a` 的值：带类型的整数、浮点，`true` / `false`，两项的数组（复数），`dense<..>`；读不出为 `None`
    pub fn of(ctx: &Context, a: Attr) -> Option<Self> {
        match ctx.attr_data(a) {
            AttrData::Bool(b) => Some(Const::int(ApInt::new(1, i128::from(*b)), Ty::I1)),
            AttrData::Array(xs) => {
                let [re, im] = **xs else { return None };
                let (re, im) = (Const::of(ctx, re)?, Const::of(ctx, im)?);
                if re.elements || im.elements || re.ty != im.ty {
                    return None;
                }
                let v = Scalar::complex(re.values[0], im.values[0])?;
                Some(Const::scalar(v, ctx.ty(TypeData::Complex(re.ty))))
            }
            d @ (AttrData::Int { ty: Some(ty), .. } | AttrData::WideInt { ty: Some(ty), .. } | AttrData::Float { ty: Some(ty), .. }) => {
                Scalar::of_data(ctx, d, *ty).map(|v| Const::scalar(v, *ty))
            }
            &AttrData::Builtin { name, body, ty: Some(ty) } if ctx.sym_str(name) == "dense" => {
                let elem = ctx.elem(ty);
                let inner = ctx.sym_str(body).strip_prefix('<')?.strip_suffix('>')?.trim();
                if let Some(hex) = inner.strip_prefix("\"0x").and_then(|h| h.strip_suffix('"')) {
                    return Some(Const { ty, values: Self::from_hex(ctx, hex, ty)?, elements: true });
                }
                if inner.starts_with('"') {
                    return None;
                }
                let values = Scalar::literals(inner).into_iter().map(|l| Scalar::parse(ctx, l, elem)).collect::<Option<Vec<_>>>()?;
                let count = ctx.element_count(ty);
                if !inner.starts_with('[') && values.len() != 1 && count != Some(0) {
                    return None;
                }
                if values.len() > 1 && count != Some(values.len()) {
                    return None;
                }
                Some(Const { ty, values, elements: true })
            }
            _ => None,
        }
    }

    /// `sparse<..>` 展开后元素个数的上限
    const SPARSE_LIMIT: usize = 1 << 20;

    /// 稠密常量属性的值；`sparse<下标, 取值>` 展开成稠密的。不是这两种为 `None`
    pub fn elements(ctx: &Context, a: Attr) -> Option<Self> {
        let &AttrData::Builtin { name, body, ty: Some(ty) } = ctx.attr_data(a) else { return None };
        if ctx.sym_str(name) != "sparse" {
            return Const::of(ctx, a).filter(|c| c.elements);
        }
        let dims = Shaped::dims_of(ty, ctx)?;
        let rank = dims.len();
        let n = ctx.element_count(ty).filter(|n| *n <= Self::SPARSE_LIMIT)?;
        let elem = ctx.elem(ty);
        let inner = ctx.sym_str(body).strip_prefix('<')?.strip_suffix('>')?;
        let mut depth = 0usize;
        let at = inner.char_indices().find_map(|(i, c)| {
            match c {
                '[' | '(' => depth += 1,
                ']' | ')' => depth = depth.saturating_sub(1),
                ',' if depth == 0 => return Some(i),
                _ => {}
            }
            None
        })?;
        let (indices, values) = (inner[..at].trim(), inner[at + 1..].trim());
        if rank == 0 {
            return None;
        }
        let idx: Vec<i64> = Scalar::literals(indices).iter().map(|l| l.parse().ok()).collect::<Option<_>>()?;
        let idx = if indices.starts_with('[') { idx } else { vec![*idx.first()?; rank] };
        let nnz = idx.len() / rank;
        let vals: Vec<Scalar> = Scalar::literals(values).iter().map(|l| Scalar::parse(ctx, l, elem)).collect::<Option<_>>()?;
        let vals = if values.starts_with('[') { vals } else { vec![*vals.first()?; nnz] };
        if vals.len() != nnz || idx.len() != nnz * rank {
            return None;
        }
        let mut out = vec![Scalar::zero(ctx, elem)?; n];
        for (k, v) in vals.into_iter().enumerate() {
            let pos = &idx[k * rank..(k + 1) * rank];
            if pos.iter().zip(&dims).any(|(i, d)| *i < 0 || i >= d) {
                return None;
            }
            let flat = pos.iter().zip(&dims).fold(0i64, |acc, (i, d)| acc * d + i);
            out[flat as usize] = v;
        }
        Some(Const { ty, values: out, elements: true })
    }
}

// ---- 常量 op 的值 ----

/// 常量 op（`arith.constant`、`llvm.mlir.constant`、`index.constant`、`index.bool.constant`）：值属性
pub trait ConstantLike: Op {
    fn value(&self) -> Attr;
}

/// 值 `v` 是不是常量、是什么常量（MLIR `m_Constant` / `m_ConstantInt`）
pub trait ConstQuery {
    /// 由常量 op（`arith.constant`、`llvm.mlir.constant`、`index.constant`、`index.bool.constant`、`x86.imm`）定义时它的值
    fn const_attr(&self, v: ValueId) -> Option<Attr>;

    /// 整数（含 `index`、`i1`）标量常量的值，按 `v` 的类型位宽解释；有符号 / 无符号由调用方取 `as_i64` / `as_u64`
    fn const_int(&self, v: ValueId) -> Option<ApInt>;

    /// `index` 类型标量常量的值（按有符号）
    fn const_index(&self, v: ValueId) -> Option<i64>;

    /// 整数类型（1..=64 位，不含 `index`）标量常量的值，低位零扩展成 `u64`（llvm 层 pass 常用的形式）
    fn const_u64(&self, v: ValueId) -> Option<u64>;

    /// 常量的元素全都相同（splat；标量常量也算）时那个元素（MLIR `getScalarConstantAttrFromDenseSplat`）
    fn const_splat(&self, v: ValueId) -> Option<Scalar>;
}

impl ConstQuery for StaticSingleAssignment<'_> {
    fn const_attr(&self, v: ValueId) -> Option<Attr> {
        let op = self.op(self.value(v).defining_op()?);
        // 四种常量 op 只按名字认，值按 property 名直接读，不经 `get` 建结构体；没登记编号的 op 按名字读不到，走下面
        if (op.is::<arith::Constant>() || op.is::<llvm::ConstantOp>() || op.is::<index::ConstantOp>() || op.is::<index::BoolConstantOp>())
            && let Some(a) = op.data().prop_or_attr(self.ctx(), "value")
        {
            return Some(a);
        }
        if let Some(c) = op.get::<arith::Constant>() {
            return Some(c.value());
        }
        if let Some(c) = op.get::<llvm::ConstantOp>() {
            return Some(c.value());
        }
        if let Some(c) = op.get::<index::ConstantOp>() {
            return Some(c.value());
        }
        if let Some(c) = op.get::<index::BoolConstantOp>() {
            return Some(c.value());
        }
        // x86 的立即数伪 op：值是字段里的整数
        #[cfg(feature = "dialect-x86")]
        if let Some(c) = op.get::<x86::ImmOp>() {
            return Some(self.ctx().attr(AttrData::int(i128::from(c.value), Some(c.res))));
        }
        None
    }

    fn const_int(&self, v: ValueId) -> Option<ApInt> {
        ApInt::of_attr(self.ctx(), self.const_attr(v)?, self.value(v).ty())
    }

    fn const_u64(&self, v: ValueId) -> Option<u64> {
        if !matches!(self.ctx().ty_data(self.value(v).ty()), TypeData::Integer { width: 1..=64, .. }) {
            return None;
        }
        Some(self.const_int(v)?.bits() as u64)
    }

    fn const_splat(&self, v: ValueId) -> Option<Scalar> {
        let k = Const::of(self.ctx(), self.const_attr(v)?)?;
        let first = *k.values.first()?;
        k.values.iter().all(|x| *x == first).then_some(first)
    }

    fn const_index(&self, v: ValueId) -> Option<i64> {
        if self.value(v).ty() != Ty::INDEX {
            return None;
        }
        self.const_int(v)?.as_i64()
    }
}

/// 属性里的普通内容：字符串、整数、数组、内建属性的正文
impl Const {
    /// 字符串属性的内容
    pub(crate) fn str_of(ctx: &Context, a: Attr) -> Option<&str> {
        match ctx.attr_data(a) {
            AttrData::Str { text, .. } => Some(ctx.sym_str(*text)),
            _ => None,
        }
    }

    /// 内容为 `s` 的字符串属性
    pub(crate) fn str_attr(ctx: &Context, s: &str) -> Attr {
        ctx.attr(AttrData::Str { text: ctx.sym(s), ty: None })
    }

    /// 类型为 `ty` 的整数属性（`i1` 也存成整数，不是 `true` / `false`）
    pub(crate) fn int_attr(ctx: &Context, v: i64, ty: Ty) -> Attr {
        ctx.attr(AttrData::Int { value: v, ty: Some(ty) })
    }

    /// 数组属性的各元素
    pub(crate) fn array_of(ctx: &Context, a: Attr) -> Option<&[Attr]> {
        match ctx.attr_data(a) {
            AttrData::Array(xs) => Some(xs),
            _ => None,
        }
    }

    /// 名为 `name` 的内建属性的正文，含 `<` `>`
    pub(crate) fn builtin<'t>(ctx: &'t Context, a: Attr, name: &str) -> Option<&'t str> {
        Self::builtin_in(ctx, ctx.attr_data(a), name)
    }

    /// 同 [`Self::builtin`]，从属性的内容读
    pub(crate) fn builtin_in<'t>(ctx: &'t Context, a: &AttrData, name: &str) -> Option<&'t str> {
        match a {
            AttrData::Builtin { name: n, body, .. } if ctx.sym_str(*n) == name => Some(ctx.sym_str(*body)),
            _ => None,
        }
    }

    /// 建内建属性；`body` 含 `<` `>`
    pub(crate) fn builtin_attr(ctx: &Context, name: &str, body: &str, ty: Option<Ty>) -> Attr {
        ctx.attr(AttrData::Builtin { name: ctx.sym(name), body: ctx.sym(body), ty })
    }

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
        let dense = Const::of(ctx, Const::builtin_attr(ctx, "dense", &format!("<{values}>"), Some(dense_ty)))?.into_attr(ctx);
        let v = Const::builtin(ctx, dense, "dense")?.strip_prefix('<')?.strip_suffix('>')?;
        let out = format!("<{indices}, {v}>");
        (out != body).then_some(out)
    }

    /// `dense_resource<"键">`：键是合法的 bare-id 时同 MLIR 不加引号（`dense_resource<blob1>`）。已经规范时为 `None`
    pub(crate) fn dense_resource(body: &str) -> Option<String> {
        let key = body.strip_prefix("<\"")?.strip_suffix("\">")?;
        Cursor::is_bare_id(key).then(|| format!("<{key}>"))
    }
}

#[cfg(test)]
mod tests {
    use alloc::format;
    use alloc::string::String;
    use alloc::vec::Vec;

    use mlircontext::{AttrData, FloatKind, Context, Signedness, Ty, TypeData};

    use super::{Const, Scalar};

    /// `dense` 正文读入再写出
    fn dense(ctx: &Context, body: &str, ty: Ty) -> Option<String> {
        let a = Const::of(ctx, Const::builtin_attr(ctx, "dense", body, Some(ty)))?.into_attr(ctx);
        Const::builtin(ctx, a, "dense").map(String::from)
    }

    #[test]
    fn dense_bodies() {
        let ctx = Context::new();
        let u8s = ctx.vector(&[2], ctx.ty(TypeData::Integer { signedness: Signedness::Unsigned, width: 8 }));
        let complex = ctx.vector(&[2], ctx.ty(TypeData::Complex(Ty::F32)));
        for (body, ty, want) in [
            ("<[[1, 2], [3, -4]]>", ctx.vector(&[2, 2], Ty::I32), "<[[1, 2], [3, -4]]>"),
            ("<[7, 7, 7]>", ctx.vector(&[3], Ty::I8), "<7>"),
            ("<255>", ctx.vector(&[3], Ty::I8), "<-1>"),
            ("<[255, 0]>", u8s, "<[255, 0]>"),
            ("<[true, false]>", ctx.vector(&[2], Ty::I1), "<[true, false]>"),
            ("<[1.0, 0x7F800000]>", ctx.vector(&[2], Ty::F32), "<[1.000000e+00, 0x7F800000]>"),
            ("<[(1.0, 2.0), (0.0, 1.0)]>", complex, "<[(1.000000e+00,2.000000e+00), (0.000000e+00,1.000000e+00)]>"),
            ("<\"0x01000200\">", ctx.vector(&[2], Ty::I16), "<[1, 2]>"),
            ("<\"0x0100\">", ctx.vector(&[2], Ty::I16), "<1>"),
            ("<[]>", ctx.vector(&[0], Ty::I32), "<>"),
        ] {
            assert_eq!(dense(&ctx, body, ty).as_deref(), Some(want), "{body}");
        }
        // 个数不对、不是数、位数不够的十六进制读不出
        for body in ["<[1, 2, 3]>", "<[1, x]>", "<\"0x010\">", "<\"abc\">"] {
            assert_eq!(dense(&ctx, body, ctx.vector(&[2], Ty::I32)), None, "{body}");
        }
    }

    /// 多于 100 个元素写成十六进制，读回同值
    #[test]
    fn large_dense_in_hex() {
        let ctx = Context::new();
        let ty = ctx.vector(&[101], Ty::I16);
        let c = Const { ty, values: (0..101).map(|i| Scalar::Int(crate::ApInt::new(16, i))).collect(), elements: true };
        let a = c.clone().into_attr(&ctx);
        let hex: String = (0..101).map(|i| format!("{i:02X}00")).collect();
        assert_eq!(Const::builtin(&ctx, a, "dense"), Some(&*format!("<\"0x{hex}\">")));
        assert_eq!(Const::of(&ctx, a), Some(c));
    }

    #[test]
    fn sparse_expands() {
        let ctx = Context::new();
        let sparse = |body| Const::elements(&ctx, Const::builtin_attr(&ctx, "sparse", body, Some(ctx.vector(&[2, 2], Ty::I32))));
        assert_eq!(sparse("<[[0, 1], [1, 0]], [5, 6]>").and_then(|c| c.ints(&ctx)), Some(Vec::from([0, 5, 6, 0])));
        assert_eq!(sparse("<[[0, 2]], [5]>"), None);
    }

    /// 标量按类型读：整数写在浮点类型上换成浮点，复数是两项的数组，没有类型的读不出
    #[test]
    fn scalars() {
        let ctx = Context::new();
        let f = Const::of(&ctx, ctx.attr(AttrData::int(2, Some(Ty::F32)))).unwrap();
        assert_eq!(f.as_float().map(|x| (x.kind, x.to_f64())), Some((FloatKind::F32, 2.0)));
        let ty = ctx.ty(TypeData::Complex(Ty::F64));
        let v = Scalar::parse(&ctx, "(1.0, -2.5)", ty).unwrap();
        assert_eq!(Const::of(&ctx, v.into_attr(&ctx, ty)), Some(Const::scalar(v, ty)));
        assert_eq!(Const::of(&ctx, ctx.attr(AttrData::int(2, None))), None);
        let wide = Scalar::parse(&ctx, "1.5", ctx.ty(TypeData::Float(FloatKind::F80))).unwrap();
        let ty = ctx.ty(TypeData::Float(FloatKind::F80));
        assert_eq!(Const::of(&ctx, wide.into_attr(&ctx, ty)), Some(Const::scalar(wide, ty)));
    }
}
