//! The IR's values as `'static`, and borrowed again, moved from mlirformat by `scripts/restructure/mlircontext_values.py`

use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::Display;

use crate::{Attribute, Dim, Extended, FloatKind, FunctionType, NamedAttr, Shaped, ShapedKind, Signedness, Str, Type};

fn own(s: &Str<'_>) -> Str<'static> {
    Str::Owned(String::from(&**s))
}

pub trait IntoStatic {
    type Static;
    fn into_static(self) -> Self::Static;
}

impl IntoStatic for Str<'_> {
    type Static = Str<'static>;
    #[inline]
    fn into_static(self) -> Str<'static> {
        Str::into_static(self)
    }
}

impl<T: IntoStatic> IntoStatic for Option<T> {
    type Static = Option<T::Static>;
    #[inline]
    fn into_static(self) -> Option<T::Static> {
        self.map(T::into_static)
    }
}

impl<T: IntoStatic> IntoStatic for Vec<T> {
    type Static = Vec<T::Static>;
    #[inline]
    fn into_static(self) -> Vec<T::Static> {
        self.into_iter().map(T::into_static).collect()
    }
}

impl<T: IntoStatic> IntoStatic for Box<[T]> {
    type Static = Box<[T::Static]>;
    #[inline]
    fn into_static(self) -> Box<[T::Static]> {
        self.into_vec().into_iter().map(T::into_static).collect()
    }
}

impl<T: IntoStatic> IntoStatic for Box<T> {
    type Static = Box<T::Static>;
    #[inline]
    fn into_static(self) -> Box<T::Static> {
        Box::new((*self).into_static())
    }
}

macro_rules! static_as_is {
    ($($t:ty),*) => {$(
        impl IntoStatic for $t {
            type Static = $t;
            #[inline]
            fn into_static(self) -> $t {
                self
            }
        }
    )*};
}

static_as_is!(u32, i64, bool, Signedness, FloatKind, ShapedKind, Dim, crate::IntBits, crate::FloatBits);

macro_rules! static_fields {
    ($($name:ident { $($f:ident),* })*) => {$(
        impl IntoStatic for $name<'_> {
            type Static = $name<'static>;
            #[inline]
            fn into_static(self) -> $name<'static> {
                $name { $($f: self.$f.into_static()),* }
            }
        }
    )*};
    (@enum $($name:ident { $($v:ident $({ $($f:ident),* })? $(($x:ident))?),* })*) => {$(
        impl IntoStatic for $name<'_> {
            type Static = $name<'static>;
            #[inline]
            fn into_static(self) -> $name<'static> {
                match self {
                    $($name::$v $({ $($f),* })? $(($x))? => $name::$v $({ $($f: $f.into_static()),* })? $(($x.into_static()))?),*
                }
            }
        }
    )*};
}

static_fields! {
    NamedAttr { name, value }
    FunctionType { inputs, results }
    Shaped { kind, shape, elem, extras }
    Extended { name, body, params }
}

static_fields! {
    @enum
    Type { Integer { signedness, width }, Float(x), Index, NoneType, Token, Complex(x), Tuple(x), Function(x), Shaped(x), Extended(x) }
    Attribute {
        Unit, Bool(x), Int { value, ty }, Float { value, ty }, Str { lit, ty }, Type(x), Array(x), Dict(x),
        SymbolRef(x), DenseArray { ty, values }, Builtin { name, body, ty }, Extended { ext, ty }
    }
}

impl Type<'_> {
    /// 复制成 `'static` 的（同 `self.clone().into_static()`）：整数、浮点这类常见的标量类型直接复制，不走两遍
    #[inline]
    pub fn to_static(&self) -> Type<'static> {
        match *self {
            Type::Integer { signedness, width } => Type::Integer { signedness, width },
            Type::Float(k) => Type::Float(k),
            Type::Index => Type::Index,
            Type::NoneType => Type::NoneType,
            Type::Token => Type::Token,
            ref t => t.clone().into_static(),
        }
    }
}

