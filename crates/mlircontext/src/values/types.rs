use alloc::boxed::Box;
use alloc::string::String;
use crate::Error;
use crate::Str;
use alloc::format;
use alloc::vec::Vec;

use crate::{FunctionType, Attribute, Dim, Extended, FloatKind, Shaped, ShapedKind, Signedness, Type};

impl Dim {
    pub const DYNAMIC: i64 = i64::MIN;
}

impl From<i64> for Dim {
    #[inline]
    fn from(n: i64) -> Self {
        if n == Dim::DYNAMIC { Dim::Dynamic } else { Dim::Static(n) }
    }
}

impl From<&Dim> for i64 {
    fn from(d: &Dim) -> Self {
        match d {
            Dim::Static(n) | Dim::Scalable(n) => *n,
            Dim::Dynamic => Dim::DYNAMIC,
        }
    }
}

impl<'a> Type<'a> {
    #[inline]
    pub fn shaped(&self) -> Option<&Shaped<'a>> {
        match self {
            Type::Shaped(s) => Some(s),
            _ => None,
        }
    }

    #[inline]
    pub fn extended(&self) -> Option<&Extended<'a>> {
        match self {
            Type::Extended(e) => Some(e),
            _ => None,
        }
    }

    #[inline]
    pub fn function(&self) -> Option<&FunctionType<'a>> {
        match self {
            Type::Function(f) => Some(f),
            _ => None,
        }
    }

    #[inline]
    pub fn tensor(dims: &[i64], elem: Type<'a>) -> Type<'a> {
        Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::Tensor, shape: Some(dims.iter().map(|d| Dim::from(*d)).collect()), elem: elem.into(), extras: Vec::new() }))
    }

    #[inline]
    pub fn vector(shape: &[i64], scalable: &[bool], elem: Type<'a>) -> Type<'a> {
        let dims = shape.iter().zip(scalable.iter().chain(core::iter::repeat(&false))).map(|(n, s)| if *s { Dim::Scalable(*n) } else { Dim::Static(*n) }).collect();
        Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::Vector, shape: Some(dims), elem: elem.into(), extras: Vec::new() }))
    }

    pub fn dims(&self) -> Option<Vec<i64>> {
        match self {
            Type::Shaped(s) => s.dims(),
            _ => None,
        }
    }

    pub fn element_type(&self) -> &Type<'a> {
        match self {
            Type::Shaped(s) => &s.elem,
            t => t,
        }
    }

    pub fn element_count(&self) -> Option<usize> {
        let Type::Shaped(s) = self else { return Some(1) };
        s.shape.as_ref()?.iter().try_fold(1usize, |n, d| match d {
            Dim::Static(k) | Dim::Scalable(k) => n.checked_mul(usize::try_from(*k).ok()?),
            Dim::Dynamic => None,
        })
    }

    pub fn shape(&self) -> Option<&[Dim]> {
        match self {
            Type::Shaped(s) => s.shape.as_deref(),
            _ => None,
        }
    }

    pub fn with_element(&self, elem: Type<'a>) -> Type<'a> {
        match self {
            Type::Shaped(s) => Type::Shaped(alloc::boxed::Box::new(Shaped { kind: s.kind, shape: s.shape.clone(), elem: elem.into(), extras: if s.kind == ShapedKind::Vector { Vec::new() } else { s.extras.clone() } })),
            _ => elem,
        }
    }

    pub fn int_width(&self) -> Option<(u32, Signedness)> {
        match self {
            Type::Integer { signedness, width } => Some((*width, *signedness)),
            Type::Index => Some((64, Signedness::Signless)),
            _ => None,
        }
    }

    /// 元素（标量为它自己）是整数时的位宽，`index` 为 64
    pub fn elem_int_width(&self) -> Option<u32> {
        self.element_type().int_width().map(|(w, _)| w)
    }

    /// 元素类型（标量为自身）是浮点时的种类
    pub fn elem_float_kind(&self) -> Option<FloatKind> {
        match self.element_type() {
            Type::Float(k) => Some(*k),
            _ => None,
        }
    }

    /// 标量整数类型（1..=64 位，不含 `index`）的位宽；llvm 层 pass 按 `u64` 算常量时用
    pub fn scalar_int_width(&self) -> Option<u32> {
        match self {
            Type::Integer { width, .. } if (1..=64).contains(width) => Some(*width),
            _ => None,
        }
    }

    pub fn bit_width(&self) -> Option<u32> {
        match self.element_type() {
            Type::Integer { width, .. } => Some(*width),
            Type::Index => Some(64),
            Type::Float(k) => Some(k.bits()),
            _ => None,
        }
    }

    /// 各维都是静态大小时的形状（动态维、可伸缩维都不算；不是有形状的类型为 `None`）
    pub fn static_shape(&self) -> Option<Vec<i64>> {
        self.shape()?.iter().map(|d| if let Dim::Static(n) = d { Some(*n) } else { None }).collect()
    }

    /// 是否宽度为 `w` 的整数类型（不论符号；`index` 不算）
    #[inline]
    pub fn is_int(&self, w: u32) -> bool {
        matches!(self, Type::Integer { width, .. } if *width == w)
    }
}

