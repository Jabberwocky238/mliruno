//! The IR's data: ids, strings, types and attributes (borrowed from the old mliruno mlircontext)

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::hash;
use core::marker::PhantomData;
use core::ops;
use core::ptr::NonNull;

use crate::Error;

macro_rules! ast {
    ($($(#[$m:meta])* $vis:vis $kw:ident $name:ident $(<$lt:lifetime>)? { $($body:tt)* })*) => {$(
        $(#[$m])*
        #[repr(C)]
        #[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
        $vis $kw $name $(<$lt>)? { $($body)* }
    )*};
}
macro_rules! keywords {
    ($($(#[$m:meta])* $vis:vis enum $name:ident { $($var:ident = $s:literal),* $(,)? })*) => {$(
        $(#[$m])*
        #[repr(C)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, ::serde::Serialize, ::serde::Deserialize)]
        $vis enum $name { $($var),* }

        impl ::core::fmt::Display for $name {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str(match self { $(Self::$var => $s),* })
            }
        }

        impl TryFrom<&str> for $name {
            type Error = ();
            #[inline]
            fn try_from(s: &str) -> Result<Self, ()> {
                match s { $($s => Ok(Self::$var),)* _ => Err(()) }
            }
        }
    )*};
}


// ---- common.rs (the IR's data) ----


keywords! {
    pub enum Signedness { Signless = "i", Signed = "si", Unsigned = "ui" }

    pub enum ShapedKind { Tensor = "tensor", MemRef = "memref", Vector = "vector" }

    pub enum FloatKind {
        F4E2M1FN = "f4E2M1FN", F6E2M3FN = "f6E2M3FN", F6E3M2FN = "f6E3M2FN", F8E5M2 = "f8E5M2", F8E4M3 = "f8E4M3",
        F8E4M3FN = "f8E4M3FN", F8E5M2FNUZ = "f8E5M2FNUZ", F8E4M3FNUZ = "f8E4M3FNUZ", F8E4M3B11FNUZ = "f8E4M3B11FNUZ",
        F8E3M4 = "f8E3M4", F8E8M0FNU = "f8E8M0FNU", BF16 = "bf16", F16 = "f16", TF32 = "tf32", F32 = "f32", F64 = "f64",
        F80 = "f80", F128 = "f128",
    }
}

ast! {
    pub struct NamedAttr<'a> {
        pub name: Str<'a>,
        pub value: Option<Attribute<'a>>,
    }

    #[derive(Default)]
    pub struct FunctionType<'a> {
        pub inputs: Vec<Type<'a>>,
        pub results: Vec<Type<'a>>,
    }

    pub enum Dim {
        Static(i64),
        Dynamic,
        Scalable(i64),
    }

    pub struct Shaped<'a> {
        pub kind: ShapedKind,
        pub shape: Option<Vec<Dim>>,
        pub elem: Box<Type<'a>>,
        pub extras: Vec<Attribute<'a>>,
    }

    pub struct Extended<'a> {
        pub name: Str<'a>,
        pub body: Option<Str<'a>>,
        pub params: Vec<Attribute<'a>>,
    }

    pub enum Type<'a> {
        Integer { signedness: Signedness, width: u32 },
        Float(FloatKind),
        Index,
        NoneType,
        Token,
        Complex(Box<Type<'a>>),
        /// 元素放在 `Box<Vec<..>>` 里（细指针），使 `Type` 只有 16 字节
        Tuple(Box<Vec<Type<'a>>>),
        Function(Box<FunctionType<'a>>),
        Shaped(Box<Shaped<'a>>),
        Extended(Box<Extended<'a>>),
    }

    pub enum Attribute<'a> {
        Unit,
        Bool(bool),
        Int { value: crate::IntBits, ty: Option<Type<'a>> },
        Float { value: crate::FloatBits, ty: Option<Type<'a>> },
        Str { lit: Str<'a>, ty: Option<Type<'a>> },
        Type(Type<'a>),
        Array(Vec<Attribute<'a>>),
        Dict(Vec<NamedAttr<'a>>),
        SymbolRef(Vec<Str<'a>>),
        /// 元素按元素类型存数值：整数存值（无符号类型存无符号值，`i1` 的 true 为 1），浮点存位
        DenseArray { ty: Type<'a>, values: Box<[i64]> },
        Builtin { name: Str<'a>, body: Str<'a>, ty: Option<Type<'a>> },
        Extended { ext: Box<Extended<'a>>, ty: Option<Type<'a>> },
    }
}

/// `none`: what an op struct built with `Default` holds until its types are set
impl Default for Type<'_> {
    #[inline]
    fn default() -> Self {
        Type::NoneType
    }
}

/// The unit attribute
impl Default for Attribute<'_> {
    #[inline]
    fn default() -> Self {
        Attribute::Unit
    }
}

impl Type<'_> {
    pub const I1: Type<'static> = Type::Integer { signedness: Signedness::Signless, width: 1 };

    #[inline]
    pub const fn int(width: u32) -> Type<'static> {
        Type::Integer { signedness: Signedness::Signless, width }
    }
}

// ---- ids.rs ----

macro_rules! ids {
    ($($(#[$m:meta])* $id:ident;)*) => {$(
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, ::serde::Serialize, ::serde::Deserialize)]
        pub struct $id(core::num::NonZeroU64);

        impl $id {
            /// The `index`th id of segment `seg`
            #[inline]
            pub const fn at(seg: u32, index: u32) -> Self {
                match core::num::NonZeroU64::new(((seg as u64 + 1) << 32) | index as u64) {
                    Some(n) => Self(n),
                    None => unreachable!(),
                }
            }

            #[inline]
            pub const fn raw(self) -> u64 {
                self.0.get()
            }

            #[inline]
            pub const fn from_raw(raw: u64) -> Self {
                match core::num::NonZeroU64::new(raw) {
                    Some(n) => Self(n),
                    None => unreachable!(),
                }
            }
        }

        /// No id yet: what an op struct built with `Default` holds until the field is set
        impl Default for $id {
            #[inline]
            fn default() -> Self {
                Self(core::num::NonZeroU64::MAX)
            }
        }

        impl Id for $id {
            #[inline]
            fn seg(self) -> u32 {
                ((self.0.get() >> 32) - 1) as u32
            }

            #[inline]
            fn index(self) -> u32 {
                self.0.get() as u32
            }
        }

    )*};
}

ids! {
    /// An op
    OpId;
    /// An SSA value: an op's result or a block's argument
    ValueId;
    /// A block
    BlockId;
    /// A region
    RegionId;
}

// ---- text.rs ----

const OWNED: usize = 1 << (usize::BITS - 1);

pub struct Str<'a> {
    ptr: NonNull<u8>,
    len: usize,
    _text: PhantomData<&'a str>,
}

unsafe impl Send for Str<'_> {}

unsafe impl Sync for Str<'_> {}

impl<'a> Str<'a> {
    #[allow(non_snake_case)]
    #[inline]
    pub const fn Borrowed(s: &'a str) -> Self {
        let ptr = unsafe { NonNull::new_unchecked(s.as_ptr().cast_mut()) };
        Self { ptr, len: s.len(), _text: PhantomData }
    }

    #[allow(non_snake_case)]
    #[inline]
    pub fn Owned(s: String) -> Self {
        Self::boxed(s.into_boxed_str())
    }

    #[inline]
    fn boxed(b: Box<str>) -> Self {
        let len = b.len();
        let ptr = unsafe { NonNull::new_unchecked(Box::into_raw(b).cast::<u8>()) };
        Self { ptr, len: len | OWNED, _text: PhantomData }
    }

    #[inline]
    pub fn is_owned(&self) -> bool {
        self.len & OWNED != 0
    }

    #[inline]
    pub fn borrowed(&self) -> Option<&'a str> {
        (!self.is_owned()).then(|| unsafe { Self::text(self.ptr, self.len) })
    }

    #[inline]
    pub fn as_str(&self) -> &str {
        unsafe { Self::text(self.ptr, self.len & !OWNED) }
    }

    #[inline]
    unsafe fn text<'t>(ptr: NonNull<u8>, len: usize) -> &'t str {
        unsafe { core::str::from_utf8_unchecked(core::slice::from_raw_parts(ptr.as_ptr(), len)) }
    }

    pub fn into_owned(self) -> String {
        match self.borrowed() {
            Some(s) => String::from(s),
            None => {
                let me = core::mem::ManuallyDrop::new(self);
                let b = unsafe { Box::from_raw(core::ptr::slice_from_raw_parts_mut(me.ptr.as_ptr(), me.len & !OWNED) as *mut str) };
                String::from(b)
            }
        }
    }

    pub fn into_static(self) -> Str<'static> {
        if self.is_owned() {
            let me = core::mem::ManuallyDrop::new(self);
            Str { ptr: me.ptr, len: me.len, _text: PhantomData }
        } else {
            Str::Owned(String::from(self.as_str()))
        }
    }

    #[inline]
    pub fn reborrow(&self) -> Str<'_> {
        Str::Borrowed(self.as_str())
    }
}

impl Drop for Str<'_> {
    #[inline]
    fn drop(&mut self) {
        if self.is_owned() {
            drop(unsafe { Box::from_raw(core::ptr::slice_from_raw_parts_mut(self.ptr.as_ptr(), self.len & !OWNED) as *mut str) });
        }
    }
}