pub trait Reborrow {
    type Of<'s>
    where
        Self: 's;
    fn reborrow(&self) -> Self::Of<'_>;
}

impl Reborrow for Str<'_> {
    type Of<'s> = Str<'s> where Self: 's;
    #[inline]
    fn reborrow(&self) -> Str<'_> {
        Str::reborrow(self)
    }
}

impl<T: Reborrow> Reborrow for Option<T> {
    type Of<'s> = Option<T::Of<'s>> where Self: 's;
    #[inline]
    fn reborrow(&self) -> Self::Of<'_> {
        self.as_ref().map(T::reborrow)
    }
}

impl<T: Reborrow> Reborrow for Vec<T> {
    type Of<'s> = Vec<T::Of<'s>> where Self: 's;
    #[inline]
    fn reborrow(&self) -> Self::Of<'_> {
        self.iter().map(T::reborrow).collect()
    }
}

impl<T: Reborrow> Reborrow for Box<[T]> {
    type Of<'s> = Box<[T::Of<'s>]> where Self: 's;
    #[inline]
    fn reborrow(&self) -> Self::Of<'_> {
        self.iter().map(T::reborrow).collect()
    }
}

impl<T: Reborrow> Reborrow for Box<T> {
    type Of<'s> = Box<T::Of<'s>> where Self: 's;
    #[inline]
    fn reborrow(&self) -> Self::Of<'_> {
        Box::new((**self).reborrow())
    }
}

macro_rules! reborrow_as_is {
    ($($t:ty),*) => {$(
        impl Reborrow for $t {
            type Of<'s> = $t;
            #[inline]
            fn reborrow(&self) -> $t {
                self.clone()
            }
        }
    )*};
}

reborrow_as_is!(u32, i64, bool, Signedness, FloatKind, ShapedKind, Dim, crate::IntBits, crate::FloatBits);

macro_rules! reborrow_fields {
    ($($name:ident { $($f:ident),* })*) => {$(
        impl Reborrow for $name<'_> {
            type Of<'s> = $name<'s> where Self: 's;
            #[inline]
            fn reborrow(&self) -> $name<'_> {
                $name { $($f: self.$f.reborrow()),* }
            }
        }
    )*};
    (@enum $($name:ident { $($v:ident $({ $($f:ident),* })? $(($x:ident))?),* })*) => {$(
        impl Reborrow for $name<'_> {
            type Of<'s> = $name<'s> where Self: 's;
            #[inline]
            fn reborrow(&self) -> $name<'_> {
                match self {
                    $($name::$v $({ $($f),* })? $(($x))? => $name::$v $({ $($f: $f.reborrow()),* })? $(($x.reborrow()))?),*
                }
            }
        }
    )*};
}

reborrow_fields! {
    NamedAttr { name, value }
    FunctionType { inputs, results }
    Shaped { kind, shape, elem, extras }
    Extended { name, body, params }
}

reborrow_fields! {
    @enum
    Type { Integer { signedness, width }, Float(x), Index, NoneType, Token, Complex(x), Tuple(x), Function(x), Shaped(x), Extended(x) }
    Attribute {
        Unit, Bool(x), Int { value, ty }, Float { value, ty }, Str { lit, ty }, Type(x), Array(x), Dict(x),
        SymbolRef(x), DenseArray { ty, values }, Builtin { name, body, ty }, Extended { ext, ty }
    }
}

impl Extended<'_> {
    #[inline]
    pub fn owned(&self) -> Extended<'static> {
        Extended { name: own(&self.name), body: self.body.as_ref().map(own), params: self.params.iter().map(Attribute::owned).collect() }
    }
}

