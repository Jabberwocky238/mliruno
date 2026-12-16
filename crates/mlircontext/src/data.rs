//! The IR's data: ids, strings, types and attributes (borrowed from the old mliruno mlircontext)

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::hash;
use core::marker::PhantomData;
use core::ops;
use core::ptr::NonNull;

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