impl Clone for Str<'_> {
    #[inline]
    fn clone(&self) -> Self {
        if self.is_owned() { Self::boxed(Box::from(self.as_str())) } else { Self { ptr: self.ptr, len: self.len, _text: PhantomData } }
    }
}

impl Default for Str<'_> {
    #[inline]
    fn default() -> Self {
        Str::Borrowed("")
    }
}

impl ops::Deref for Str<'_> {
    type Target = str;
    #[inline]
    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl AsRef<str> for Str<'_> {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl core::borrow::Borrow<str> for Str<'_> {
    #[inline]
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Debug for Str<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}

impl fmt::Display for Str<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), f)
    }
}

impl<'b> PartialEq<Str<'b>> for Str<'_> {
    #[inline]
    fn eq(&self, o: &Str<'b>) -> bool {
        self.as_str() == o.as_str()
    }
}

impl Eq for Str<'_> {}

impl PartialOrd for Str<'_> {
    #[inline]
    fn partial_cmp(&self, o: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Str<'_> {
    #[inline]
    fn cmp(&self, o: &Self) -> core::cmp::Ordering {
        self.as_str().cmp(o.as_str())
    }
}

impl hash::Hash for Str<'_> {
    #[inline]
    fn hash<H: hash::Hasher>(&self, h: &mut H) {
        self.as_str().hash(h)
    }
}