impl Type<'_> {
    pub fn owned(&self) -> Type<'static> {
        match self {
            Type::Integer { signedness, width } => Type::Integer { signedness: *signedness, width: *width },
            Type::Float(k) => Type::Float(*k),
            Type::Index => Type::Index,
            Type::NoneType => Type::NoneType,
            Type::Token => Type::Token,
            Type::Complex(e) => Type::Complex(e.owned().into()),
            Type::Tuple(ts) => Type::Tuple(Box::new(ts.iter().map(Type::owned).collect())),
            Type::Function(f) => Type::Function(alloc::boxed::Box::new(FunctionType { inputs: f.inputs.iter().map(Type::owned).collect(), results: f.results.iter().map(Type::owned).collect() })),
            Type::Shaped(s) => Type::Shaped(alloc::boxed::Box::new(Shaped { kind: s.kind, shape: s.shape.clone(), elem: s.elem.owned().into(), extras: s.extras.iter().map(Attribute::owned).collect() })),
            Type::Extended(e) => Type::Extended(alloc::boxed::Box::new(e.owned())),
        }
    }
}

impl Attribute<'_> {
    pub fn owned(&self) -> Attribute<'static> {
        let ty = |t: &Option<Type<'_>>| t.as_ref().map(Type::owned);
        match self {
            Attribute::Unit => Attribute::Unit,
            Attribute::Bool(b) => Attribute::Bool(*b),
            Attribute::Int { value, ty: t } => Attribute::Int { value: value.clone(), ty: ty(t) },
            Attribute::Float { value, ty: t } => Attribute::Float { value: value.clone(), ty: ty(t) },
            Attribute::Str { lit, ty: t } => Attribute::Str { lit: own(lit), ty: ty(t) },
            Attribute::Type(t) => Attribute::Type(t.owned()),
            Attribute::Array(xs) => Attribute::Array(xs.iter().map(Attribute::owned).collect()),
            Attribute::Dict(d) => Attribute::Dict(d.iter().map(|n| NamedAttr { name: own(&n.name), value: n.value.as_ref().map(Attribute::owned) }).collect()),
            Attribute::SymbolRef(p) => Attribute::SymbolRef(p.iter().map(own).collect()),
            Attribute::DenseArray { ty: t, values } => Attribute::DenseArray { ty: t.owned(), values: values.clone() },
            Attribute::Builtin { name, body, ty: t } => Attribute::Builtin { name: own(name), body: own(body), ty: ty(t) },
            Attribute::Extended { ext, ty: t } => Attribute::Extended { ext: alloc::boxed::Box::new(ext.owned()), ty: ty(t) },
        }
    }

    #[inline]
    pub fn dialect(name: &str, body: &str) -> Attribute<'static> {
        let body = (!body.is_empty()).then(|| Str::Owned(String::from(body)));
        Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Owned(name.into()), body, params: Vec::new() }), ty: None }
    }

    #[inline]
    pub fn dialect_with(name: &str, inner: impl Display) -> Attribute<'static> {
        Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Owned(name.into()), body: Some(Str::Owned(format!("<{inner}>"))), params: Vec::new() }), ty: None }
    }

    #[inline]
    pub fn i64(v: i64) -> Attribute<'static> {
        Attribute::of_int(v.into(), Type::int(64))
    }

    #[inline]
    pub fn i32(v: i64) -> Attribute<'static> {
        Attribute::of_int(v.into(), Type::int(32))
    }

    #[inline]
    pub fn of_int<'t>(value: i128, ty: Type<'t>) -> Attribute<'t> {
        Attribute::Int { value: crate::IntBits::of(value), ty: Some(ty) }
    }

    pub fn str(s: &str) -> Attribute<'static> {
        let mut lit = String::with_capacity(s.len());
        for b in s.bytes() {
            match b {
                b'\\' => lit.push_str("\\\\"),
                b' '..=b'~' if b != b'"' => lit.push(b as char),
                b => lit.push_str(&format!("\\{b:02X}")),
            }
        }
        Attribute::Str { lit: Str::Owned(lit), ty: None }
    }
}