impl FloatKind {
    /// 位宽
    pub const fn bits(self) -> u32 {
        match self {
            FloatKind::F16 | FloatKind::BF16 => 16,
            FloatKind::TF32 => 19,
            FloatKind::F32 => 32,
            FloatKind::F64 => 64,
            FloatKind::F80 => 80,
            FloatKind::F128 => 128,
            FloatKind::F4E2M1FN => 4,
            FloatKind::F6E2M3FN | FloatKind::F6E3M2FN => 6,
            _ => 8,
        }
    }
}

impl Shaped<'_> {
    #[inline]
    pub fn dims(&self) -> Option<Vec<i64>> {
        Some(self.shape.as_ref()?.iter().map(i64::from).collect())
    }
}

impl<'a> Attribute<'a> {
    #[inline]
    pub fn is_poison(&self) -> bool {
        matches!(self, Attribute::Extended { ext, .. } if ext.name == "ub.poison")
    }

    pub fn integer(v: i128, ty: Type<'a>) -> Attribute<'a> {
        match ty {
            Type::Integer { width: 1, .. } => Attribute::Bool(v != 0),
            _ => Attribute::Int { lit: Str::Owned(format!("{v}")), ty: Some(ty) },
        }
    }

    #[inline]
    pub fn index(v: i64) -> Attribute<'a> {
        Attribute::Int { lit: Str::Owned(format!("{v}")), ty: Some(Type::Index) }
    }

    #[inline]
    pub fn dense_array<T: Copy>(width: u32, v: &[T]) -> Attribute<'a>
    where
        i64: TryFrom<T>,
    {
        Attribute::DenseArray { ty: Type::int(width), values: v.iter().map(|&x| i64::try_from(x).unwrap_or(i64::MAX)).collect() }
    }

    #[inline]
    pub fn dense_i64(v: &[i64]) -> Attribute<'a> {
        Attribute::dense_array(64, v)
    }

    #[inline]
    pub fn dense_i32<T: Copy>(v: &[T]) -> Attribute<'a>
    where
        i64: TryFrom<T>,
    {
        Attribute::dense_array(32, v)
    }

    #[inline]
    pub fn int_array(v: &[i64]) -> Attribute<'a> {
        Attribute::Array(v.iter().map(|x| Attribute::Int { lit: Str::Owned(format!("{x}")), ty: None }).collect())
    }

    #[inline]
    pub fn int_array_of(width: u32, v: &[i64]) -> Attribute<'a> {
        Attribute::Array(v.iter().map(|&x| Attribute::of_int(x.into(), Type::int(width))).collect())
    }

    #[inline]
    pub fn inner(&self) -> Option<&str> {
        match self {
            Attribute::Extended { ext, .. } => ext.inner(),
            _ => None,
        }
    }

    #[inline]
    pub fn case_of(&self, name: &str) -> Option<&str> {
        match self {
            Attribute::Extended { ext, .. } if ext.name == name => ext.inner(),
            _ => None,
        }
    }

    /// 属性自带的类型（`0 : i32` 的 `i32`；`dense<..> : tensor<..>` 的张量类型；`true` 为 `i1`）
    pub fn own_type(&self) -> Option<Type<'a>> {
        match self {
            Attribute::Int { ty, .. } | Attribute::Float { ty, .. } | Attribute::Str { ty, .. } | Attribute::Builtin { ty, .. } | Attribute::Extended { ty, .. } => ty.clone(),
            Attribute::Bool(_) => Some(Type::I1),
            _ => None,
        }
    }

    /// 按名字排序的字典（MLIR 的字典有序，如 properties）；为空则没有
    pub fn dicts(ds: Vec<Vec<crate::NamedAttr<'a>>>) -> Option<Attribute<'a>> {
        ds.iter().any(|d| !d.is_empty()).then(|| Attribute::Array(ds.into_iter().map(Attribute::Dict).collect()))
    }

    pub fn dict_at(&self, i: usize) -> Option<&Attribute<'a>> {
        match self {
            Attribute::Array(ds) => ds.get(i).filter(|d| !matches!(d, Attribute::Dict(xs) if xs.is_empty())),
            _ => None,
        }
    }

}