macro_rules! str_eq {
    ($($t:ty),*) => {$(
        impl PartialEq<$t> for Str<'_> {
            #[inline]
            fn eq(&self, o: &$t) -> bool {
                self.as_str() == &o[..]
            }
        }

        impl PartialEq<Str<'_>> for $t {
            #[inline]
            fn eq(&self, o: &Str<'_>) -> bool {
                &self[..] == o.as_str()
            }
        }
    )*};
}

str_eq!(str, &str, String, Cow<'_, str>);

impl<'a> From<&'a str> for Str<'a> {
    #[inline]
    fn from(s: &'a str) -> Self {
        Str::Borrowed(s)
    }
}

impl<'a> From<&'a String> for Str<'a> {
    #[inline]
    fn from(s: &'a String) -> Self {
        Str::Borrowed(s)
    }
}

impl From<String> for Str<'_> {
    #[inline]
    fn from(s: String) -> Self {
        Str::Owned(s)
    }
}

impl From<Box<str>> for Str<'_> {
    #[inline]
    fn from(s: Box<str>) -> Self {
        Self::boxed(s)
    }
}

impl From<char> for Str<'_> {
    #[inline]
    fn from(c: char) -> Self {
        Str::Owned(String::from(c))
    }
}

impl<'a> From<Cow<'a, str>> for Str<'a> {
    #[inline]
    fn from(s: Cow<'a, str>) -> Self {
        match s {
            Cow::Borrowed(s) => Str::Borrowed(s),
            Cow::Owned(s) => Str::Owned(s),
        }
    }
}