impl<'a> Attribute<'a> {
    /// 换成类型 `ty`（`None` 为去掉类型）。整数 / 浮点常量按新类型规范化，不保留原文（如不带类型的 `1.5` 换成 `f64` 后
    /// 写 `1.500000e+00`，`i1` 写成 `true` / `false`）；按新类型读不出时原文不动、只换类型。其余属性只换自带的类型。
    /// 现在属性里存的是文本，按文本实现；常量改存数值后只改这里
    /// 整数值按类型 `ty` 读成的标量（浮点类型按数值换成浮点）
    fn retype_int(v: &crate::IntBits, ty: &Type<'_>) -> Option<super::Scalar> {
        match ty {
            Type::Float(k) if crate::WideFloat::wide(*k) => crate::WideFloat::of(*k, v.value()? as f64).map(super::Scalar::Wide),
            Type::Float(k) => crate::ApFloat::from_f64(*k, v.value()? as f64).map(super::Scalar::Float),
            t => Some(super::Scalar::Int(v.to_apint(t.int_width()?.0))),
        }
    }

    /// 浮点值按浮点类型 `ty` 读成的标量（种类相同时原值；不是浮点类型为 `None`）
    fn retype_float(v: &crate::FloatBits, ty: &Type<'_>) -> Option<super::Scalar> {
        let Type::Float(k) = ty else { return None };
        if v.kind() == *k {
            return v.to_scalar();
        }
        if crate::WideFloat::wide(*k) {
            return crate::WideFloat::of(*k, v.to_f64()?).map(super::Scalar::Wide);
        }
        crate::ApFloat::from_f64(*k, v.to_f64()?).map(super::Scalar::Float)
    }

    pub fn retyped(self, ty: Option<Type<'a>>) -> Self {
        let Some(ty) = ty else { return self.untyped() };
        match self {
            Self::Int { value, .. } => match Self::retype_int(&value, &ty) {
                Some(v) => v.into_attr(ty),
                None => Self::Int { value, ty: Some(ty) },
            },
            Self::Float { value, .. } => match Self::retype_float(&value, &ty) {
                Some(v) => v.into_attr(ty),
                None => Self::Float { value, ty: Some(ty) },
            },
            Self::Str { lit, .. } => Self::Str { lit, ty: Some(ty) },
            Self::Builtin { name, body, .. } => Self::Builtin { name, body, ty: Some(ty) },
            Self::Extended { ext, .. } => Self::Extended { ext, ty: Some(ty) },
            other => other,
        }
    }

    pub fn untyped(self) -> Self {
        match self {
            Self::Int { value, .. } => Self::Int { value, ty: None },
            Self::Float { value, .. } => Self::Float { value, ty: None },
            Self::Str { lit, .. } => Self::Str { lit, ty: None },
            Self::Builtin { name, body, .. } => Self::Builtin { name, body, ty: None },
            Self::Extended { ext, .. } => Self::Extended { ext, ty: None },
            other => other,
        }
    }
}

impl<'a> NamedAttr<'a> {
    /// 不带类型的整数属性 `name = v`（机器方言 op 的立即数字段这样写）
    #[inline]
    pub fn int(name: &'a str, v: i64) -> NamedAttr<'a> {
        NamedAttr { name: Str::Borrowed(name), value: Some(Attribute::Int { value: crate::IntBits::Small(v), ty: None }) }
    }

    #[inline]
    pub fn of(name: &'a str, value: Attribute<'a>) -> NamedAttr<'a> {
        NamedAttr { name: Str::Borrowed(name), value: (value != Attribute::Unit).then_some(value) }
    }

    /// 按名字稳定排序。非泛型的唯一实现：`#[mlir::op]` 生成的代码都调它，
    /// 免得每个 op 各自单态化一整套 `sort_by` 闭包（release 编译曾为此多花 25 分钟）
    #[inline(never)]
    pub fn sort_by_name(v: &mut [NamedAttr<'a>]) {
        v.sort_by(|a, b| a.name.cmp(&b.name));
    }
}

// The ids are plain numbers (they lost these with mlirformat's `ids!`)
static_as_is!(crate::OpId, crate::ValueId, crate::BlockId, crate::RegionId);

reborrow_as_is!(crate::OpId, crate::ValueId, crate::BlockId, crate::RegionId);