impl Extended<'_> {
    #[inline]
    pub fn inner(&self) -> Option<&str> {
        self.body.as_deref()?.strip_prefix('<')?.strip_suffix('>')
    }
}

impl Extended<'_> {
    /// The name without the dialect's namespace (`complex` of `!test.complex`)
    #[inline]
    pub fn mnemonic(&self) -> &str {
        self.name.split_once('.').map_or(&*self.name, |(_, m)| m)
    }
}

impl Attribute<'_> {
    /// 方言枚举属性 `#d<word>` / `#d<kind word>` 的取值词（尖括号里最后一个词，如 `#vector.kind<add>` 的 `add`、
    /// `#gpu<broadcast specific_lane>` 的 `specific_lane`）；不是这种方言属性为 `None`
    pub fn enum_word(&self) -> Option<&str> {
        let Attribute::Extended { ext, .. } = self else { return None };
        ext.body.as_deref()?.trim().strip_prefix('<')?.strip_suffix('>')?.split_whitespace().last()
    }

    /// 布尔值：`true` / `false`、整数字面量（含 `true` / `false` 写法）非零为真；别的属性为 `None`
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Attribute::Bool(b) => Some(*b),
            Attribute::Int { lit, .. } => match lit.trim() {
                "true" => Some(true),
                "false" => Some(false),
                _ => self.int().map(|v| v != 0),
            },
            _ => None,
        }
    }

    /// 整数属性的值（放得进 `i64` 时）
    pub fn as_i64(&self) -> Option<i64> {
        i64::try_from(self.int()?).ok()
    }

    /// 整数字面量不按类型位宽截断的原值（`as_bool` / `as_i64` 用；对外读整数走 `int_at` / `int_own` / `as_i64`）
    fn int(&self) -> Option<i128> {
        let Attribute::Int { lit, .. } = self else { return None };
        let (neg, digits) = lit.strip_prefix('-').map_or((false, lit.trim_start_matches('+')), |d| (true, d));
        let v = match digits.strip_prefix("0x") {
            Some(hex) => i128::from_str_radix(hex, 16),
            None => digits.parse(),
        }
        .ok()?;
        Some(if neg { -v } else { v })
    }

    pub fn text(&self) -> Result<String, Error> {
        let Attribute::Str { lit, .. } = self else { return Err(format!("expected a string, found `{self}`").into()) };
        let (mut out, mut bytes) = (Vec::with_capacity(lit.len()), lit.bytes());
        while let Some(b) = bytes.next() {
            let byte = match (b, bytes.clone().next()) {
                (b'\\', Some(n @ (b'"' | b'\\'))) => n,
                (b'\\', Some(b'n')) => b'\n',
                (b'\\', Some(b't')) => b'\t',
                (b'\\', Some(_)) => {
                    let hex = [bytes.next(), bytes.next()];
                    let digit = |c: Option<u8>| (c.unwrap_or(b'0') as char).to_digit(16).unwrap_or(0) as u8;
                    out.push(digit(hex[0]) << 4 | digit(hex[1]));
                    continue;
                }
                (b, _) => {
                    out.push(b);
                    continue;
                }
            };
            bytes.next();
            out.push(byte);
        }
        String::from_utf8(out).map_err(|_| Error(format!("not UTF-8: `{lit}`")))
    }
}

impl<'a> Type<'a> {
    /// 张量类型时为它本身，否则没有（目标风格 op 的结果）
    pub fn as_tensor(&self) -> Option<&Type<'a>> {
        matches!(self, Type::Shaped(s) if s.kind == crate::ShapedKind::Tensor).then_some(self)
    }

    /// 以 `, ` 分隔的类型
    pub fn join(ts: &[Type<'_>]) -> String {
        let parts: Vec<String> = ts.iter().map(|t| format!("{t}")).collect();
        parts.join(", ")
    }

    pub fn i1_like(&self) -> Type<'a> {
        match self {
            Type::Shaped(s) => Type::Shaped(alloc::boxed::Box::new(Shaped { kind: s.kind, shape: s.shape.clone(), elem: Box::new(Type::I1), extras: s.extras.clone() })),
            _ => Type::I1,
        }
    }
}