impl<'a> From<Str<'a>> for Cow<'a, str> {
    #[inline]
    fn from(s: Str<'a>) -> Self {
        match s.borrowed() {
            Some(b) => Cow::Borrowed(b),
            None => Cow::Owned(s.into_owned()),
        }
    }
}

impl From<Str<'_>> for String {
    #[inline]
    fn from(s: Str<'_>) -> Self {
        s.into_owned()
    }
}

impl<'s> FromIterator<&'s str> for Str<'_> {
    fn from_iter<I: IntoIterator<Item = &'s str>>(it: I) -> Self {
        Str::Owned(it.into_iter().collect())
    }
}

impl FromIterator<char> for Str<'_> {
    fn from_iter<I: IntoIterator<Item = char>>(it: I) -> Self {
        Str::Owned(it.into_iter().collect())
    }
}

impl FromIterator<String> for Str<'_> {
    fn from_iter<I: IntoIterator<Item = String>>(it: I) -> Self {
        Str::Owned(it.into_iter().collect())
    }
}

impl serde::Serialize for Str<'_> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

impl<'de> serde::Deserialize<'de> for Str<'_> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d).map(Str::Owned)
    }
}

// ---- names.rs ----

/// An id kept by segment: an IR splits its ids into segments that are built (and named) apart
pub trait Id: Copy {
    fn seg(self) -> u32;
    fn index(self) -> u32;
}

// ---- 类型与属性的构造、查询 ----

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
            _ => Attribute::Int { value: crate::IntBits::of(v), ty: Some(ty) },
        }
    }

    #[inline]
    pub fn index(v: i64) -> Attribute<'a> {
        Attribute::Int { value: crate::IntBits::Small(v), ty: Some(Type::Index) }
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
        Attribute::Array(v.iter().map(|&x| Attribute::Int { value: crate::IntBits::Small(x), ty: None }).collect())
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
            Attribute::Int { .. } => self.int().map(|v| v != 0),
            _ => None,
        }
    }

    /// 整数属性的值（放得进 `i64` 时）
    pub fn as_i64(&self) -> Option<i64> {
        i64::try_from(self.int()?).ok()
    }

    /// 整数字面量不按类型位宽截断的原值（`as_bool` / `as_i64` 用；对外读整数走 `int_at` / `int_own` / `as_i64`）
    fn int(&self) -> Option<i128> {
        let Attribute::Int { value, .. } = self else { return None };
        value.value()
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

    /// 以 `, ` 分隔的类型；收切片或借来的类型的迭代器（打印时不必先复制一份）
    pub fn join<'t, 'b: 't>(ts: impl IntoIterator<Item = &'t Type<'b>>) -> String {
        let mut out = String::new();
        for (i, t) in ts.into_iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(&format!("{t}"));
        }
        out
    }

    pub fn i1_like(&self) -> Type<'a> {
        match self {
            Type::Shaped(s) => Type::Shaped(alloc::boxed::Box::new(Shaped { kind: s.kind, shape: s.shape.clone(), elem: Box::new(Type::I1), extras: s.extras.clone() })),
            _ => Type::I1,
        }
    }
}
