//! 常量：标量 [`Scalar`]、常量值 [`Const`]，以及常量属性的数值（SPEC 12.24.3 T43）：整数 / 浮点 / 稠密数组常量存数值
//! （[`IntBits`] / [`FloatBits`] / `Box<[i64]>`），pass 层读写一律经这里的方法，不拆字面量、不自己 `format!`。

use crate::Str;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::{ApFloat, ApInt, Attribute, Dim, FloatKind, Shaped, Signedness, Type, WideFloat};

const NARROW_INT: u32 = 128;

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

    pub fn complex(re: Scalar, im: Scalar) -> Option<Self> {
        match (re, im) {
            (Scalar::Int(a), Scalar::Int(b)) => Some(Scalar::Complex(a, b)),
            (Scalar::Float(a), Scalar::Float(b)) => Some(Scalar::ComplexFloat(a, b)),
            _ => None,
        }
    }

    pub fn parts(self) -> Option<[Scalar; 2]> {
        match self {
            Scalar::Complex(a, b) => Some([Scalar::Int(a), Scalar::Int(b)]),
            Scalar::ComplexFloat(a, b) => Some([Scalar::Float(a), Scalar::Float(b)]),
            _ => None,
        }
    }

    pub fn convert_float(self, kind: FloatKind) -> Option<Self> {
        let value = match self {
            Scalar::Float(f) => f.to_f64(),
            Scalar::Wide(w) => w.value,
            _ => return None,
        };
        if WideFloat::wide(kind) {
            return WideFloat::of(kind, value).map(Scalar::Wide);
        }
        let f = ApFloat::from_f64(kind, value)?;
        (f.to_f64().to_bits() == value.to_bits()).then_some(Scalar::Float(f))
    }

    pub fn zero(ty: &Type<'_>) -> Option<Self> {
        match ty {
            Type::Complex(part) => Self::complex(Self::zero(part)?, Self::zero(part)?),
            Type::Float(k) if WideFloat::wide(*k) => WideFloat::of(*k, 0.0).map(Scalar::Wide),
            Type::Float(k) => ApFloat::from_f64(*k, 0.0).map(Scalar::Float),
            t => t.int_width().map(|(w, _)| Scalar::Int(ApInt::zero(w))),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Const<'a> {
    pub ty: Type<'a>,
    pub values: Vec<Scalar>,
    pub elements: bool,
}

impl Scalar {
    pub fn parse(lit: &str, ty: &Type<'_>) -> Option<Self> {
        let lit = lit.trim();
        if let Type::Complex(part) = ty {
            let (re, im) = lit.strip_prefix('(')?.strip_suffix(')')?.split_once(',')?;
            return Self::complex(Self::parse(re, part)?, Self::parse(im, part)?);
        }
        match ty {
            Type::Float(k) if WideFloat::wide(*k) => WideFloat::parse(*k, lit).map(Scalar::Wide),
            Type::Float(k) => {
                let f = if lit.starts_with("0x") || lit.contains(['.', 'e', 'E']) || lit.contains("inf") || lit.contains("nan") {
                    ApFloat::parse(*k, lit)?
                } else {
                    ApFloat::from_f64(*k, lit.parse::<f64>().ok()?)?
                };
                Some(Scalar::Float(f))
            }
            t => {
                let (w, sign) = t.int_width()?;
                if w > NARROW_INT {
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
                        // (an i128 written unsigned, as its bits: `2^128 - 1` is `-1`)
                        None => lit.parse::<i128>().ok().or_else(|| lit.parse::<u128>().ok().map(|v| v as i128))?,
                    },
                };
                Some(Scalar::Int(ApInt::new(w, v)))
            }
        }
    }

    pub fn print(self, ty: &Type<'_>) -> String {
        if let Some([re, im]) = self.parts() {
            let part = if let Type::Complex(p) = ty { &**p } else { ty };
            return format!("({},{})", re.print(part), im.print(part));
        }
        match self {
            Scalar::Float(f) => f.print(),
            Scalar::Wide(w) => w.print(),
            Scalar::Int(i) => match ty.int_width() {
                Some((1, _)) => String::from(if i.is_zero() { "false" } else { "true" }),
                Some((w, sign)) if w > NARROW_INT => i.to_decimal(sign != Signedness::Unsigned),
                Some((_, Signedness::Unsigned)) => format!("{}", i.unsigned()),
                _ => format!("{}", i.signed()),
            },
            Scalar::Complex(..) | Scalar::ComplexFloat(..) => unreachable!("printed by parts"),
        }
    }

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

impl<'a> Const<'a> {
    #[inline]
    pub fn scalar(value: Scalar, ty: Type<'a>) -> Self {
        Self { ty, values: vec![value], elements: false }
    }

    #[inline]
    pub fn splat(value: Scalar, ty: Type<'a>) -> Self {
        Self { ty, values: vec![value], elements: true }
    }

    #[inline]
    pub fn int(value: ApInt, ty: Type<'a>) -> Self {
        Self::scalar(Scalar::Int(value), ty)
    }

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

    /// 标量整数常量（不是 dense / splat，类型是整数，index 不算）的值（MLIR `m_ConstantInt` 对标量）
    #[inline]
    pub fn scalar_int(&self) -> Option<ApInt> {
        if self.elements || self.ty.int_width().is_none() {
            return None;
        }
        self.values.first()?.int()
    }

    /// index 标量常量的值（扩成 64 位）
    #[inline]
    pub fn scalar_index(&self) -> Option<ApInt> {
        if self.elements || self.ty != Type::Index {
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
        if self.elements || self.ty != Type::I1 {
            return None;
        }
        Some(self.values.first()?.int()?.unsigned() != 0)
    }

    /// 整数常量 1（标量或 splat，MLIR `m_One`）
    #[inline]
    pub fn is_one(&self) -> bool {
        self.values.first().and_then(|s| s.int()).is_some_and(|v| v.unsigned() == 1)
    }

    #[inline]
    pub fn map(&self, ty: Type<'a>, f: impl Fn(Scalar) -> Option<Scalar>) -> Option<Self> {
        Some(Self { ty, values: self.values.iter().map(|v| f(*v)).collect::<Option<_>>()?, elements: self.elements })
    }

    #[inline]
    pub fn ints(&self) -> Option<Vec<i64>> {
        let n = if self.is_splat() { self.ty.element_count()? } else { self.values.len() };
        (0..n).map(|i| self.at(i).int().map(|v| v.signed() as i64)).collect()
    }

    #[inline]
    pub fn at(&self, i: usize) -> Scalar {
        if self.is_splat() { self.values[0] } else { self.values[i] }
    }

    /// The values of a `dense<"0x..">` of type `ty`: its elements' storage (see [`Self::hex_body`]),
    /// one element's where it is a splat
    fn from_hex(hex: &str, ty: &Type<'_>) -> Option<Vec<Scalar>> {
        let elem = ty.element_type();
        let part = if let Type::Complex(p) = elem { &**p } else { elem };
        let width = part.bit_width().filter(|w| *w <= 128)?;
        let bytes = width.div_ceil(8) as usize;
        let parts = if matches!(elem, Type::Complex(_)) { 2 } else { 1 };
        if hex.len() % 2 != 0 || !hex.bytes().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let raw: Vec<u8> = (0..hex.len() / 2).map(|k| u8::from_str_radix(&hex[2 * k..2 * k + 2], 16).unwrap_or(0)).collect();
        let n = ty.element_count()?;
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
            Some(match part {
                Type::Float(k) if WideFloat::wide(*k) => Scalar::Wide(WideFloat::from_bits(*k, bits)?),
                Type::Float(k) => Scalar::Float(ApFloat::from_bits(*k, u64::try_from(bits).ok()?)?),
                Type::Integer { .. } | Type::Index => Scalar::Int(ApInt::from_bits(width, bits)),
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

    /// The values as MLIR stores them, each in its width's bytes (rounded up to 8 bits), little
    /// endian, a complex value's parts one after the other: `<"0x..">`
    fn hex_body(&self, elem: &Type<'_>) -> Option<String> {
        let part = if let Type::Complex(p) = elem { &**p } else { elem };
        let bytes = part.bit_width().filter(|w| *w <= 128)?.div_ceil(8) as usize;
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

    fn dense_body(&self) -> String {
        let elem = self.ty.element_type();
        if self.values.len() == 1 || self.values.windows(2).all(|w| w[0] == w[1]) && !self.values.is_empty() {
            return format!("<{}>", self.values[0].print(elem));
        }
        // MLIR's printer writes more than 100 elements as their storage in hex
        // (`--mlir-print-elementsattrs-with-hex-if-larger`'s default)
        if self.values.len() > 100
            && let Some(hex) = self.hex_body(elem)
        {
            return hex;
        }
        let Some(Shaped { shape: Some(shape), .. }) = self.ty.shaped() else { return String::from("<>") };
        let dims: Vec<usize> = shape.iter().map(|d| if let Dim::Static(k) | Dim::Scalable(k) = d { *k as usize } else { 0 }).collect();
        if self.values.is_empty() {
            return String::from("<>");
        }
        let mut out = String::from("<");
        self.nest(&dims, 0, &mut 0, elem, &mut out);
        out.push('>');
        out
    }

    fn nest(&self, dims: &[usize], depth: usize, at: &mut usize, elem: &Type<'_>, out: &mut String) {
        if depth == dims.len() {
            out.push_str(&self.values[*at].print(elem));
            *at += 1;
            return;
        }
        out.push('[');
        for i in 0..dims[depth] {
            if i > 0 {
                out.push_str(", ");
            }
            self.nest(dims, depth + 1, at, elem, out);
        }
        out.push(']');
    }
}

impl<'a> From<Const<'a>> for Attribute<'a> {
    fn from(c: Const<'a>) -> Self {
        if c.elements {
            let body = c.dense_body();
            return Attribute::Builtin { name: "dense".into(), body: Str::Owned(body), ty: Some(*alloc::boxed::Box::new(c.ty)) };
        }
        c.values[0].into_attr(c.ty)
    }
}

impl Scalar {
    /// 类型为 `ty` 的标量常量属性（同 `Attribute::from(Const::scalar(self, ty))`，不做出 [`Const`]）
    pub fn into_attr(self, ty: Type<'_>) -> Attribute<'_> {
        if let Some(parts) = self.parts() {
            let part = if let Type::Complex(p) = &ty { (**p).clone() } else { ty.clone() };
            return Attribute::Array(parts.iter().map(|v| v.into_attr(part.clone())).collect());
        }
        match self {
            Scalar::Int(i) if matches!(ty, Type::Integer { width: 1, .. }) => Attribute::Bool(!i.is_zero()),
            Scalar::Int(i) => Attribute::Int { value: crate::IntBits::of_typed(i, &ty), ty: Some(ty) },
            v @ (Scalar::Float(_) | Scalar::Wide(_)) => Attribute::Float { value: crate::FloatBits::of_scalar(v).expect("浮点标量"), ty: Some(ty) },
            Scalar::Complex(..) | Scalar::ComplexFloat(..) => unreachable!("built from parts"),
        }
    }
}

impl<'a> TryFrom<&Attribute<'a>> for Const<'a> {
    type Error = ();

    fn try_from(a: &Attribute<'a>) -> Result<Self, ()> {
        match a {
            Attribute::Bool(b) => Ok(Const::int(ApInt::new(1, i128::from(*b)), Type::I1)),
            Attribute::Array(xs) => {
                let [re, im] = &xs[..] else { return Err(()) };
                let (re, im) = (Const::try_from(re)?, Const::try_from(im)?);
                if re.elements || im.elements || re.ty != im.ty {
                    return Err(());
                }
                let v = Scalar::complex(re.values[0], im.values[0]).ok_or(())?;
                Ok(Const::scalar(v, Type::Complex(re.ty.into())))
            }
            Attribute::Int { value, ty: Some(ty) } => {
                let v = match ty {
                    Type::Float(k) if WideFloat::wide(*k) => WideFloat::of(*k, value.value().ok_or(())? as f64).map(Scalar::Wide),
                    Type::Float(k) => ApFloat::from_f64(*k, value.value().ok_or(())? as f64).map(Scalar::Float),
                    t => t.int_width().map(|(w, _)| Scalar::Int(value.to_apint(w))),
                };
                v.map(|v| Const::scalar(v, ty.clone())).ok_or(())
            }
            Attribute::Float { value, ty: Some(ty) } => {
                let Type::Float(k) = ty else { return Err(()) };
                let v = if value.kind() == *k {
                    value.to_scalar()
                } else if WideFloat::wide(*k) {
                    value.to_f64().and_then(|x| WideFloat::of(*k, x)).map(Scalar::Wide)
                } else {
                    value.to_f64().and_then(|x| ApFloat::from_f64(*k, x)).map(Scalar::Float)
                };
                v.map(|v| Const::scalar(v, ty.clone())).ok_or(())
            }
            Attribute::Builtin { name, body, ty: Some(ty) } if name == "dense" => {
                let elem = ty.element_type();
                let inner = body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).ok_or(())?.trim();
                if let Some(hex) = inner.strip_prefix("\"0x").and_then(|h| h.strip_suffix('"')) {
                    let values = Self::from_hex(hex, ty).ok_or(())?;
                    return Ok(Const { ty: ty.clone(), values, elements: true });
                }
                if inner.starts_with('"') {
                    return Err(());
                }
                let flat = Scalar::literals(inner);
                let values = flat.iter().map(|l| Scalar::parse(l, elem)).collect::<Option<Vec<_>>>().ok_or(())?;
                if !inner.starts_with('[') && values.len() != 1 && ty.element_count() != Some(0) {
                    return Err(());
                }
                if values.len() > 1 && ty.element_count() != Some(values.len()) {
                    return Err(());
                }
                Ok(Const { ty: ty.clone(), values, elements: true })
            }
            _ => Err(()),
        }
    }
}

impl<'a> Const<'a> {
    const SPARSE_LIMIT: usize = 1 << 20;

    pub fn elements_attr(a: &Attribute<'a>) -> Option<Self> {
        let Attribute::Builtin { name, body, ty: Some(ty) } = a else { return None };
        if name != "sparse" {
            return Const::try_from(a).ok().filter(|c| c.elements);
        }
        let rank = ty.dims()?.len();
        let n = ty.element_count().filter(|n| *n <= Self::SPARSE_LIMIT)?;
        let elem = ty.element_type();
        let inner = body.strip_prefix('<')?.strip_suffix('>')?;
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
        let vals: Vec<Scalar> = Scalar::literals(values).iter().map(|l| Scalar::parse(l, elem)).collect::<Option<_>>()?;
        let vals = if values.starts_with('[') { vals } else { vec![*vals.first()?; nnz] };
        if vals.len() != nnz || idx.len() != nnz * rank {
            return None;
        }
        let dims = ty.dims()?;
        let mut out = vec![Scalar::zero(elem)?; n];
        for (k, v) in vals.into_iter().enumerate() {
            let pos = &idx[k * rank..(k + 1) * rank];
            if pos.iter().zip(&dims).any(|(i, d)| *i < 0 || i >= d) {
                return None;
            }
            let flat = pos.iter().zip(&dims).fold(0i64, |acc, (i, d)| acc * d + i);
            out[flat as usize] = v;
        }
        Some(Const { ty: ty.clone(), values: out, elements: true })
    }
}

/// 整数常量属性的值（`Attribute::Int`）：规范写法打印出的那个数。有符号 / 不带类型的存有符号值、无符号类型存无符号值；
/// 放不进 `i64` 的（以及宽于 128 位的）装箱成 [`ApInt`]，按属性的类型解释符号
#[derive(Debug, Clone, PartialEq, Eq, ::serde::Serialize, ::serde::Deserialize)]
pub enum IntBits {
    Small(i64),
    Big(Box<ApInt>),
}

impl IntBits {
    /// 数值 `v`
    pub fn of(v: i128) -> Self {
        i64::try_from(v).map_or_else(|_| IntBits::Big(Box::new(ApInt::new(128, v))), IntBits::Small)
    }

    /// 类型为 `ty` 的整数 `i` 的规范值（同 `Scalar::print`：无符号类型按无符号、其余按有符号，宽于 128 位的原样）
    pub fn of_typed(i: ApInt, ty: &Type<'_>) -> Self {
        match ty.int_width() {
            Some((w, _)) if w > 128 => IntBits::Big(Box::new(i)),
            Some((_, Signedness::Unsigned)) => match i64::try_from(i.unsigned()) {
                Ok(v) => IntBits::Small(v),
                Err(_) => IntBits::Big(Box::new(ApInt::from_bits(128, i.unsigned()))),
            },
            _ => IntBits::of(i.signed()),
        }
    }

    /// 不截断的原值（宽于 128 位为 `None`；装箱的按有符号读）
    pub fn value(&self) -> Option<i128> {
        match self {
            IntBits::Small(v) => Some(i128::from(*v)),
            IntBits::Big(a) if a.width <= 128 => Some(a.signed()),
            IntBits::Big(_) => None,
        }
    }

    /// 截成 `w` 位
    pub fn to_apint(&self, w: u32) -> ApInt {
        match self {
            IntBits::Small(v) => ApInt::new(w, i128::from(*v)),
            IntBits::Big(a) if a.width == w => **a,
            IntBits::Big(a) => ApInt::from_bits(w, a.bits()),
        }
    }

    /// 写法：十进制（类型为 `ty` 时按它的符号；宽于 128 位的按位宽）
    pub fn text(&self, ty: Option<&Type<'_>>) -> String {
        match self {
            IntBits::Small(v) => format!("{v}"),
            IntBits::Big(a) => match ty.and_then(Type::int_width) {
                Some((w, s)) if w > 128 => a.to_decimal(s != Signedness::Unsigned),
                Some((_, Signedness::Unsigned)) => format!("{}", a.unsigned()),
                _ => format!("{}", a.signed()),
            },
        }
    }
}

/// 浮点常量属性的值（`Attribute::Float`）：`f64` 及更窄的存 [`ApFloat`]；`f80` / `f128` 按种类与位型存（装箱，不经 `f64` 近似）
#[derive(Debug, Clone, PartialEq, Eq, ::serde::Serialize, ::serde::Deserialize)]
pub enum FloatBits {
    Narrow(ApFloat),
    Wide(Box<(FloatKind, u128)>),
}

impl FloatBits {
    /// 浮点标量 `s` 的值（不是浮点为 `None`）
    pub fn of_scalar(s: Scalar) -> Option<Self> {
        match s {
            Scalar::Float(f) => Some(FloatBits::Narrow(f)),
            Scalar::Wide(w) => Some(FloatBits::Wide(Box::new((w.kind, w.bits())))),
            _ => None,
        }
    }

    /// 种类为 `kind`、位型为 `bits` 的值
    pub fn of_bits(kind: FloatKind, bits: u128) -> Option<Self> {
        if WideFloat::wide(kind) {
            return Some(FloatBits::Wide(Box::new((kind, bits))));
        }
        ApFloat::from_bits(kind, u64::try_from(bits).ok()?).map(FloatBits::Narrow)
    }

    pub fn kind(&self) -> FloatKind {
        match self {
            FloatBits::Narrow(f) => f.kind,
            FloatBits::Wide(w) => w.0,
        }
    }

    /// 浮点标量（宽浮点经 `WideFloat`）
    pub fn to_scalar(&self) -> Option<Scalar> {
        match self {
            FloatBits::Narrow(f) => Some(Scalar::Float(*f)),
            FloatBits::Wide(w) => WideFloat::from_bits(w.0, w.1).map(Scalar::Wide),
        }
    }

    /// 按 `f64` 读的值（宽浮点为近似值）
    pub fn to_f64(&self) -> Option<f64> {
        match self {
            FloatBits::Narrow(f) => Some(f.to_f64()),
            FloatBits::Wide(w) => WideFloat::from_bits(w.0, w.1).map(|x| x.value),
        }
    }

    /// 写法：同 `Scalar::print`（窄浮点为 APFloat 写法，必要时十六进制位型）；宽浮点能由十进制还原时写十进制，否则写十六进制位型
    pub fn text(&self) -> String {
        match self {
            FloatBits::Narrow(f) => f.print(),
            FloatBits::Wide(w) => match WideFloat::from_bits(w.0, w.1) {
                Some(x) if x.bits() == w.1 => x.print(),
                _ => {
                    let digits = (w.0.bits() / 4) as usize;
                    format!("0x{:0digits$X}", w.1)
                }
            },
        }
    }
}


impl Attribute<'_> {
    /// 按类型 `ty`（整数 / `index`，位宽取自它）读出的整数值：`true` / `false`、整数字面量（十进制、`0x` 十六进制、负数）；
    /// 不是整数常量、或按 `ty` 读不出时为 `None`
    pub fn int_at(&self, ty: &Type<'_>) -> Option<ApInt> {
        let (w, _) = ty.int_width()?;
        match self {
            Attribute::Bool(b) => Some(ApInt::new(w, i128::from(*b))),
            Attribute::Int { value, .. } => Some(value.to_apint(w)),
            _ => None,
        }
    }

    /// 整数列表：`[1, 2]`（整数属性的数组，各元素按 [`Self::as_i64`]）或稠密数组 `array<i64: 1, 2>`（按元素类型读，
    /// `i1` 的 `true` 为 1）；任一元素读不出时整体为 `None`（不把读不出的元素当 0、也不丢掉它）
    pub fn ints(&self) -> Option<Vec<i64>> {
        match self {
            Attribute::Array(xs) => xs.iter().map(Attribute::as_i64).collect(),
            Attribute::DenseArray { ty, values } => ty.int_width().is_some().then(|| values.to_vec()),
            _ => None,
        }
    }

    /// 按属性自带的类型读出的整数值（`5 : i32` 按 `i32`；`true` / `false` 按 `i1`）；没有自带类型时为 `None`
    pub fn int_own(&self) -> Option<ApInt> {
        self.int_at(&self.own_type()?)
    }

    /// 按浮点类型 `ty` 读出的值：十进制 / 科学计数法 / `0x` 位型写法、`inf` / `nan`；不是浮点常量、或按 `ty` 读不出时为 `None`
    pub fn float_at(&self, ty: &Type<'_>) -> Option<ApFloat> {
        let Type::Float(kind) = ty else { return None };
        match self {
            Attribute::Int { value, .. } => ApFloat::from_f64(*kind, value.value()? as f64),
            Attribute::Float { value: FloatBits::Narrow(f), .. } if f.kind == *kind => Some(*f),
            Attribute::Float { value, .. } => ApFloat::from_f64(*kind, value.to_f64()?),
            _ => None,
        }
    }

    /// 稠密数组（`array<i32: 1, 2>`）各元素按元素类型读出的整数值；不是稠密数组、元素不是整数，或任一元素读不出时
    /// 整体为 `None`（不把读不出的元素当 0、也不丢掉它）
    pub fn dense_ints(&self) -> Option<Vec<ApInt>> {
        let Attribute::DenseArray { ty, values } = self else { return None };
        let (w, _) = ty.int_width()?;
        Some(values.iter().map(|&v| ApInt::new(w, i128::from(v))).collect())
    }

    /// 稠密数组各元素按元素类型读出的浮点值；规则同 [`Self::dense_ints`]
    pub fn dense_floats(&self) -> Option<Vec<ApFloat>> {
        let Attribute::DenseArray { ty: Type::Float(kind), values } = self else { return None };
        Some(values.iter().map(|&v| ApFloat { kind: *kind, bits: v as u64 }).collect())
    }
}

impl Attribute<'_> {
    /// 稠密数组元素类型为 `ty` 时，元素原文 `lit`（`5`、`-1`、`0x10`、`true`、`1.5`）存成的数值；读不出为 `None`
    pub fn dense_elem_of(ty: &Type<'_>, lit: &str) -> Option<i64> {
        match (Scalar::parse(lit, ty)?, ty) {
            (Scalar::Int(i), Type::Integer { signedness: crate::Signedness::Unsigned, .. }) => Some(i.unsigned() as i64),
            (Scalar::Int(i), Type::Integer { width: 1, .. }) => Some(i.unsigned() as i64),
            (Scalar::Int(i), _) => i.as_i64(),
            (Scalar::Float(f), _) => Some(f.bits as i64),
            _ => None,
        }
    }

    /// 稠密数组元素类型为 `ty`、数值为 `v` 的元素的写法（`i1` 写 `true` / `false`，浮点同常量的写法）
    pub fn dense_elem(ty: &Type<'_>, v: i64) -> String {
        match ty {
            Type::Integer { width: 1, .. } => String::from(if v != 0 { "true" } else { "false" }),
            Type::Integer { signedness: crate::Signedness::Unsigned, .. } => format!("{}", v as u64),
            Type::Float(kind) => Scalar::Float(ApFloat { kind: *kind, bits: v as u64 }).print(ty),
            _ => format!("{v}"),
        }
    }
}

impl Attribute<'_> {
    /// 不带类型的整数（`[1, 2]` 的元素、寄存器编号、布局里的偏移等本来就不写类型处；有类型的用 [`Self::of_int`] / [`Self::from_int`]）
    pub fn bare_int(v: i64) -> Attribute<'static> {
        Attribute::Int { value: IntBits::Small(v), ty: None }
    }
}

impl<'a> Attribute<'a> {
    /// 类型为 `ty` 的整数常量属性（`i1` 写成 `true` / `false`；同 `Scalar::Int(v).into_attr(ty)`）
    pub fn from_int(v: ApInt, ty: Type<'a>) -> Attribute<'a> {
        Scalar::Int(v).into_attr(ty)
    }

    /// 类型为 `ty` 的浮点常量属性（同 `Scalar::Float(v).into_attr(ty)`）
    pub fn from_float(v: ApFloat, ty: Type<'a>) -> Attribute<'a> {
        Scalar::Float(v).into_attr(ty)
    }

    /// 浮点类型 `ty`、位型为 `bits` 的常量属性（`f80` / `f128` 也精确）；`ty` 不是浮点、或位型放不进时为 `None`
    pub fn float_bits(bits: u128, ty: Type<'a>) -> Option<Attribute<'a>> {
        let Type::Float(kind) = ty else { return None };
        Some(Attribute::Float { value: FloatBits::of_bits(kind, bits)?, ty: Some(ty) })
    }
}
