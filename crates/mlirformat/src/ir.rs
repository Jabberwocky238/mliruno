//! The IR's data: ids, names and strings, modules and operations, types and attributes, and
//! the verification of an IR

#[allow(unused_imports)]
use crate::op::*;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use crate::parse::Parser;
use alloc::borrow::Cow;
use core::marker::PhantomData;
use core::ptr::NonNull;
use core::hash;
use core::ops;
use alloc::collections::BTreeMap;
use core::ops::Range;
use alloc::string::ToString;
use crate::MlirOpt;
use crate::AffineMap;
use crate::IntegerSet;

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

/// A file of MLIR: its items, and the IR their ops' blocks and regions are in
#[derive(Debug, Clone, Default)]
pub struct Module<'a> {
    pub items: Vec<Item<'a>>,
    /// The blocks and regions of the items' ops, and the names of their values and blocks
    pub ir: crate::Ir<'a>,
}

ast! {
    pub enum Item<'a> {
        AttrAlias { name: Str<'a>, value: Attribute<'a> },
        TypeAlias { name: Str<'a>, ty: Type<'a> },
        Metadata { body: Str<'a> },
        Op(Operation<'a>),
    }

    /// An op: its values, blocks and regions are ids of the [`Ir`](crate::Ir) that holds it
    #[derive(Default)]
    pub struct Operation<'a> {
        pub results: Vec<ValueId>,
        pub name: Str<'a>,
        pub operands: Vec<ValueId>,
        pub successors: Vec<BlockId>,
        pub properties: Option<Attribute<'a>>,
        pub regions: Vec<RegionId>,
        pub attributes: Vec<NamedAttr<'a>>,
        pub ty: FunctionType<'a>,
        pub loc: Option<Str<'a>>,
    }

    pub struct BlockArg<'a> {
        pub value: ValueId,
        pub ty: Type<'a>,
        pub loc: Option<Str<'a>>,
    }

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
        Tuple(Box<[Type<'a>]>),
        Function(Box<FunctionType<'a>>),
        Shaped(Box<Shaped<'a>>),
        Extended(Box<Extended<'a>>),
    }

    pub enum Attribute<'a> {
        Unit,
        Bool(bool),
        Int { lit: Str<'a>, ty: Option<Type<'a>> },
        Float { lit: Str<'a>, ty: Option<Type<'a>> },
        Str { lit: Str<'a>, ty: Option<Type<'a>> },
        Type(Type<'a>),
        Array(Vec<Attribute<'a>>),
        Dict(Vec<NamedAttr<'a>>),
        SymbolRef(Vec<Str<'a>>),
        DenseArray { ty: Type<'a>, values: Box<[Str<'a>]> },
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

impl Extended<'_> {
    #[inline]
    pub fn inner(&self) -> Option<&str> {
        self.body.as_deref()?.strip_prefix('<')?.strip_suffix('>')
    }

    /// The domain of an `!smt.array<[domain -> range]>`, the domain types of an
    /// `!smt.func<(domain..) range>`
    pub fn smt_domain(&self) -> Option<alloc::vec::Vec<Type<'static>>> {
        if self.name == "smt.func" {
            let inner = self.inner()?.trim();
            return crate::Parser::read(inner, |p| {
                p.expect("(")?;
                let ts = if p.eat(")") { alloc::vec::Vec::new() } else { p.list(")", crate::Parser::ty)? };
                p.ty()?;
                Ok(ts.into_iter().map(|t| t.owned()).collect())
            })
            .ok();
        }
        let domain = self.inner()?.trim().strip_prefix('[')?.strip_suffix(']')?.split_once("->")?.0;
        crate::Parser::read(domain.trim(), |p| p.ty()).ok().map(|t| alloc::vec![t.owned()])
    }

    pub fn shaped_elem(&self) -> Option<Type<'static>> {
        // `!wasmssa<local ref to t>`: `t`
        if self.name == "wasmssa"
            && let Some(t) = self.inner()?.strip_prefix("local ref to ")
        {
            return crate::Parser::read(t.trim(), |p| p.ty()).ok().map(|t| t.owned());
        }
        // `!smt.array<[domain -> range]>` and `!smt.func<(domain..) range>`: the range
        if self.name == "smt.array" {
            let range = self.inner()?.trim().strip_prefix('[')?.strip_suffix(']')?.rsplit_once("->")?.1;
            return crate::Parser::read(range.trim(), |p| p.ty()).ok().map(|t| t.owned());
        }
        if self.name == "smt.func" {
            let inner = self.inner()?.trim().strip_prefix('(')?;
            let mut depth = 0usize;
            let close = inner.char_indices().find_map(|(i, c)| match c {
                '(' | '<' | '[' => { depth += 1; None }
                ')' if depth == 0 => Some(i),
                ')' | '>' | ']' => { depth = depth.saturating_sub(1); None }
                _ => None,
            })?;
            return crate::Parser::read(inner[close + 1..].trim(), |p| p.ty()).ok().map(|t| t.owned());
        }
        let body = self.body.as_deref()?.strip_prefix('<')?;
        let mut depth = 0usize;
        let end = body.char_indices().find_map(|(i, c)| {
            match c {
                '<' | '(' | '[' | '{' => depth += 1,
                '>' | ')' | ']' | '}' if depth == 0 => return Some(i),
                '>' | ')' | ']' | '}' => depth -= 1,
                ',' if depth == 0 => return Some(i),
                _ => {}
            }
            None
        })?;
        if let Ok(t) = crate::Parser::read(body[..end].trim(), |p| p.ty()) {
            return Some(t.owned());
        }
        let shaped = format!("vector<{}>", body[..end].trim());
        match crate::Parser::read(&shaped, |p| p.ty()).ok()? {
            Type::Shaped(s) => Some(s.elem.owned()),
            _ => None,
        }
    }
}

impl Operation<'_> {
    pub(crate) fn shrink_to_fit(&mut self) {
        self.results.shrink_to_fit();
        self.operands.shrink_to_fit();
        self.successors.shrink_to_fit();
        self.regions.shrink_to_fit();
        self.attributes.shrink_to_fit();
        if let Some(Attribute::Dict(d)) = &mut self.properties {
            d.shrink_to_fit();
        }
        self.ty.inputs.shrink_to_fit();
        self.ty.results.shrink_to_fit();
    }
}

impl Type<'_> {
    pub const I1: Type<'static> = Type::Integer { signedness: Signedness::Signless, width: 1 };

    #[inline]
    pub const fn int(width: u32) -> Type<'static> {
        Type::Integer { signedness: Signedness::Signless, width }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{line}:{col}: {msg}")]
pub struct ParseError {
    pub offset: usize,
    pub line: usize,
    pub col: usize,
    pub msg: String,
}

impl ParseError {
    pub fn at(src: &str, offset: usize, msg: impl Into<String>) -> Self {
        let before = &src[..offset.min(src.len())];
        let line = before.matches('\n').count() + 1;
        let col = offset - before.rfind('\n').map_or(0, |i| i + 1) + 1;
        Self { offset, line, col, msg: msg.into() }
    }

    #[inline]
    pub fn unplaced(offset: usize, msg: impl Into<String>) -> Self {
        Self { offset, line: 0, col: 0, msg: msg.into() }
    }

    pub fn placed(self, src: &str) -> Self {
        match self.line {
            0 => Self::at(src, self.offset, self.msg),
            _ => self,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Error(pub String);

impl From<&str> for Error {
    #[inline]
    fn from(s: &str) -> Self {
        Self(s.into())
    }
}

impl From<String> for Error {
    #[inline]
    fn from(s: String) -> Self {
        Self(s)
    }
}

impl serde::ser::Error for Error {
    #[inline]
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Self(format!("{msg}"))
    }
}

impl serde::de::Error for Error {
    #[inline]
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Self(format!("{msg}"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SymKind {
    Type,
    Attr,
}

impl SymKind {
    pub const fn sigil(self) -> char {
        match self {
            Self::Type => '!',
            Self::Attr => '#',
        }
    }
}

/// An [`Operation`] is the form an op takes in text, never an op
impl<'a> !Op<'a> for Operation<'a> {}

impl crate::IntoStatic for Module<'_> {
    type Static = Module<'static>;

    fn into_static(self) -> Module<'static> {
        Module { items: self.items.into_iter().map(|i| crate::IntoStatic::into_static(i)).collect(), ir: crate::IntoStatic::into_static(self.ir) }
    }
}

impl<'a> Module<'a> {
    /// The ops at its top, in order
    pub fn ops(&self) -> impl Iterator<Item = &Operation<'a>> {
        self.items.iter().filter_map(|i| if let Item::Op(op) = i { Some(op) } else { None })
    }

    /// Its first op at the top
    pub fn first_op(&self) -> Option<&Operation<'a>> {
        self.ops().next()
    }

    pub fn aliases(&self) -> Vec<(String, String)> {
        self.items
            .iter()
            .filter_map(|i| match i {
                Item::AttrAlias { name, value } => Some((String::from(&**name), alloc::format!("{value}"))),
                _ => None,
            })
            .collect()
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

        impl crate::IntoStatic for $id {
            type Static = $id;
            #[inline]
            fn into_static(self) -> $id {
                self
            }
        }

        impl crate::Reborrow for $id {
            type Of<'s> = $id where Self: 's;
            #[inline]
            fn reborrow(&self) -> $id {
                *self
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

/// A `T` for each id `K`, by segment; an id never set reads as the fill
#[derive(Debug, Clone)]
pub struct IdVec<K, T> {
    base: u32,
    segs: Vec<Vec<T>>,
    fill: T,
    _k: core::marker::PhantomData<K>,
}

impl<K: Id, T: Clone + Default> Default for IdVec<K, T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<K, T> IdVec<K, T> {
    pub const fn new(fill: T) -> Self {
        Self { base: 0, segs: Vec::new(), fill, _k: core::marker::PhantomData }
    }
}

impl<K: Id, T: Clone> IdVec<K, T> {
    #[inline]
    pub fn get(&self, k: K) -> &T {
        self.segs.get(k.seg().wrapping_sub(self.base) as usize).and_then(|s| s.get(k.index() as usize)).unwrap_or(&self.fill)
    }

    pub fn get_mut(&mut self, k: K) -> &mut T {
        let fill = self.fill.clone();
        let (row, i) = (self.row(k.seg()), k.index() as usize);
        if row.len() <= i {
            row.resize(i + 1, fill);
        }
        &mut row[i]
    }

    fn row(&mut self, seg: u32) -> &mut Vec<T> {
        if self.segs.is_empty() {
            self.base = seg;
        } else if seg < self.base {
            self.segs.splice(0..0, (seg..self.base).map(|_| Vec::new()));
            self.base = seg;
        }
        let s = (seg - self.base) as usize;
        if self.segs.len() <= s {
            self.segs.resize_with(s + 1, Vec::new);
        }
        &mut self.segs[s]
    }

    pub fn push(&mut self, seg: u32, v: T) -> u32 {
        let row = self.row(seg);
        row.push(v);
        row.len() as u32 - 1
    }

    pub fn take_row(&mut self, seg: u32) -> Vec<T> {
        core::mem::take(self.row(seg))
    }

    pub fn put_row(&mut self, seg: u32, row: Vec<T>) {
        *self.row(seg) = row;
    }

    pub fn entries_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.segs.iter_mut().flatten()
    }

    #[inline]
    pub fn set(&mut self, k: K, v: T) {
        *self.get_mut(k) = v;
    }

    /// Each `T` mapped by `f`
    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> IdVec<K, U> {
        IdVec { base: self.base, segs: self.segs.into_iter().map(|r| r.into_iter().map(&mut f).collect()).collect(), fill: f(self.fill), _k: core::marker::PhantomData }
    }

    /// Takes over every segment `other` has rows in
    pub fn absorb(&mut self, other: &mut Self) {
        let base = other.base;
        for (k, row) in other.segs.iter_mut().enumerate() {
            if !row.is_empty() {
                *self.row(base + k as u32) = core::mem::take(row);
            }
        }
    }
}

/// How a written name begins: a number (`%3`), or a string the table keeps (`%arg0`, `%c42`)
#[derive(Clone, Copy, Debug)]
pub enum Head {
    Num(u32),
    Str(u32),
}

/// A written value's name: its head, and its place in its pack (`%x#1`) when it has one
#[derive(Clone, Copy, Debug)]
pub struct Name {
    pub head: Head,
    pub index: Option<u32>,
}

/// Where a string head is kept: the segment of the id it names, its place there
#[derive(Debug, Clone, Copy)]
pub struct StrAt(pub u32, pub u32);

impl Id for StrAt {
    fn seg(self) -> u32 {
        self.0
    }

    fn index(self) -> u32 {
        self.1
    }
}

/// The names of one region
#[derive(Debug, Clone)]
struct Scope<'a, V, B> {
    /// A pack's name, where its values start in `ids`, how many there are; sorted once sealed
    values: Vec<(Str<'a>, u32, u32)>,
    ids: Vec<V>,
    labels: Vec<(Str<'a>, B)>,
    /// How many values the scope around had when this one opened: the names this one may not take
    cut: u32,
}

/// The names of an IR's values `V` and blocks `B`: read in, a stack of scopes from name to id;
/// written out, each id's name
#[derive(Debug, Clone)]
pub struct NameTable<'a, V, B> {
    scopes: Vec<Scope<'a, V, B>>,
    /// Written: each value's name
    names: IdVec<V, Option<Name>>,
    /// Written: each block's label: its number in its region (`^bb<n>`) or the name it was read with
    labels: IdVec<B, Option<Head>>,
    /// Written: the packs an op's results are named in, by their first result: where each starts
    packs: BTreeMap<V, Vec<u32>>,
    strs: IdVec<StrAt, Str<'a>>,
    nums: Vec<String>,
    bbs: Vec<String>,
}

impl<V, B> Default for NameTable<'_, V, B> {
    fn default() -> Self {
        Self {
            scopes: alloc::vec![Scope { values: Vec::new(), ids: Vec::new(), labels: Vec::new(), cut: 0 }],
            names: IdVec::new(None),
            labels: IdVec::new(None),
            packs: BTreeMap::new(),
            strs: IdVec::new(Str::Borrowed("")),
            nums: Vec::new(),
            bbs: Vec::new(),
        }
    }
}

impl<'a, V: Copy, B: Copy> NameTable<'a, V, B> {
    /// How many values the innermost scope holds: the `cut` of a region opened now
    pub fn mark(&self) -> u32 {
        self.top().ids.len() as u32
    }

    /// Opens a region's scope; `cut` is the [`mark`](Self::mark) of the scope around when the
    /// region's op was defined: an inner name may not shadow an outer one defined before
    pub fn push(&mut self, cut: u32) {
        self.scopes.push(Scope { values: Vec::new(), ids: Vec::new(), labels: Vec::new(), cut });
    }

    pub fn pop(&mut self) {
        self.scopes.pop();
    }

    /// Names the pack `ids` (an op's results, or one block argument) in the innermost scope
    pub fn define(&mut self, name: Str<'a>, ids: &[V]) {
        let s = self.top_mut();
        s.values.push((name, s.ids.len() as u32, ids.len() as u32));
        s.ids.extend_from_slice(ids);
    }

    /// Names a block of the innermost scope's region
    pub fn label(&mut self, name: Str<'a>, block: B) {
        self.top_mut().labels.push((name, block));
    }

    /// Ends the innermost scope's definitions: a name defined twice, or shadowing a visible outer
    /// one, is an error. Lookups in it come after.
    pub fn seal(&mut self) -> Result<(), Error> {
        self.seal_shadowing(0)
    }

    /// [`seal`](Self::seal), but the first `shadows` values defined in the scope (a region's entry
    /// arguments named after its op's operands, as `emitc.expression` reads) may shadow outer names
    pub fn seal_shadowing(&mut self, shadows: u32) -> Result<(), Error> {
        let (scope, outer) = self.scopes.split_last_mut().expect("a scope");
        sort(&mut scope.values, |v| &v.0).map_err(|n| format!("redefinition of SSA value '%{n}'"))?;
        sort(&mut scope.labels, |l| &l.0).map_err(|n| format!("redefinition of block '^{n}'"))?;
        let cuts = outer.iter().skip(1).map(|s| s.cut).chain([scope.cut]);
        let seen = |name: &str| outer.iter().zip(cuts.clone()).any(|(s, cut)| s.values.binary_search_by(|(k, ..)| (**k).cmp(name)).is_ok_and(|i| s.values[i].1 < cut));
        match scope.values.iter().find(|(n, at, _)| *at >= shadows && seen(n)) {
            Some((n, ..)) => Err(format!("redefinition of SSA value '%{n}'").into()),
            None => Ok(()),
        }
    }

    /// The value `%name#index` names, from the innermost sealed scope out
    pub fn value(&self, name: &str, index: Option<u32>) -> Result<V, Error> {
        let pack = self.scopes.iter().rev().find_map(|s| s.pack(name)).ok_or_else(|| format!("use of undefined value %{name}"))?;
        pack.get(index.unwrap_or(0) as usize).copied().ok_or_else(|| format!("%{name}#{} is out of range", index.unwrap_or(0)).into())
    }

    /// The block `name` labels in the innermost (sealed) scope: a successor is its region's
    pub fn block(&self, name: &str) -> Result<B, Error> {
        let s = self.top();
        s.labels.binary_search_by(|(k, _)| (**k).cmp(name)).map(|i| s.labels[i].1).map_err(|_| format!("reference to an undefined block ^{name}").into())
    }

    fn top(&self) -> &Scope<'a, V, B> {
        self.scopes.last().expect("a scope")
    }

    fn top_mut(&mut self) -> &mut Scope<'a, V, B> {
        self.scopes.last_mut().expect("a scope")
    }
}

/// Writing
impl<'a, V: Id + Ord, B: Id> NameTable<'a, V, B> {
    /// Names `v`
    pub fn name(&mut self, v: V, name: Option<Name>) {
        self.names.set(v, name);
    }

    pub fn is_named(&self, v: V) -> bool {
        self.names.get(v).is_some()
    }

    /// Numbers `b` in its region: it is written `^bb<n>`
    pub fn number(&mut self, b: B, n: u32) {
        self.labels.set(b, Some(Head::Num(n)));
    }

    /// Labels `b` as `head` says (a name it was read with: [`head`](Self::head))
    pub fn label_as(&mut self, b: B, head: Head) {
        self.labels.set(b, Some(head));
    }

    /// Takes `b`'s label away: it is written without one
    pub fn unlabel(&mut self, b: B) {
        self.labels.set(b, None);
    }

    /// Keeps the string head `s` of a name in segment `seg`
    pub fn head(&mut self, seg: u32, s: impl Into<Str<'a>>) -> Head {
        Head::Str(self.strs.push(seg, s.into()))
    }

    /// Names an op's results in packs starting at `starts`; `first` is its first result
    pub fn packs(&mut self, first: V, starts: Vec<u32>) {
        self.packs.insert(first, starts);
    }

    /// Where the packs of the op whose first result is `first` start (one pack unless set)
    pub fn packs_of(&self, first: V) -> &[u32] {
        self.packs.get(&first).map_or(&[0][..], |g| &g[..])
    }

    /// Moves the numbers of the names by `values`, and respells the `%arg<k>` heads at `args` from
    /// `arg`: a segment named apart, taking its place after the others
    pub fn shift(&mut self, values: u32, args: &[(StrAt, u32)], arg: u32) {
        for name in self.names.entries_mut().flatten() {
            if let Head::Num(i) = &mut name.head {
                *i += values;
            }
        }
        for (at, k) in args {
            *self.strs.get_mut(*at) = Str::Owned(format!("arg{}", k + arg));
        }
    }

    /// Takes over every segment of names `apart` wrote
    pub fn absorb(&mut self, apart: &mut Self) {
        self.names.absorb(&mut apart.names);
        self.labels.absorb(&mut apart.labels);
        self.strs.absorb(&mut apart.strs);
        self.packs.append(&mut apart.packs);
    }

    /// The name `v` was read with (a string head), and its place in its pack
    pub fn read_name(&self, v: V) -> Option<(Str<'a>, Option<u32>)> {
        match *self.names.get(v) {
            Some(Name { head: Head::Str(i), index }) => Some((self.strs.get(StrAt(v.seg(), i)).clone(), index)),
            _ => None,
        }
    }

    /// The label `b` was read with
    pub fn read_label(&self, b: B) -> Option<Str<'a>> {
        match *self.labels.get(b) {
            Some(Head::Str(i)) => Some(self.strs.get(StrAt(b.seg(), i)).clone()),
            _ => None,
        }
    }

    /// Takes the names `apart` wrote for segment `seg`
    pub fn take_seg(&mut self, seg: u32, apart: &mut Self) {
        self.names.put_row(seg, apart.names.take_row(seg));
        self.labels.put_row(seg, apart.labels.take_row(seg));
        self.strs.put_row(seg, apart.strs.take_row(seg));
        self.packs.append(&mut apart.packs);
    }

    /// Spells the numbers below `max` and the block labels below `bbs`, in parallel on `x`
    pub fn spell<X: moremath::Executor + Sync>(&mut self, max: u32, bbs: usize, x: &X) {
        let max = max as usize;
        let step = max.div_ceil(x.threads() * 4).max(1);
        let runs: Vec<_> = (0..max).step_by(step).map(|from| move || (from..(from + step).min(max)).map(|i| format!("{i}")).collect::<Vec<_>>()).collect();
        self.nums = x.execute(runs).into_iter().flatten().collect();
        self.bbs = (0..bbs).map(|i| format!("bb{i}")).collect();
    }

    fn spelled(&self, h: Head, seg: u32) -> &str {
        match h {
            Head::Num(i) => &self.nums[i as usize],
            Head::Str(i) => self.strs.get(StrAt(seg, i)),
        }
    }

    /// `v`'s name and its place in its pack, as it is written; `None` when it was not named
    pub fn spelling(&self, v: V) -> Option<(&str, Option<u32>)> {
        let Name { head, index } = (*self.names.get(v))?;
        Some((self.spelled(head, v.seg()), index))
    }

    /// `v` written with its sigil, `%x#1`
    pub fn print(&self, v: V) -> String {
        match self.spelling(v) {
            Some((name, Some(k))) => format!("%{name}#{k}"),
            Some((name, None)) => format!("%{name}"),
            None => String::from("%<<UNKNOWN SSA VALUE>>"),
        }
    }

    /// Writes `v` with its sigil, `%x#1`
    pub fn write(&self, v: V, out: &mut dyn core::fmt::Write) -> core::fmt::Result {
        match self.spelling(v) {
            Some((name, Some(k))) => write!(out, "%{name}#{k}"),
            Some((name, None)) => write!(out, "%{name}"),
            None => out.write_str("%<<UNKNOWN SSA VALUE>>"),
        }
    }

    /// The label `b` is written with, without its sigil (`bb0`, or the name it was read with)
    pub fn label_of(&self, b: B) -> &str {
        match (*self.labels.get(b)).expect("a labeled block") {
            Head::Num(n) => &self.bbs[n as usize],
            head => self.spelled(head, b.seg()),
        }
    }

    /// Whether `b` has a label
    pub fn is_labeled(&self, b: B) -> bool {
        self.labels.get(b).is_some()
    }
}

impl<V, B> Scope<'_, V, B> {
    fn pack(&self, name: &str) -> Option<&[V]> {
        let i = self.values.binary_search_by(|(k, ..)| (**k).cmp(name)).ok()?;
        let (_, start, len) = self.values[i];
        Some(&self.ids[start as usize..(start + len) as usize])
    }
}

fn sort<'a, T>(xs: &mut [T], key: impl Fn(&T) -> &Str<'a>) -> Result<(), Str<'a>> {
    xs.sort_unstable_by(|a, b| key(a).cmp(key(b)));
    xs.windows(2).find(|w| key(&w[0]) == key(&w[1])).map_or(Ok(()), |w| Err(key(&w[0]).clone()))
}

impl<V, B> crate::IntoStatic for NameTable<'_, V, B> {
    type Static = NameTable<'static, V, B>;

    fn into_static(self) -> NameTable<'static, V, B> {
        NameTable {
            scopes: self
                .scopes
                .into_iter()
                .map(|s| Scope { values: s.values.into_iter().map(|(n, at, len)| (n.into_static(), at, len)).collect(), ids: s.ids, labels: s.labels.into_iter().map(|(n, b)| (n.into_static(), b)).collect(), cut: s.cut })
                .collect(),
            names: self.names,
            labels: self.labels,
            packs: self.packs,
            strs: self.strs.map(crate::IntoStatic::into_static),
            nums: self.nums,
            bbs: self.bbs,
        }
    }
}

// ---- ir.rs ----

/// The index bit of an id that stands for a name not yet looked up (a use read before the names
/// of its scopes are all known)
const REF: u32 = 1 << 31;

/// Where a name read but not yet looked up is kept: its segment, its place there
#[derive(Debug, Clone, Copy)]
pub(crate) struct RefAt(u32, u32);

impl Id for RefAt {
    fn seg(self) -> u32 {
        self.0
    }

    fn index(self) -> u32 {
        self.1
    }
}

/// A block: its arguments and its ops
#[derive(Debug, Clone, Default)]
pub struct BlockNode<'a> {
    pub args: Vec<BlockArg<'a>>,
    pub ops: Vec<Operation<'a>>,
}

/// The blocks and regions ops point at by id, and the names of their values and blocks
#[derive(Debug, Clone)]
pub struct Ir<'a> {
    regions: IdVec<RegionId, Vec<BlockId>>,
    blocks: IdVec<BlockId, BlockNode<'a>>,
    /// How many values each segment has made
    values: Vec<u32>,
    pub names: NameTable<'a, ValueId, BlockId>,
    /// What the names in it got wrong, in the order MLIR finds it: a value or block used but not
    /// defined, a name defined twice, result names that do not match the result types
    pub problems: Vec<Error>,
    value_refs: IdVec<RefAt, (Str<'a>, Option<u32>)>,
    block_refs: IdVec<RefAt, Str<'a>>,
    /// The regions whose entry arguments may shadow outer names
    shadowing: Vec<RegionId>,
}

impl Default for Ir<'_> {
    fn default() -> Self {
        Self {
            regions: IdVec::new(Vec::new()),
            blocks: IdVec::new(BlockNode { args: Vec::new(), ops: Vec::new() }),
            values: Vec::new(),
            names: NameTable::default(),
            problems: Vec::new(),
            value_refs: IdVec::new((Str::Borrowed(""), None)),
            block_refs: IdVec::new(Str::Borrowed("")),
            shadowing: Vec::new(),
        }
    }
}

impl<'a> Ir<'a> {
    /// A new value of segment `seg`
    pub fn value(&mut self, seg: u32) -> ValueId {
        let s = seg as usize;
        if self.values.len() <= s {
            self.values.resize(s + 1, 0);
        }
        self.values[s] += 1;
        ValueId::at(seg, self.values[s] - 1)
    }

    /// A new region of segment `seg`, without blocks
    pub fn region(&mut self, seg: u32) -> RegionId {
        RegionId::at(seg, self.regions.push(seg, Vec::new()))
    }

    /// Adds block `b` at the end of region `r` (a block of `r`'s segment)
    pub fn block(&mut self, r: RegionId, b: BlockNode<'a>) -> BlockId {
        let id = BlockId::at(r.seg(), self.blocks.push(r.seg(), b));
        self.regions.get_mut(r).push(id);
        id
    }

    /// Puts region `r` with `blocks` at the id it already has (an IR built elsewhere, its ids kept)
    pub fn put_region(&mut self, r: RegionId, blocks: Vec<BlockId>) {
        self.regions.set(r, blocks);
    }

    /// Puts block `b` at the id it already has (an IR built elsewhere, its ids kept)
    pub fn put_block(&mut self, b: BlockId, node: BlockNode<'a>) {
        self.blocks.set(b, node);
    }

    /// Makes segment `seg` count at least `n` values, so that [`value`](Self::value) gives none of
    /// the ids below `n` again
    pub fn reserve_values(&mut self, seg: u32, n: u32) {
        let s = seg as usize;
        if self.values.len() <= s {
            self.values.resize(s + 1, 0);
        }
        self.values[s] = self.values[s].max(n);
    }

    /// The blocks of `r`, in order
    #[inline]
    pub fn blocks(&self, r: RegionId) -> &[BlockId] {
        self.regions.get(r)
    }

    #[inline]
    pub fn node(&self, b: BlockId) -> &BlockNode<'a> {
        self.blocks.get(b)
    }

    #[inline]
    pub fn node_mut(&mut self, b: BlockId) -> &mut BlockNode<'a> {
        self.blocks.get_mut(b)
    }

    /// Takes over what `apart` made in segment `seg`: its regions, blocks, values and names
    pub fn take_seg(&mut self, seg: u32, apart: &mut Self) {
        self.regions.put_row(seg, apart.regions.take_row(seg));
        self.blocks.put_row(seg, apart.blocks.take_row(seg));
        let s = seg as usize;
        if self.values.len() <= s {
            self.values.resize(s + 1, 0);
        }
        self.values[s] = apart.values.get(s).copied().unwrap_or(0);
        self.names.take_seg(seg, &mut apart.names);
        self.shadowing.extend(apart.shadowing.iter().filter(|r| r.seg() == seg));
        apart.shadowing.retain(|r| r.seg() != seg);
    }

    /// Takes over every segment `apart` made
    pub fn absorb(&mut self, apart: &mut Self) {
        self.regions.absorb(&mut apart.regions);
        self.blocks.absorb(&mut apart.blocks);
        if self.values.len() < apart.values.len() {
            self.values.resize(apart.values.len(), 0);
        }
        for (mine, theirs) in self.values.iter_mut().zip(&apart.values) {
            *mine = (*mine).max(*theirs);
        }
        self.names.absorb(&mut apart.names);
        self.problems.append(&mut apart.problems);
        self.value_refs.absorb(&mut apart.value_refs);
        self.block_refs.absorb(&mut apart.block_refs);
        self.shadowing.append(&mut apart.shadowing);
    }

    /// Lets the entry arguments of `r` shadow the names around it
    pub(crate) fn shadow(&mut self, r: RegionId) {
        self.shadowing.push(r);
    }

    /// Whether the entry arguments of `r` may shadow the names around it
    pub(crate) fn shadows(&self, r: RegionId) -> bool {
        self.shadowing.contains(&r)
    }

    /// A use of the value `%name#index`, read in segment `seg`, to look up once the names are known
    pub(crate) fn value_ref(&mut self, seg: u32, name: Str<'a>, index: Option<u32>) -> ValueId {
        ValueId::at(seg, REF | self.value_refs.push(seg, (name, index)))
    }

    /// A use of the block `^name`, read in segment `seg`, to look up once the labels are known
    pub(crate) fn block_ref(&mut self, seg: u32, name: Str<'a>) -> BlockId {
        BlockId::at(seg, REF | self.block_refs.push(seg, name))
    }

    /// A block in no region: one a successor names that no region has
    pub fn lost_block(&mut self, seg: u32) -> BlockId {
        BlockId::at(seg, self.blocks.push(seg, BlockNode::default()))
    }

    /// Looks up the names `ops` and the regions in them use (the ops at the top of a module, read
    /// in segment `seg`), as MLIR scopes them: a region's names are all defined before a use in
    /// it is looked up, from the region out. A name no scope has is a problem and a value (or
    /// block) of its own, written as it was read.
    pub(crate) fn resolve(&mut self, ops: &mut [Operation<'a>]) {
        let mut free = BTreeMap::new();
        let cuts = self.define(ops);
        if let Err(e) = self.names.seal() {
            self.problems.push(e);
        }
        for (op, cut) in ops.iter_mut().zip(cuts) {
            self.resolve_op(op, cut, &mut free);
        }
    }

    /// Defines the names of `ops`' results; for each op, how many values its scope had before
    fn define(&mut self, ops: &[Operation<'a>]) -> Vec<u32> {
        let mut cuts = Vec::with_capacity(ops.len());
        for op in ops {
            cuts.push(self.names.mark());
            let Some(&first) = op.results.first() else { continue };
            let starts = self.names.packs_of(first).to_vec();
            for (k, s) in starts.iter().enumerate() {
                let end = starts.get(k + 1).map_or(op.results.len(), |e| *e as usize);
                if let Some((name, _)) = self.names.read_name(op.results[*s as usize]) {
                    self.names.define(name, &op.results[*s as usize..end]);
                }
            }
        }
        cuts
    }

    fn resolve_op(&mut self, op: &mut Operation<'a>, cut: u32, free: &mut BTreeMap<(Str<'a>, Option<u32>), ValueId>) {
        for v in &mut op.operands {
            *v = self.resolved(*v, free);
        }
        for b in &mut op.successors {
            *b = self.resolved_block(*b);
        }
        for r in op.regions.clone() {
            self.resolve_region(r, cut, free);
        }
    }

    fn resolve_region(&mut self, r: RegionId, cut: u32, free: &mut BTreeMap<(Str<'a>, Option<u32>), ValueId>) {
        self.names.push(cut);
        let blocks = self.blocks(r).to_vec();
        let shadows = match blocks.first() {
            Some(b) if self.shadowing.contains(&r) => self.node(*b).args.len() as u32,
            _ => 0,
        };
        let mut cuts = Vec::with_capacity(blocks.len());
        for b in &blocks {
            if let Some(label) = self.names.read_label(*b) {
                self.names.label(label, *b);
            }
            for k in 0..self.node(*b).args.len() {
                let v = self.node(*b).args[k].value;
                if let Some((name, _)) = self.names.read_name(v) {
                    self.names.define(name, &[v]);
                }
            }
            let ops = core::mem::take(&mut self.node_mut(*b).ops);
            cuts.push(self.define(&ops));
            self.node_mut(*b).ops = ops;
        }
        if let Err(e) = self.names.seal_shadowing(shadows) {
            self.problems.push(e);
        }
        for (b, cs) in blocks.into_iter().zip(cuts) {
            let mut ops = core::mem::take(&mut self.node_mut(b).ops);
            for (op, c) in ops.iter_mut().zip(cs) {
                self.resolve_op(op, c, free);
            }
            self.node_mut(b).ops = ops;
        }
        self.names.pop();
    }

    fn resolved(&mut self, v: ValueId, free: &mut BTreeMap<(Str<'a>, Option<u32>), ValueId>) -> ValueId {
        if v.index() & REF == 0 {
            return v;
        }
        let (name, index) = self.value_refs.get(RefAt(v.seg(), v.index() & !REF)).clone();
        match self.names.value(&name, index) {
            Ok(found) => found,
            Err(e) => {
                self.problems.push(e);
                if let Some(v) = free.get(&(name.clone(), index)) {
                    return *v;
                }
                let new = self.value(v.seg());
                let head = self.names.head(v.seg(), name.clone());
                self.names.name(new, Some(Name { head, index }));
                free.insert((name, index), new);
                new
            }
        }
    }

    fn resolved_block(&mut self, b: BlockId) -> BlockId {
        if b.index() & REF == 0 {
            return b;
        }
        let name = self.block_refs.get(RefAt(b.seg(), b.index() & !REF)).clone();
        match self.names.block(&name) {
            Ok(found) => found,
            Err(e) => {
                self.problems.push(e);
                let lost = self.lost_block(b.seg());
                let head: Head = self.names.head(b.seg(), name);
                self.names.label_as(lost, head);
                lost
            }
        }
    }

    /// The ops of `r` and of the regions in them, outermost first, each with its block
    pub fn walk(&self, r: RegionId, f: &mut dyn FnMut(BlockId, &Operation<'a>)) {
        for b in self.blocks(r) {
            for op in &self.node(*b).ops {
                f(*b, op);
                for inner in &op.regions {
                    self.walk(*inner, f);
                }
            }
        }
    }
}

/// An IR the printer reads: the blocks of a region, the arguments and ops of a block, the names
pub trait Source {
    fn names(&self) -> &NameTable<'_, ValueId, BlockId>;

    fn blocks(&self, r: RegionId) -> Cow<'_, [BlockId]>;

    fn args(&self, b: BlockId) -> Cow<'_, [BlockArg<'_>]>;

    /// How many ops `b` has
    fn len(&self, b: BlockId) -> usize;

    /// The ops of `b` at `range`
    fn ops<'s>(&'s self, b: BlockId, range: Range<usize>) -> Box<dyn Iterator<Item = Cow<'s, Operation<'s>>> + 's>;
}

impl Source for Ir<'_> {
    #[inline]
    fn names(&self) -> &NameTable<'_, ValueId, BlockId> {
        &self.names
    }

    #[inline]
    fn blocks(&self, r: RegionId) -> Cow<'_, [BlockId]> {
        Cow::Borrowed(Ir::blocks(self, r))
    }

    #[inline]
    fn args(&self, b: BlockId) -> Cow<'_, [BlockArg<'_>]> {
        Cow::Borrowed(&self.node(b).args)
    }

    #[inline]
    fn len(&self, b: BlockId) -> usize {
        self.node(b).ops.len()
    }

    fn ops<'s>(&'s self, b: BlockId, range: Range<usize>) -> Box<dyn Iterator<Item = Cow<'s, Operation<'s>>> + 's> {
        Box::new(self.node(b).ops[range].iter().map(Cow::Borrowed))
    }
}

impl crate::IntoStatic for BlockNode<'_> {
    type Static = BlockNode<'static>;

    fn into_static(self) -> BlockNode<'static> {
        BlockNode { args: self.args.into_iter().map(|a| a.into_static()).collect(), ops: self.ops.into_iter().map(|o| o.into_static()).collect() }
    }
}

impl crate::IntoStatic for Ir<'_> {
    type Static = Ir<'static>;

    fn into_static(self) -> Ir<'static> {
        Ir {
            regions: self.regions,
            blocks: self.blocks.map(BlockNode::into_static),
            values: self.values,
            names: self.names.into_static(),
            problems: self.problems,
            value_refs: self.value_refs.map(|(n, k)| (n.into_static(), k)),
            block_refs: self.block_refs.map(crate::IntoStatic::into_static),
            shadowing: self.shadowing,
        }
    }
}

// ---- numbering.rs ----

/// An op of an `Index`, by its place in the walk
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DenseOpId(pub u32);

/// An SSA value of an `Index`: an op's result or a block's argument
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DenseValueId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DenseBlockId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DenseRegionId(pub u32);

pub struct DenseOp<'o, 'a> {
    pub op: &'o Operation<'a>,
    pub name: &'o str,
    pub operands: Vec<DenseValueId>,
    pub results: Vec<DenseValueId>,
    pub successors: Vec<DenseBlockId>,
    pub regions: Vec<DenseRegionId>,
    pub parent: Option<DenseBlockId>,
    attrs: Vec<NamedAttr<'a>>,
}

impl<'a> DenseOp<'_, 'a> {
    /// A property or attribute
    pub fn get(&self, name: &str) -> Option<&Attribute<'a>> {
        self.attrs.iter().find(|a| a.name == name).map(|a| a.value.as_ref().unwrap_or(&Attribute::Unit))
    }

    /// Properties and attributes together, by name
    pub fn all_attrs(&self) -> Vec<NamedAttr<'a>> {
        self.attrs.clone()
    }
}

pub struct DenseValue<'a> {
    pub ty: Type<'a>,
    /// A block argument's location
    pub loc: Option<Str<'a>>,
}

pub struct DenseBlock {
    pub args: Vec<DenseValueId>,
    pub ops: Vec<DenseOpId>,
    pub parent: Option<DenseRegionId>,
}

pub struct DenseRegion {
    pub blocks: Vec<DenseBlockId>,
    pub parent: DenseOpId,
}

/// A read-only index over an op and the [`Ir`] it points into: every op, value, block and region
/// numbered densely, in walk order.
pub struct Index<'o, 'a> {
    ops: Vec<DenseOp<'o, 'a>>,
    values: Vec<DenseValue<'a>>,
    blocks: Vec<DenseBlock>,
    regions: Vec<DenseRegion>,
    pub root: DenseOpId,
}

/// The dense ids given to the [`Ir`]'s values and blocks
#[derive(Default)]
struct Dense {
    values: BTreeMap<crate::ValueId, DenseValueId>,
    blocks: BTreeMap<crate::BlockId, DenseBlockId>,
}

impl<'o, 'a> Index<'o, 'a> {
    const SEGMENTS: &'static str = "operandSegmentSizes";
    /// A switch's case operands, case by case, after its default's (`spirv.Switch`, `cf.switch`)
    const CASE_SEGMENTS: &'static str = "case_operand_segments";

    /// The index of `root`, an op whose regions are `ir`'s
    pub fn new(ir: &'o Ir<'a>, root: &'o Operation<'a>) -> Result<Self, Error> {
        if let Some(e) = ir.problems.first() {
            return Err(e.clone());
        }
        let mut index = Index { ops: Vec::new(), values: Vec::new(), blocks: Vec::new(), regions: Vec::new(), root: DenseOpId(0) };
        let mut dense = Dense::default();
        index.root = index.declare(ir, root, None, &mut dense)?;
        for k in 0..index.ops.len() {
            let o = index.ops[k].op;
            let value = |v: &crate::ValueId| dense.values.get(v).copied().ok_or_else(|| Error(format!("{}: use of undefined value {}", o.name, ir.names.print(*v))));
            let block = |b: &crate::BlockId| dense.blocks.get(b).copied().ok_or_else(|| Error(format!("{}: reference to a block of no region", o.name)));
            index.ops[k].operands = o.operands.iter().map(value).collect::<Result<_, _>>()?;
            index.ops[k].successors = o.successors.iter().map(block).collect::<Result<_, _>>()?;
        }
        Ok(index)
    }

    fn value(&mut self, ty: Type<'a>, loc: Option<Str<'a>>) -> DenseValueId {
        self.values.push(DenseValue { ty, loc });
        DenseValueId(self.values.len() as u32 - 1)
    }

    /// Numbers `op`, its results and (depth first) its regions' blocks and ops
    fn declare(&mut self, ir: &'o Ir<'a>, op: &'o Operation<'a>, parent: Option<DenseBlockId>, dense: &mut Dense) -> Result<DenseOpId, Error> {
        if op.results.len() != op.ty.results.len() {
            return Err(Error(format!("{}: {} results, {} result types", op.name, op.results.len(), op.ty.results.len())));
        }
        let mut results = Vec::with_capacity(op.results.len());
        for (r, t) in op.results.iter().zip(&op.ty.results) {
            let v = self.value(t.clone(), None);
            dense.values.insert(*r, v);
            results.push(v);
        }
        let mut attrs: Vec<NamedAttr<'a>> = match &op.properties {
            Some(Attribute::Dict(p)) => p.clone(),
            _ => Vec::new(),
        };
        attrs.extend(op.attributes.iter().cloned());
        attrs.sort_by(|a, b| a.name.cmp(&b.name));
        self.ops.push(DenseOp { op, name: &op.name, operands: Vec::new(), results, successors: Vec::new(), regions: Vec::new(), parent, attrs });
        let id = DenseOpId(self.ops.len() as u32 - 1);
        for r in &op.regions {
            self.regions.push(DenseRegion { blocks: Vec::new(), parent: id });
            let region = DenseRegionId(self.regions.len() as u32 - 1);
            self.ops[id.0 as usize].regions.push(region);
            for b in ir.blocks(*r) {
                let node = ir.node(*b);
                let args = node.args.iter().map(|a| {
                    let v = self.value(a.ty.clone(), a.loc.clone());
                    dense.values.insert(a.value, v);
                    v
                }).collect();
                self.blocks.push(DenseBlock { args, ops: Vec::new(), parent: Some(region) });
                let block = DenseBlockId(self.blocks.len() as u32 - 1);
                dense.blocks.insert(*b, block);
                self.regions[region.0 as usize].blocks.push(block);
                for o in &node.ops {
                    let at = self.declare(ir, o, Some(block), dense)?;
                    self.blocks[block.0 as usize].ops.push(at);
                }
            }
        }
        Ok(id)
    }

    /// How many ops, values, blocks and regions there are; each id is below its count
    pub fn counts(&self) -> (usize, usize, usize, usize) {
        (self.ops.len(), self.values.len(), self.blocks.len(), self.regions.len())
    }

    pub fn block_ops(&self, b: DenseBlockId) -> Vec<DenseOpId> {
        self[b].ops.clone()
    }

    pub fn first_op(&self, b: DenseBlockId) -> Option<DenseOpId> {
        self[b].ops.first().copied()
    }

    pub fn last_op(&self, b: DenseBlockId) -> Option<DenseOpId> {
        self[b].ops.last().copied()
    }

    /// The first block of `op`'s first region
    pub fn top_block(&self, op: DenseOpId) -> DenseBlockId {
        self[self[op].regions[0]].blocks[0]
    }

    pub fn segments(&self, op: DenseOpId, name: &str) -> Option<Vec<usize>> {
        match self[op].get(name)? {
            Attribute::DenseArray { values, .. } => Some(values.iter().map(|v| v.parse().unwrap_or(0)).collect()),
            _ => None,
        }
    }

    /// The operands `op` forwards to its `i`th successor: all of them; with operand segments, the
    /// `i`th group after the groups that go to no successor; for a switch, the default's group
    /// first and then the cases' group cut by `case_operand_segments`
    pub fn successor_operands(&self, op: DenseOpId, i: usize) -> Option<Range<usize>> {
        let n = self[op].successors.len();
        if let (Some(sizes), Some(cases)) = (self.segments(op, Self::SEGMENTS), self.segments(op, Self::CASE_SEGMENTS)) {
            let [lead @ .., default, all] = &sizes[..] else { return None };
            let (default, all) = (*default, *all);
            let start: usize = lead.iter().sum();
            if i == 0 {
                return Some(start..start + default);
            }
            let first = start + default + cases[..i - 1].iter().sum::<usize>();
            let len = *cases.get(i - 1)?;
            return (cases.iter().sum::<usize>() == all).then_some(first..first + len);
        }
        match self.segments(op, Self::SEGMENTS) {
            None => (n == 1 && i == 0).then(|| 0..self[op].operands.len()),
            Some(sizes) => {
                let g = sizes.len().checked_sub(n)? + i;
                let start: usize = sizes[..g].iter().sum();
                Some(start..start + *sizes.get(g)?)
            }
        }
    }
}

impl<'o, 'a> core::ops::Index<DenseOpId> for Index<'o, 'a> {
    type Output = DenseOp<'o, 'a>;

    fn index(&self, i: DenseOpId) -> &DenseOp<'o, 'a> {
        &self.ops[i.0 as usize]
    }
}

impl<'a> core::ops::Index<DenseValueId> for Index<'_, 'a> {
    type Output = DenseValue<'a>;

    fn index(&self, i: DenseValueId) -> &DenseValue<'a> {
        &self.values[i.0 as usize]
    }
}

impl core::ops::Index<DenseBlockId> for Index<'_, '_> {
    type Output = DenseBlock;

    fn index(&self, i: DenseBlockId) -> &DenseBlock {
        &self.blocks[i.0 as usize]
    }
}

impl core::ops::Index<DenseRegionId> for Index<'_, '_> {
    type Output = DenseRegion;

    fn index(&self, i: DenseRegionId) -> &DenseRegion {
        &self.regions[i.0 as usize]
    }
}

// ---- verifier.rs ----


#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Invalid {
    #[error("invalid affine map `{0}`")]
    AffineMap(String),
    #[error("invalid integer set `{0}`")]
    AffineSet(String),
    #[error("redefinition of attribute alias id `{0}`")]
    AttrAliasRedefined(String),
    #[error("redefinition of type alias id `{0}`")]
    TypeAliasRedefined(String),
    #[error("`{0}`: custom form does not match the op's syntax")]
    CustomForm(String),
    #[error("invalid hex elements `{0}`")]
    DenseHex(String),
    #[error("invalid dense literal `{0}`")]
    DenseLiteral(String),
    #[error("unexpected decimal integer literal for a floating point value `{0}`")]
    FloatLiteral(String),
    #[error("floating point value not valid for specified type `{0}`")]
    FloatType(String),
    #[error("integer constant out of range for attribute `{0}`")]
    IntRange(String),
    #[error("element type bitwidth must be a multiple of 8: `{0}`")]
    DenseArrayWidth(String),
    #[error("expected integer or float type, got: `{0}`")]
    DenseArrayType(String),
    #[error("invalid vector element type `{0}`")]
    VectorElement(String),
    #[error("expected location instance")]
    EmptyLocation,
    #[error("location alias `#{0}` was never defined")]
    LocationAlias(String),
    #[error("`#{0}` is not a location")]
    NotLocation(String),
    #[error("invalid type `{ty}`: {why}")]
    DialectType { ty: String, why: String },
    #[error("`{op}`: {why}")]
    DialectOp { op: String, why: String },
    #[error("invalid attribute `{attr}`: {why}")]
    DialectAttr { attr: String, why: String },
    #[error("`{op}`: attribute `{attr}` fails its ODS constraint")]
    AttrConstraint { op: String, attr: String },
    #[error("`{op}`: {what} #{index} has type `{ty}`, not one its ODS constraint admits")]
    TypeKind { op: String, what: &'static str, index: usize, ty: String },
    #[error("use of undeclared SSA value name `%{0}`")]
    UndeclaredValue(String),
    #[error("use of value `%{0}` expects different type than prior uses: `{1}`")]
    ValueType(String, String),
    #[error("region entry argument `%{0}` is already in use")]
    RegionArgInUse(String),
    #[error("redefinition of SSA value `%{0}`")]
    RedefinedValue(String),
}

impl From<Invalid> for crate::Error {
    #[inline]
    fn from(e: Invalid) -> Self {
        Self(e.to_string())
    }
}

pub(crate) struct Verifier<'x> {
    pub opt: &'x MlirOpt,
    /// The IR the ops verified point at: their regions, the names of their values
    ir: Option<&'x Ir<'x>>,
    attr_aliases: Vec<(&'x str, &'x Attribute<'x>)>,
    type_aliases: Vec<&'x str>,
    loc_aliases: Vec<&'x str>,
    scopes: Vec<Vec<(&'x str, Vec<Option<Cow<'x, Type<'x>>>>)>>,
    floor: usize,
    forward: Vec<Vec<(&'x str, Vec<(u32, &'x Type<'x>)>)>>,
    opaque: usize,
    /// The op of each value verified so far (`None`: a block's argument)
    producers: BTreeMap<ValueId, Option<&'x Operation<'x>>>,
    /// The ops whose regions hold the op verified, the innermost last
    parents: Vec<&'x Operation<'x>>,
    /// The items of the module verified (its implicit `builtin.module`'s ops)
    top: &'x [Item<'x>],
}

impl<'x> Verifier<'x> {
    /// The IR the ops verified point at, where it is known
    #[inline]
    pub(crate) fn ir(&self) -> Option<&'x Ir<'x>> {
        self.ir
    }

    /// The ops whose regions hold the op verified, the innermost last
    /// An attribute with its alias (`#map`) written out
    pub(crate) fn unalias<'a>(&'a self, a: &'a Attribute<'a>) -> &'a Attribute<'a> {
        match a {
            Attribute::Extended { ext, .. } if ext.body.is_none() && ext.params.is_empty() => self.attr_aliases.iter().find(|(n, _)| *n == &*ext.name).map_or(a, |(_, v)| *v),
            a => a,
        }
    }

    /// The ops of the module verified, outside any op (those of its implicit `builtin.module`)
    pub(crate) fn top_ops(&self) -> impl Iterator<Item = &'x Operation<'x>> {
        self.top.iter().filter_map(|i| match i {
            Item::Op(op) => Some(op),
            _ => None,
        })
    }

    #[inline]
    pub(crate) fn parents(&self) -> &[&'x Operation<'x>] {
        &self.parents
    }

    /// MLIR's `lookupNearestSymbolFrom` of the op verified: the op named `name` (its `sym_name`)
    /// in the nearest symbol table around it, or the implicit module's (`None`: none there, or the
    /// IR not known)
    pub(crate) fn nearest_symbol(&self, name: &str) -> Option<&'x Operation<'x>> {
        let named = |o: &&'x Operation<'x>| matches!(crate::op::prop(o, "sym_name"), Some(Attribute::Str { lit, .. }) if lit.trim_matches('"') == name);
        match self.parents.iter().rev().find(|p| self.opt.traits(&p.name).is_some_and(|t| t.set.symbol_table)) {
            Some(table) => {
                let ir = self.ir?;
                table.regions.iter().flat_map(|r| ir.blocks(*r)).flat_map(|b| &ir.node(*b).ops).find(named)
            }
            None => self.top_ops().find(named),
        }
    }

    /// MLIR's `getDefiningOp` of a value verified before: `Some(None)` of a block's argument,
    /// `None` where not known (a value used before the op of it is verified)
    #[inline]
    pub(crate) fn producer(&self, v: ValueId) -> Option<Option<&'x Operation<'x>>> {
        self.producers.get(&v).copied()
    }

    #[inline]
    pub fn new(opt: &'x MlirOpt) -> Self {
        Self { opt, ir: None, attr_aliases: Vec::new(), type_aliases: Vec::new(), loc_aliases: Vec::new(), scopes: alloc::vec![Vec::new()], floor: 0, forward: alloc::vec![Vec::new()], opaque: 0, producers: BTreeMap::new(), parents: Vec::new(), top: &[] }
    }

    #[inline]
    fn visible(&self, name: &str) -> Option<&[Option<Cow<'x, Type<'x>>>]> {
        self.scopes[self.floor..].iter().rev().find_map(|s| s.iter().find(|(n, _)| *n == name)).map(|(_, t)| t.as_slice())
    }

    #[inline]
    fn same(a: &Type<'_>, b: &Type<'_>) -> bool {
        Builtin::same(a, b)
    }

    fn define(&mut self, name: &'x str, tys: Vec<Option<Cow<'x, Type<'x>>>>) -> Result<(), Invalid> {
        if self.visible(name).is_some() {
            return Err(Invalid::RedefinedValue(name.into()));
        }
        if let Some(f) = self.forward.last_mut()
            && let Some(i) = f.iter().position(|(n, _)| *n == name)
        {
            let (_, used) = f.remove(i);
            if let Some((_, t)) = used.iter().find(|(k, t)| tys.get(*k as usize).and_then(Option::as_deref).is_some_and(|d| !Self::same(d, t))) {
                return Err(Invalid::ValueType(name.into(), t.to_string()));
            }
        }
        if let Some(s) = self.scopes.last_mut() {
            s.push((name, tys));
        }
        Ok(())
    }

    /// The name `v` is written with and its index in its pack
    fn spelled(&self, v: ValueId) -> Option<(&'x str, Option<u32>)> {
        self.ir?.names.spelling(v)
    }

    /// The blocks of `r`
    fn blocks(&self, r: RegionId) -> &'x [BlockId] {
        self.ir.map_or(&[], |ir| ir.blocks(r))
    }

    fn use_value(&mut self, value: ValueId, ty: Option<&'x Type<'x>>) -> Result<(), Invalid> {
        if self.opaque > 0 {
            return Ok(());
        }
        let Some((name, index)) = self.spelled(value) else { return Ok(()) };
        let k = index.unwrap_or(0);
        if let Some(tys) = self.visible(name) {
            return match (tys.get(k as usize).and_then(Option::as_deref), ty) {
                (Some(d), Some(t)) if !Self::same(d, t) => Err(Invalid::ValueType(name.into(), t.to_string())),
                _ => Ok(()),
            };
        }
        let Some(f) = self.forward.last_mut() else { return Ok(()) };
        let used = match f.iter_mut().find(|(n, _)| *n == name) {
            Some((_, used)) => used,
            None => {
                f.push((name, Vec::new()));
                &mut f.last_mut().expect("just pushed").1
            }
        };
        if let Some(t) = ty {
            match used.iter().find(|(i, _)| *i == k) {
                Some((_, u)) if !Self::same(u, t) => return Err(Invalid::ValueType(name.into(), t.to_string())),
                Some(_) => {}
                None => used.push((k, t)),
            }
        }
        Ok(())
    }

    fn close(&mut self) -> Result<(), Invalid> {
        match self.forward.last_mut().and_then(|f| f.first()) {
            Some((name, _)) => Err(Invalid::UndeclaredValue((*name).into())),
            None => Ok(()),
        }
    }

    fn regions(&mut self, regions: impl Iterator<Item = RegionId>, isolated: bool, opaque: bool) -> Result<(), Invalid> {
        let floor = self.floor;
        if isolated {
            self.floor = self.scopes.len();
            self.forward.push(Vec::new());
        }
        self.opaque += usize::from(opaque);
        let mut r = regions.into_iter().try_for_each(|region| {
            self.scopes.push(Vec::new());
            let r = self.blocks(region).iter().try_for_each(|b| self.block(*b));
            self.scopes.pop();
            r
        });
        if isolated {
            r = r.and_then(|()| self.close());
            self.forward.pop();
        }
        self.opaque -= usize::from(opaque);
        self.floor = floor;
        r
    }

    fn raw_text(&mut self, text: &str) -> Result<(), Invalid> {
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let sigil = bytes[i];
            let name = text[i + 1..].bytes().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.')).count();
            let word_start = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || matches!(bytes[i - 1], b'_' | b'.' | b'$' | b'%' | b'#' | b'!' | b'@'));
            if word_start && ["dense<", "affine_map<", "affine_set<", "array<"].iter().any(|k| text[i..].starts_with(k)) {
                if let Some((len, r)) = Self::check_raw(crate::Parser::new(&text[i..], self.opt), false, self.opt) {
                    r?;
                    i += len.max(1);
                    continue;
                }
            }
            let word = &text[i + 1..i + 1 + name];
            if matches!(sigil, b'!' | b'#') && (word.contains('.') || (sigil == b'#' && text[i + 1 + name..].starts_with('<') && of_dialect(self.opt, word).is_some())) {
                let rest = &text[i..];
                let opt = self.opt;
                let read = crate::Parser::new(rest, opt);
                let r = Self::check_raw(read, sigil == b'!', opt);
                if let Some((len, r)) = r {
                    r?;
                    i += len.max(1);
                    continue;
                }
            }
            i += 1;
        }
        Ok(())
    }

    fn check_raw(mut p: crate::Parser<'_, '_>, ty: bool, opt: &MlirOpt) -> Option<(usize, Result<(), Invalid>)> {
        let v = Verifier::new(opt);
        let r = if ty {
            let t = p.ty().ok()?;
            match &t {
                Type::Extended(e) => rules(opt, &e.name).map_or(Ok(()), |d| d.verify_type(&VerifyCx::new(&v, None), &t)),
                _ => Ok(()),
            }
        } else {
            let a = p.attr().ok()?;
            match &a {
                Attribute::Extended { ext, .. } => owner(opt, ext).map_or(Ok(()), |d| d.verify_attr(&VerifyCx::new(&v, None), &a)).and_then(|()| match &ext.body {
                    Some(b) => Verifier::new(opt).raw_text(b.get(1..).unwrap_or("")),
                    None => Ok(()),
                }),
                a => Builtin.verify_attr(&VerifyCx::new(&v, None), a),
            }
        };
        Some((p.pos(), r))
    }

    fn loc(&mut self, loc: &'x Option<crate::Str<'x>>) -> Result<(), Invalid> {
        match loc.as_deref().map(str::trim) {
            Some("") => Err(Invalid::EmptyLocation),
            Some(l) if let Some(name) = l.strip_prefix('#').filter(|n| n.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'.' | b'-'))) => {
                self.loc_aliases.push(name);
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

/// A node of the IR the verifier walks
trait Walk<'x> {
    fn walk(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid>;
}

macro_rules! verify_each {
    ($($(#[$m:meta])* $ty:ty => |$x:ident| $iter:expr;)*) => {$(
        $(#[$m])*
        impl<'x, T: Walk<'x>> Walk<'x> for $ty {
            #[inline]
            fn walk(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
                let $x = self;
                $iter.try_for_each(|t| t.walk(v))
            }
        }
    )*};
}

verify_each! {
    [T] => |xs| xs.iter();
    Vec<T> => |xs| xs.iter();
    Option<T> => |x| x.iter();
    alloc::boxed::Box<T> => |x| core::iter::once(&**x);
}

/// A type's shape as MLIR's shape checks see it: `None` of a scalar
#[derive(PartialEq)]
enum Shape {
    Scalar,
    Unranked,
    /// Each dim, `None` dynamic; whether a dim is scalable
    Ranked(Vec<Option<i64>>, bool),
}

impl Shape {
    /// `None`: a dialect's type, which may be shaped
    fn of(t: &Type<'_>) -> Option<Self> {
        match t {
            Type::Extended(_) => None,
            Type::Shaped(s) => Some(match &s.shape {
                None => Shape::Unranked,
                Some(ds) => Shape::Ranked(
                    ds.iter().map(|d| match d {
                        Dim::Static(k) | Dim::Scalable(k) => Some(*k),
                        Dim::Dynamic => None,
                    }).collect(),
                    ds.iter().any(|d| matches!(d, Dim::Scalable(_))),
                ),
            }),
            _ => Some(Shape::Scalar),
        }
    }

    /// MLIR's `verifyCompatibleShapes` of a list (`None`: not known)
    fn compatible(tys: &[&Type<'_>]) -> Option<bool> {
        let shapes: Vec<Shape> = tys.iter().map(|t| Shape::of(t)).collect::<Option<_>>()?;
        let scalars = shapes.iter().filter(|s| **s == Shape::Scalar).count();
        if scalars == shapes.len() {
            return Some(true);
        }
        if scalars > 0 {
            return Some(false);
        }
        // scalable vectors with others
        let scalable = tys.iter().filter(|t| matches!(Shape::of(t), Some(Shape::Ranked(_, true)))).count();
        if scalable > 0 && scalable < tys.len() {
            return Some(false);
        }
        let ranked: Vec<&Vec<Option<i64>>> = shapes.iter().filter_map(|s| if let Shape::Ranked(d, _) = s { Some(d) } else { None }).collect();
        let Some(first) = ranked.first() else { return Some(true) };
        if ranked.iter().any(|d| d.len() != first.len()) {
            return Some(false);
        }
        Some((0..first.len()).all(|i| {
            let mut fixed = ranked.iter().filter_map(|d| d[i]);
            let one = fixed.next();
            fixed.all(|k| Some(k) == one)
        }))
    }

    /// MLIR's `verifyCompatibleShape` of two
    fn compatible_pair(a: &Type<'_>, b: &Type<'_>) -> Option<bool> {
        Some(match (Shape::of(a)?, Shape::of(b)?) {
            (Shape::Scalar, Shape::Scalar) => true,
            (Shape::Scalar, _) | (_, Shape::Scalar) => false,
            (Shape::Unranked, _) | (_, Shape::Unranked) => true,
            (Shape::Ranked(x, _), Shape::Ranked(y, _)) => x.len() == y.len() && x.iter().zip(&y).all(|(p, q)| p.is_none() || q.is_none() || p == q),
        })
    }
}

/// MLIR's `verifyCompatibleShape` of two types (`None`: not known, as of a dialect's type)
#[inline]
pub(crate) fn compatible_shape(a: &Type<'_>, b: &Type<'_>) -> Option<bool> {
    Shape::compatible_pair(a, b)
}

/// `getElementTypeOrSelf`, as text (`None`: a dialect's type, which may be shaped)
fn element_of(t: &Type<'_>) -> Option<String> {
    match t {
        Type::Extended(_) => None,
        t => Some(t.element_type().to_string()),
    }
}

/// The checks of MLIR's structural op traits (`OpTrait::impl::verifySame..`) on an op's operand
/// and result types
fn trait_rules(t: &crate::TraitSet, ins: &[Type<'_>], outs: &[Type<'_>]) -> Result<(), &'static str> {
    // (`verifyAtLeastNOperands(op, 1)` / `verifyAtLeastNResults(op, 1)` first)
    let one_in = t.same_operands_shape || t.same_operands_and_result_shape || t.same_operands_element_type || t.same_operands_and_result_element_type || t.same_operands_and_result_type || t.same_operands_and_result_rank;
    let one_out = t.same_operands_and_result_shape || t.same_operands_and_result_element_type || t.same_operands_and_result_type;
    if one_in && ins.is_empty() {
        return Err("expected 1 or more operands, but found 0");
    }
    if one_out && outs.is_empty() {
        return Err("expected 1 or more results, but found 0");
    }
    let all: Vec<&Type<'_>> = ins.iter().chain(outs).collect();
    let fail = |c: Option<bool>| c == Some(false);
    if t.same_type_operands && ins.windows(2).any(|w| w[0] != w[1]) {
        return Err("requires all operands to have the same type");
    }
    if t.same_operands_shape && !ins.is_empty() && fail(Shape::compatible(&ins.iter().collect::<Vec<_>>())) {
        return Err("requires the same shape for all operands");
    }
    if t.same_operands_and_result_shape && !ins.is_empty() && !outs.is_empty() && fail(Shape::compatible(&all)) {
        return Err("requires the same shape for all operands and results");
    }
    // the element types, where each is known
    let elems = |tys: &[&Type<'_>]| -> Option<Vec<String>> { tys.iter().map(|t| element_of(t)).collect() };
    if t.same_operands_element_type && !ins.is_empty()
        && let Some(es) = elems(&ins.iter().collect::<Vec<_>>())
        && es.windows(2).any(|w| w[0] != w[1])
    {
        return Err("requires the same element type for all operands");
    }
    if t.same_operands_and_result_element_type && !ins.is_empty() && !outs.is_empty()
        && let Some(es) = elems(&all)
        && es.windows(2).any(|w| w[0] != w[1])
    {
        return Err("requires the same element type for all operands and results");
    }
    if t.same_operands_and_result_type && !ins.is_empty() && !outs.is_empty() {
        let first = &outs[0];
        for other in outs[1..].iter().chain(ins) {
            let same_elem = match (element_of(first), element_of(other)) {
                (Some(a), Some(b)) => a == b,
                _ => true,
            };
            if !same_elem || fail(Shape::compatible_pair(other, first)) {
                return Err("requires the same type for all operands and results");
            }
        }
    }
    if t.same_operands_and_result_rank {
        let rank = |ty: &Type<'_>| match Shape::of(ty) {
            Some(Shape::Ranked(d, _)) => Some(d.len()),
            _ => None,
        };
        let (ri, ro): (Vec<usize>, Vec<usize>) = (ins.iter().filter_map(rank).collect(), outs.iter().filter_map(rank).collect());
        if let Some(r) = ri.first().or(ro.first()) {
            if ri.iter().any(|x| x != r) {
                return Err("operands don't have matching ranks");
            }
            if ro.iter().any(|x| x != r) {
                return Err("result type has different rank than operands");
            }
        }
    }
    if t.results_are_float_like && outs.iter().any(|o| {
        let e = match o {
            Type::Shaped(s) if s.kind != ShapedKind::MemRef => &*s.elem,
            o => o,
        };
        !matches!(e, Type::Float(_) | Type::Extended(_))
    }) {
        return Err("requires a floating point type");
    }
    Ok(())
}

/// `HasParent`: `child` in an op named `parent` where its traits ask for one of some ops
fn check_parent(opt: &MlirOpt, child: &Operation<'_>, parent: &str) -> Result<(), Invalid> {
    let Some(t) = opt.traits(&child.name) else { return Ok(()) };
    if t.parents.is_empty() || t.parents.iter().any(|p| p().name == parent) {
        return Ok(());
    }
    let names: Vec<String> = t.parents.iter().map(|p| format!("'{}'", p().name)).collect();
    let why = match names.as_slice() {
        [one] => format!("expects parent op {one}"),
        many => format!("expects parent op to be one of {}", many.join(", ")),
    };
    Err(Invalid::DialectOp { op: child.name.to_string(), why })
}

impl<'x> Walk<'x> for Module<'x> {
    fn walk(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        v.ir = Some(&self.ir);
        v.top = &self.items;
        // the ops of the implicit module are in a `builtin.module`
        for item in &self.items {
            if let Item::Op(op) = item {
                check_parent(v.opt, op, "builtin.module")?;
            }
        }
        self.items.walk(v)?;
        v.close()?;
        for name in core::mem::take(&mut v.loc_aliases) {
            match v.attr_aliases.iter().find(|(n, _)| *n == name) {
                None => return Err(Invalid::LocationAlias(name.into())),
                Some((_, Attribute::Builtin { name: kind, .. })) if kind == "loc" => {}
                Some(_) => return Err(Invalid::NotLocation(name.into())),
            }
        }
        Ok(())
    }
}

impl<'x> Walk<'x> for Item<'x> {
    fn walk(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        match self {
            Item::AttrAlias { name, value } => {
                if v.attr_aliases.iter().any(|(n, _)| n == name) {
                    return Err(Invalid::AttrAliasRedefined(name.to_string()));
                }
                v.attr_aliases.push((name, value));
                value.walk(v)
            }
            Item::TypeAlias { name, ty } => {
                if v.type_aliases.contains(&&**name) {
                    return Err(Invalid::TypeAliasRedefined(name.to_string()));
                }
                v.type_aliases.push(name);
                ty.walk(v)
            }
            Item::Metadata { .. } => Ok(()),
            Item::Op(op) => op.walk(v),
        }
    }
}

impl<'x> Walk<'x> for Operation<'x> {
    fn walk(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        v.loc(&self.loc)?;
        for r in &self.results {
            v.producers.insert(*r, Some(self));
        }
        if let Some(ir) = v.ir {
            let entry_names = || self.regions.iter().filter(|r| !ir.shadows(**r)).filter_map(|r| ir.blocks(*r).first()).flat_map(|b| &ir.node(*b).args).filter_map(|a| v.spelled(a.value)).map(|(n, _)| n);
            if let Some((name, _)) = self.operands.iter().filter_map(|u| v.spelled(*u)).find(|(n, _)| entry_names().any(|a| a == *n)) {
                return Err(Invalid::RegionArgInUse(name.into()));
            }
        }
        let typed = self.ty.inputs.len() == self.operands.len();
        for (i, u) in self.operands.iter().enumerate() {
            v.use_value(*u, typed.then(|| &self.ty.inputs[i]))?;
        }
        if let Some(d) = self.name.split_once('.').and_then(|(ns, _)| if ns == "builtin" { Some(&Builtin as &dyn DialectRules) } else { v.opt.dialect_rules(ns) }) {
            d.op(&VerifyCx::new(v, Some(self)), self)?;
        }
        // the op's own checks and the cross-dialect ones, on its struct
        let typed: Option<Box<dyn Op<'x> + 'x>> = v.opt.template(&self.name).and_then(|t| (t.build)(self.clone()).ok());
        if let Some(t) = &typed {
            let cx = VerifyCx::new(v, Some(self));
            t.verify_op(&cx)?;
            let key = self.name.split_once('.').and_then(|(ns, _)| v.opt.dialect_key(ns));
            for g in v.opt.live_groups().filter(|g| key.is_some_and(|k| g.dependencies().contains(&k))) {
                g.run_op(&cx, &**t)?;
            }
        }
        let props = match &self.properties {
            Some(Attribute::Dict(xs)) => xs.as_slice(),
            _ => &[],
        };
        let spec = v.opt.spec(&self.name);
        let constraints: &[(&str, crate::op::C<'_>)] = spec.map_or(&[], |s| s.ods);
        for (name, c) in constraints {
            // a unit property unset is `false` in the dictionary of properties
            let unset = |a: &NamedAttr<'_>| matches!((c, &a.value), (crate::op::C::Unit, Some(Attribute::Bool(false))));
            if let Some(a) = props.iter().find(|a| a.name == *name).filter(|a| !unset(a)).or_else(|| self.attributes.iter().find(|a| a.name == *name))
                && !c.admits(a.value.as_ref())
            {
                return Err(Invalid::AttrConstraint { op: self.name.to_string(), attr: (*name).into() });
            }
        }
        let (ins, outs) = spec.map_or((None, None), |s| (s.operand_kinds, s.result_kinds));
        for (what, ks, tys) in [("operand", ins, &self.ty.inputs), ("result", outs, &self.ty.results)] {
            if let Some(ks) = ks.filter(|ks| ks.len() == tys.len())
                && let Some((index, t)) = tys.iter().enumerate().find(|(i, t)| !ks[*i].admits(t))
            {
                return Err(Invalid::TypeKind { op: self.name.to_string(), what, index, ty: t.to_string() });
            }
        }
        // each operand and result group against its ODS type constraint, then the ODS traits
        // relating the types of its values
        if let Some(spec) = spec.filter(|s| !s.types.is_empty() || !s.matches.is_empty())
            && let Some(schema) = v.opt.template(&self.name).map(|t| (t.schema)())
        {
            let view = self.view(&schema).ok();
            // the operand groups as `operandSegmentSizes` cuts them (where the op's struct cannot
            // hold them, as groups of one type field)
            let cut: Option<Vec<(&str, &[Type<'_>])>> = crate::op::operand_segments(self).filter(|_| self.ty.inputs.len() == self.operands.len()).and_then(|sizes| {
                let names: Vec<&str> = schema.fields.iter().filter(|f| matches!(f.role, crate::op::Role::Operand { .. })).map(|f| f.name).collect();
                (names.len() == sizes.len() && sizes.iter().sum::<usize>() == self.ty.inputs.len()).then(|| {
                    let mut at = 0;
                    names.into_iter().zip(sizes).map(|(n, k)| {
                        at += k;
                        (n, &self.ty.inputs[at - k..at])
                    }).collect()
                })
            });
            // where the view cannot be made (its type variables bound to different types), the
            // types by position, of the operands where none is variadic and of the results where
            // none is
            let fixed: Option<Vec<(&str, &Type<'_>)>> = view.is_none().then(|| {
                let ops: Vec<&crate::op::Field> = schema.fields.iter().filter(|f| matches!(f.role, crate::op::Role::Operand { .. })).collect();
                let res: Vec<(usize, &crate::op::Field)> = schema.fields.iter().filter_map(|f| match f.role {
                    crate::op::Role::Type { result: Some(i), .. } => Some((i, f)),
                    _ => None,
                }).collect();
                let ops = (ops.iter().all(|f| !f.variadic) && ops.len() == self.ty.inputs.len()).then_some(ops).unwrap_or_default();
                let res = (res.iter().all(|(i, f)| !f.variadic && *i < res.len()) && res.len() == self.ty.results.len()).then_some(res).unwrap_or_default();
                Some(ops.iter().zip(&self.ty.inputs).map(|(f, t)| (f.name, t)).chain(res.iter().map(|(i, f)| (f.name, &self.ty.results[*i]))).collect())
            }).flatten();
            // a value's types (a group's all, as ODS compares a range's `getType()`), none where
            // not known; an operand group cut by its sizes may be empty
            let group = |name: &str| -> Option<Vec<Type<'_>>> {
                if let Some((_, tys)) = cut.as_ref().and_then(|c| c.iter().find(|(n, _)| *n == name)) {
                    return Some(tys.to_vec());
                }
                if let Some((_, t)) = fixed.as_ref().and_then(|c| c.iter().find(|(n, _)| *n == name)) {
                    return Some(alloc::vec![(*t).clone()]);
                }
                let (f, view) = (schema.field(name)?, view.as_ref()?);
                let tys = match f.role {
                    crate::op::Role::Operand { ty, .. } => view.types(schema.field(ty)?).ok()?,
                    crate::op::Role::Type { result: Some(_), .. } => view.types(f).ok()?,
                    _ => return None,
                };
                (!tys.is_empty()).then(|| tys.to_vec())
            };
            for (name, c) in spec.types {
                let Some(f) = schema.field(name) else { continue };
                let what = match f.role {
                    crate::op::Role::Operand { .. } => "operand",
                    crate::op::Role::Type { result: Some(_), .. } => "result",
                    // a `TypeAttrOf<..>`: its type
                    crate::op::Role::Prop { .. } => {
                        let a = props.iter().find(|a| a.name == *name).or_else(|| self.attributes.iter().find(|a| a.name == *name));
                        if let Some(NamedAttr { value: Some(Attribute::Type(t)), .. }) = a
                            && c.admits(t) == Some(false)
                        {
                            return Err(Invalid::AttrConstraint { op: self.name.to_string(), attr: (*name).into() });
                        }
                        continue;
                    }
                    _ => continue,
                };
                let index = schema.fields.iter().filter(|g| core::mem::discriminant(&g.role) == core::mem::discriminant(&f.role)).position(|g| g.name == f.name).unwrap_or(0);
                if let Some(t) = group(name).unwrap_or_default().iter().find(|t| c.admits(t) == Some(false)) {
                    return Err(Invalid::TypeKind { op: self.name.to_string(), what, index, ty: t.to_string() });
                }
            }
            let one = |name: &str| group(name).filter(|g| g.len() == 1).and_then(|g| g.into_iter().next());
            for (summary, m) in spec.matches {
                let holds = match m {
                    crate::op::Match::Same(what, names) => {
                        let parts: Vec<Vec<String>> = names.iter().filter_map(|n| group(n)).filter_map(|g| g.iter().map(|t| what.of(t)).collect()).collect();
                        parts.windows(2).all(|w| w[0] == w[1])
                    }
                    crate::op::Match::With(lhs, rhs, xf) => match (one(lhs), one(rhs)) {
                        (Some(l), Some(r)) => xf.of(&l).is_none_or(|want| want == r.to_string()),
                        _ => true,
                    },
                };
                if !holds {
                    return Err(Invalid::DialectOp { op: self.name.to_string(), why: format!("failed to verify that {summary}") });
                }
            }
        }
        // ODS's `NSuccessors` / `AtLeastNSuccessors`, of an op of successors
        if let Some(schema) = v.opt.template(&self.name).map(|t| (t.schema)()) {
            let succ: Vec<&crate::op::Field> = schema.fields.iter().filter(|f| matches!(f.role, crate::op::Role::Successor)).collect();
            let fixed = succ.iter().filter(|f| !f.variadic).count();
            let (n, at_least) = (self.successors.len(), succ.iter().any(|f| f.variadic));
            if !succ.is_empty() && (n < fixed || (!at_least && n != fixed)) {
                let why = match (at_least, fixed) {
                    (true, k) => format!("requires at least {k} successors but found {n}"),
                    (false, 1) => format!("requires 1 successor but found {n}"),
                    (false, k) => format!("requires {k} successors but found {n}"),
                };
                return Err(Invalid::DialectOp { op: self.name.to_string(), why });
            }
        }
        self.properties.walk(v)?;
        self.attributes.walk(v)?;
        self.ty.walk(v)?;
        let isolated = v.opt.traits(&self.name).is_some_and(|t| t.set.is_isolated_from_above);
        // MLIR's structural traits on its types
        if let Some(t) = v.opt.traits(&self.name)
            && self.ty.inputs.len() == self.operands.len()
            && self.ty.results.len() == self.results.len()
        {
            trait_rules(&t.set, &self.ty.inputs, &self.ty.results).map_err(|why| Invalid::DialectOp { op: self.name.to_string(), why: why.into() })?;
        }
        // the ops in its regions that ask for a parent of some ops
        if let Some(ir) = v.ir {
            for b in self.regions.iter().flat_map(|r| ir.blocks(*r)) {
                let ops = &ir.node(*b).ops;
                ops.iter().try_for_each(|child| check_parent(v.opt, child, &self.name))?;
                // a terminator ends its block
                if let Some(t) = ops.iter().rev().skip(1).find(|o| v.opt.traits(&o.name).is_some_and(|t| t.set.is_terminator)) {
                    return Err(Invalid::DialectOp { op: t.name.to_string(), why: "must be the last operation in the parent block".into() });
                }
            }
        }
        // MLIR's `verifyBlock`: unless the op is `NoTerminator`, each block of its regions ends
        // with an op that may be a terminator (one not known here may)
        if let (Some(ir), Some(t)) = (v.ir, v.opt.traits(&self.name))
            && !t.set.no_terminator
        {
            for b in self.regions.iter().flat_map(|r| ir.blocks(*r)) {
                let why = match ir.node(*b).ops.last() {
                    None => "empty block: expect at least a terminator".to_string(),
                    Some(last) if v.opt.traits(&last.name).is_some_and(|t| !t.set.is_terminator) => format!("block with no terminator, has `{}`", last.name),
                    Some(_) => continue,
                };
                return Err(Invalid::DialectOp { op: self.name.to_string(), why });
            }
        }
        v.parents.push(self);
        let walked = v.regions(self.regions.iter().copied(), isolated, false);
        v.parents.pop();
        walked?;
        if let Some(t) = &typed {
            let cx = VerifyCx::new(v, Some(self));
            t.verify_op_regions(&cx)?;
            let key = self.name.split_once('.').and_then(|(ns, _)| v.opt.dialect_key(ns));
            for g in v.opt.live_groups().filter(|g| key.is_some_and(|k| g.dependencies().contains(&k))) {
                g.run_regions(&cx, &**t)?;
            }
        }
        let counts = self.results.len();
        let given: Vec<Cow<'x, Type<'x>>> = self.ty.results.iter().map(Cow::Borrowed).collect();
        let typed = counts == given.len();
        let mut tys = given.into_iter().map(Some).chain(core::iter::repeat(None)).map(|t| t.filter(|_| typed));
        let Some(ir) = v.ir else { return Ok(()) };
        let Some(&first) = self.results.first() else { return Ok(()) };
        let starts = ir.names.packs_of(first);
        for (k, s) in starts.iter().enumerate() {
            let end = starts.get(k + 1).map_or(counts, |e| *e as usize);
            let pack: Vec<_> = tys.by_ref().take(end - *s as usize).collect();
            if let Some((name, _)) = v.spelled(self.results[*s as usize]) {
                v.define(name, pack)?;
            }
        }
        Ok(())
    }
}

impl<'x> Verifier<'x> {
    fn block(&mut self, b: BlockId) -> Result<(), Invalid> {
        let Some(ir) = self.ir else { return Ok(()) };
        let node = ir.node(b);
        node.args.walk(self)?;
        for a in &node.args {
            self.producers.insert(a.value, None);
            if let Some((name, _)) = self.spelled(a.value) {
                self.define(name, alloc::vec![Some(Cow::Borrowed(&a.ty))])?;
            }
        }
        node.ops.walk(self)
    }
}

impl<'x> Walk<'x> for BlockArg<'x> {
    #[inline]
    fn walk(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        v.loc(&self.loc)?;
        self.ty.walk(v)
    }
}

impl<'x> Walk<'x> for NamedAttr<'x> {
    #[inline]
    fn walk(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        self.value.walk(v)
    }
}

impl<'x> Walk<'x> for FunctionType<'x> {
    #[inline]
    fn walk(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        self.inputs.walk(v)?;
        self.results.walk(v)
    }
}

impl<'x> Walk<'x> for Type<'x> {
    fn walk(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        match self {
            Type::Extended(e) => rules(v.opt, &e.name).map_or(Ok(()), |d| d.verify_type(&VerifyCx::new(v, None), self))?,
            _ => Builtin.verify_type(&VerifyCx::new(v, None), self)?,
        }
        match self {
            Type::Complex(t) => t.walk(v),
            Type::Tuple(ts) => ts.walk(v),
            Type::Function(f) => f.walk(v),
            Type::Shaped(s) => s.walk(v),
            Type::Extended(e) => e.walk(v),
            Type::Integer { .. } | Type::Float(_) | Type::Index | Type::NoneType | Type::Token => Ok(()),
        }
    }
}

impl<'x> Walk<'x> for Shaped<'x> {
    fn walk(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        self.elem.walk(v)?;
        self.extras.walk(v)
    }
}

impl<'x> Walk<'x> for Extended<'x> {
    #[inline]
    fn walk(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        self.params.walk(v)
    }
}

impl<'x> Walk<'x> for Attribute<'x> {
    fn walk(&'x self, v: &mut Verifier<'x>) -> Result<(), Invalid> {
        match self {
            Attribute::Extended { ext, .. } => owner(v.opt, ext).map_or(Ok(()), |d| d.verify_attr(&VerifyCx::new(v, None), self))?,
            _ => Builtin.verify_attr(&VerifyCx::new(v, None), self)?,
        }
        match self {
            Attribute::Builtin { ty, .. } | Attribute::Int { ty, .. } | Attribute::Float { ty, .. } | Attribute::Str { ty, .. } => ty.walk(v),
            Attribute::Type(t) => t.walk(v),
            Attribute::Array(xs) => xs.walk(v),
            Attribute::Dict(xs) => xs.walk(v),
            Attribute::DenseArray { ty, .. } => ty.walk(v),
            Attribute::Extended { ext, ty } => {
                if let Some(b) = &ext.body {
                    v.raw_text(b.get(1..).unwrap_or(""))?;
                }
                ext.walk(v)?;
                ty.walk(v)
            }
            Attribute::Unit | Attribute::Bool(_) | Attribute::SymbolRef(_) => Ok(()),
        }
    }
}

/// What the checks of an op, a type or an attribute see of the IR around it: the ops holding it,
/// the ops of the values it uses, the symbols in scope, the regions and blocks
pub struct VerifyCx<'v, 'x> {
    v: &'v Verifier<'x>,
    op: Option<&'x Operation<'x>>,
}

impl<'v, 'x> VerifyCx<'v, 'x> {
    #[inline]
    fn new(v: &'v Verifier<'x>, op: Option<&'x Operation<'x>>) -> Self {
        Self { v, op }
    }

    #[inline]
    pub fn opt(&self) -> &'x MlirOpt {
        self.v.opt
    }

    /// The IR the ops verified point at, where it is known
    #[inline]
    pub fn ir(&self) -> Option<&'x Ir<'x>> {
        self.v.ir()
    }

    /// The ops whose regions hold the op verified, the innermost last
    #[inline]
    pub fn parents(&self) -> &[&'x Operation<'x>] {
        self.v.parents()
    }

    /// MLIR's `getDefiningOp` of a value verified before: `Some(None)` of a block's argument,
    /// `None` where not known
    #[inline]
    pub fn producer(&self, v: ValueId) -> Option<Option<&'x Operation<'x>>> {
        self.v.producer(v)
    }

    /// MLIR's `lookupNearestSymbolFrom`: the op named `name` in the nearest symbol table around
    /// the op verified
    #[inline]
    pub fn nearest_symbol(&self, name: &str) -> Option<&'x Operation<'x>> {
        self.v.nearest_symbol(name)
    }

    /// The ops of the module verified, outside any op
    #[inline]
    pub(crate) fn top_ops(&self) -> impl Iterator<Item = &'x Operation<'x>> {
        self.v.top_ops()
    }

    /// An attribute with its alias (`#map`) written out
    #[inline]
    pub(crate) fn unalias<'a>(&'a self, a: &'a Attribute<'a>) -> &'a Attribute<'a> {
        self.v.unalias(a)
    }

    /// The op verified, as read (`None`: a type or attribute checked outside an op's checks)
    #[inline]
    pub(crate) fn operation(&self) -> Option<&'x Operation<'x>> {
        self.op
    }

    /// The op checks `why` of the op verified, a failure an [`Invalid::DialectOp`]
    pub(crate) fn check(&self, why: impl FnOnce(&Self, &'x Operation<'x>) -> Result<(), String>) -> Result<(), Invalid> {
        let Some(op) = self.op else { return Ok(()) };
        why(self, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}

/// An op's own checks (MLIR's `hasVerifier` / `hasRegionVerifier`): those its struct, its traits
/// and its interfaces do not make. `#[mlir::op(.., verifier)]` calls them
pub trait VerifyOp {
    /// Before its regions are verified (MLIR's `verify()`)
    #[inline]
    fn verify(&self, cx: &VerifyCx<'_, '_>) -> Result<(), Invalid> {
        let _ = cx;
        Ok(())
    }

    /// After the ops of its regions are verified (MLIR's `verifyRegions()`)
    #[inline]
    fn verify_regions(&self, cx: &VerifyCx<'_, '_>) -> Result<(), Invalid> {
        let _ = cx;
        Ok(())
    }
}

/// A dialect's checks of its own types and attributes
pub trait VerifyDialect {
    #[inline]
    fn verify_type(&self, cx: &VerifyCx<'_, '_>, t: &Type<'_>) -> Result<(), Invalid> {
        let _ = (cx, t);
        Ok(())
    }

    #[inline]
    fn verify_attr(&self, cx: &VerifyCx<'_, '_>, a: &Attribute<'_>) -> Result<(), Invalid> {
        let _ = (cx, a);
        Ok(())
    }

    /// Whether `a` is an element of a `dense<..>` of element type `elem`, a type of this dialect
    /// (`None`: not told)
    #[inline]
    fn dense_element(&self, elem: &Type<'_>, a: &Attribute<'_>) -> Option<bool> {
        let _ = (elem, a);
        None
    }
}

/// The checks of an op, given the IR around it
pub type GroupCheck = for<'c, 'v, 'x, 'o> fn(&'c VerifyCx<'v, 'x>, &'o (dyn Op<'x> + 'x)) -> Result<(), Invalid>;

/// Checks that name more than one dialect (`#nvvm.target` on a `gpu.module` deciding which nvvm
/// ops may be used): run, on each op of the dialects it depends on, only where every one of them
/// is loaded. Registered with [`MlirOpt::verify_group`]
#[derive(Clone)]
pub struct VerifyGroup {
    name: String,
    dependencies: Vec<core::any::TypeId>,
    verify_op: GroupCheck,
    verify_regions: GroupCheck,
}

impl VerifyGroup {
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        fn none(_: &VerifyCx<'_, '_>, _: &dyn Op<'_>) -> Result<(), Invalid> {
            Ok(())
        }
        Self { name: name.into(), dependencies: Vec::new(), verify_op: none, verify_regions: none }
    }

    /// The group runs only where dialect `D` is loaded, on its ops among others
    #[inline]
    pub fn depends<D: crate::Dialect + 'static>(mut self) -> Self {
        self.dependencies.push(core::any::TypeId::of::<D>());
        self
    }

    /// `f` checks each op of the dialects depended on, after the op's own [`VerifyOp::verify`]
    #[inline]
    pub fn verify_op(mut self, f: GroupCheck) -> Self {
        self.verify_op = f;
        self
    }

    /// `f` checks each op of the dialects depended on, after its [`VerifyOp::verify_regions`]
    #[inline]
    pub fn verify_regions(mut self, f: GroupCheck) -> Self {
        self.verify_regions = f;
        self
    }

    /// The name diagnostics give it (`"nvvm-target"`)
    #[inline]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[inline]
    fn run_op<'x>(&self, cx: &VerifyCx<'_, 'x>, op: &(dyn Op<'x> + 'x)) -> Result<(), Invalid> {
        (self.verify_op)(cx, op)
    }

    #[inline]
    fn run_regions<'x>(&self, cx: &VerifyCx<'_, 'x>, op: &(dyn Op<'x> + 'x)) -> Result<(), Invalid> {
        (self.verify_regions)(cx, op)
    }

    #[inline]
    pub(crate) fn dependencies(&self) -> &[core::any::TypeId] {
        &self.dependencies
    }
}

/// The op checks of a dialect not yet moved to its ops' `impl VerifyOp`
pub(crate) trait DialectRules: Send + Sync {
    fn namespace(&self) -> &str;

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid>;
}

/// The checks of dialect `ns`'s types and attributes
fn of_dialect<'o>(opt: &'o MlirOpt, ns: &str) -> Option<&'o dyn VerifyDialect> {
    if ns == "builtin" { Some(&Builtin) } else { opt.dialect(ns).map(|d| d as &dyn VerifyDialect) }
}

#[inline]
fn rules<'o>(opt: &'o MlirOpt, name: &str) -> Option<&'o dyn VerifyDialect> {
    of_dialect(opt, name.split_once('.')?.0)
}

fn owner<'o>(opt: &'o MlirOpt, ext: &Extended<'_>) -> Option<&'o dyn VerifyDialect> {
    rules(opt, &ext.name).or_else(|| ext.body.as_ref().and_then(|_| of_dialect(opt, &ext.name)))
}

impl Extended<'_> {
    /// The name without the dialect's namespace (`complex` of `!test.complex`)
    #[inline]
    pub fn mnemonic(&self) -> &str {
        self.name.split_once('.').map_or(&*self.name, |(_, m)| m)
    }
}

impl MlirOpt {
    #[inline]
    pub fn verify<'x>(&'x self, m: &'x Module<'x>) -> Result<(), Invalid> {
        m.walk(&mut Verifier::new(self))
    }
}

/// Whether attribute `a` meets the ODS constraint of attribute `name` of op `op` (true where MLIR's
/// ODS has none), for a parser deciding whether an optional attribute is there
pub(crate) fn admits_attr(opt: &MlirOpt, op: &str, name: &str, a: &Attribute<'_>) -> bool {
    opt.spec(op).map_or(&[][..], |s| s.ods).iter().find(|(n, _)| *n == name).is_none_or(|(_, c)| c.admits(Some(a)))
}

// ---- verifier/builtin.rs ----

pub(super) struct Builtin;

#[derive(Clone, Copy, Default)]
struct Literals {
    float: bool,
    int: bool,
    bool: bool,
}

impl core::ops::BitOr for Literals {
    type Output = Self;
    #[inline]
    fn bitor(self, o: Self) -> Self {
        Self { float: self.float | o.float, int: self.int | o.int, bool: self.bool | o.bool }
    }
}

keywords! {
    enum Keyword {
        AffineMap = "affine_map",
        AffineSet = "affine_set",
        Dense = "dense",
    }
}

impl Keyword {
    fn dense_hex(hex: &str, ty: Option<&Type<'_>>) -> bool {
        let Some(digits) = hex.strip_prefix("0x").filter(|d| !d.is_empty() && d.len() % 2 == 0 && d.bytes().all(|c| c.is_ascii_hexdigit())) else { return false };
        let bytes = match ty.map(Type::element_type) {
            Some(Type::Complex(t)) => t.bit_width().map(|w| 2 * w.div_ceil(8)),
            Some(t) => t.bit_width().filter(|w| *w > 1).map(|w| w.div_ceil(8)),
            None => None,
        };
        match (bytes, ty.and_then(Type::element_count)) {
            (Some(b), Some(n)) => [b as usize, b as usize * n].contains(&(digits.len() / 2)),
            _ => true,
        }
    }

    fn literal(text: &str) -> Result<(Option<Vec<usize>>, Literals), ()> {
        let text = text.trim();
        let Some(inner) = text.strip_prefix('[').and_then(|t| t.strip_suffix(']')) else {
            if let Some(pair) = text.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
                return Ok((None, pair.split(',').try_fold(Literals::default(), |acc, x| Self::literal(x).map(|(_, l)| acc | l))?));
            }
            let digits = text.strip_prefix('-').unwrap_or(text);
            let number = digits.starts_with(|c: char| c.is_ascii_digit()) && !digits.starts_with("0x");
            let float = number && digits.contains(['.', 'e', 'E']);
            return Ok((None, Literals { float, int: number && !float, bool: matches!(text, "true" | "false") }));
        };
        let mut items = Vec::new();
        let (mut depth, mut start, mut quoted) = (0i32, 0, false);
        for (i, c) in inner.char_indices() {
            match c {
                '"' => quoted = !quoted,
                _ if quoted => {}
                '[' | '(' => depth += 1,
                ']' | ')' => depth -= 1,
                ',' if depth == 0 => {
                    items.push(&inner[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        if !inner.trim().is_empty() {
            items.push(&inner[start..]);
        }
        let mut shape: Option<Option<Vec<usize>>> = None;
        let mut kinds = Literals::default();
        for item in &items {
            let (s, l) = Self::literal(item)?;
            kinds = kinds | l;
            match &shape {
                Some(prev) if *prev != s => return Err(()),
                Some(_) => {}
                None => shape = Some(s),
            }
        }
        let mut out = alloc::vec![items.len()];
        out.extend(shape.flatten().unwrap_or_default());
        Ok((Some(out), kinds))
    }

    fn dense_literal(body: &str, ty: Option<&Type<'_>>) -> bool {
        let body: String = body.lines().map(|l| l.split_once("//").map_or(l, |(code, _)| code)).collect::<Vec<_>>().join("\n");
        let Ok((shape, kinds)) = Self::literal(&body) else { return false };
        let elem = match ty {
            Some(Type::Extended(e)) => e.shaped_elem(),
            Some(t) => Some(t.element_type().owned()),
            None => None,
        };
        let float_elem = match &elem {
            Some(Type::Complex(t)) => matches!(**t, Type::Float(_)),
            Some(t) => matches!(t, Type::Float(_)),
            None => false,
        };
        if float_elem && (kinds.int || kinds.bool) || kinds.float && matches!(elem, Some(Type::Integer { .. } | Type::Index)) {
            return false;
        }
        let Some(Type::Shaped(s)) = ty else { return true };
        let Some(dims) = s.shape.as_ref().and_then(|d| d.iter().map(|d| if let crate::Dim::Static(n) = d { usize::try_from(*n).ok() } else { None }).collect::<Option<Vec<usize>>>()) else { return true };
        shape.is_none_or(|sh| sh == dims || (dims.is_empty() && sh.is_empty()))
    }

    fn numeric(ty: Option<&Type<'_>>) -> bool {
        let elem = match ty {
            Some(Type::Extended(e)) if e.name.contains('.') => e.shaped_elem(),
            Some(t) => Some(t.element_type().owned()),
            None => None,
        };
        matches!(elem, Some(Type::Integer { .. } | Type::Float(_) | Type::Index | Type::Complex(_)))
    }

    fn dense_typed(inner: &str, rules: &MlirOpt) -> Option<bool> {
        let opt = crate::MlirOpt::new();
        let mut p = Parser::new(inner, &opt);
        p.ws();
        if p.rest().starts_with('(') {
            return None;
        }
        let save = p.pos();
        let Ok(ty) = p.ty() else {
            p.seek(save);
            return None;
        };
        let Type::Shaped(s) = &ty else { return Some(false) };
        let Some(dims) = s.shape.as_ref().and_then(|d| d.iter().map(|d| if let crate::Dim::Static(n) = d { Some(*n) } else { None }).collect::<Option<Vec<i64>>>()) else {
            return Some(false);
        };
        let ok = (|| {
            p.expect(":")?;
            let mut elems = Vec::new();
            p.ws();
            if p.rest().starts_with('[') && !dims.is_empty() {
                Self::dense_elements(&mut p, &dims, &mut elems)?;
            } else {
                elems.push(p.attr()?);
            }
            p.ws();
            if p.rest().is_empty() { Ok(elems) } else { p.err("expected '>' to close dense attribute") }
        })();
        let Ok(elems) = ok else { return Some(false) };
        elems.iter().map(|a| Self::converts(&s.elem, a, rules)).collect::<Option<Vec<bool>>>().map(|ok| ok.into_iter().all(|x| x))
    }

    fn dense_elements<'a>(p: &mut Parser<'a, '_>, dims: &[i64], out: &mut Vec<Attribute<'a>>) -> crate::R<()> {
        let Some((&n, inner)) = dims.split_first() else {
            out.push(p.attr()?);
            return Ok(());
        };
        p.expect("[")?;
        let mut count = 0;
        if !p.eat("]") {
            loop {
                Self::dense_elements(p, inner, out)?;
                count += 1;
                if !p.eat(",") {
                    break;
                }
            }
            p.expect("]")?;
        }
        if count != n {
            return p.err(alloc::format!("expected {n} elements in dimension, got {count}"));
        }
        Ok(())
    }

    fn converts(elem: &Type<'_>, a: &Attribute<'_>, rules: &MlirOpt) -> Option<bool> {
        Some(match elem {
            Type::Integer { .. } | Type::Index => matches!(a, Attribute::Int { ty: Some(t), .. } if t == elem),
            Type::Float(_) => matches!(a, Attribute::Float { ty: Some(t), .. } if t == elem),
            Type::Complex(e) => match a {
                Attribute::Array(xs) if xs.len() == 2 => xs.iter().all(|x| Self::converts(e, x, rules) == Some(true)),
                _ => false,
            },
            // a dialect's own element type: its rules tell
            t @ Type::Extended(e) => return crate::ir::rules(rules, &e.name).and_then(|d| d.dense_element(t, a)),
            _ => return None,
        })
    }

    fn verify(self, body: &str, ty: Option<&Type<'_>>, rules: &MlirOpt) -> Result<(), Invalid> {
        let inner = body.trim().strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body);
        match self {
            Keyword::AffineMap => AffineMap::parse(inner).map(drop).ok_or_else(|| Invalid::AffineMap(body.into())),
            Keyword::AffineSet => IntegerSet::parse(inner).map(drop).ok_or_else(|| Invalid::AffineSet(body.into())),
            Keyword::Dense => match inner.trim().strip_prefix('"').and_then(|h| h.strip_suffix('"')) {
                Some(hex) if ty.map(Type::element_type).is_some_and(|t| matches!(t, Type::Integer { .. } | Type::Float(_) | Type::Index | Type::Complex(_))) && !Self::dense_hex(hex, ty) => Err(Invalid::DenseHex(body.into())),
                Some(_) => Ok(()),
                None if Self::dense_typed(inner, rules) == Some(false) => Err(Invalid::DenseLiteral(body.into())),
                None if !inner.trim().is_empty() && Self::numeric(ty) && !Self::dense_literal(inner, ty) => Err(Invalid::DenseLiteral(body.into())),
                None => Ok(()),
            },
        }
    }
}

impl Builtin {
    fn fits(lit: &str, s: crate::Signedness, width: u32) -> bool {
        let (neg, digits) = lit.strip_prefix('-').map_or((false, lit), |d| (true, d));
        let Some(v) = (match digits.strip_prefix("0x") {
            Some(h) => u128::from_str_radix(h, 16).ok(),
            None => digits.parse::<u128>().ok(),
        }) else {
            return width >= 128;
        };
        if width >= 127 {
            return true;
        }
        let (umax, smax) = ((1u128 << width) - 1, if width == 0 { 0 } else { (1u128 << (width - 1)) - 1 });
        let smin = if width == 0 { 0 } else { 1u128 << (width - 1) };
        match (s, neg) {
            (crate::Signedness::Unsigned, true) => v == 0,
            (crate::Signedness::Unsigned, false) => v <= umax,
            (crate::Signedness::Signed, true) => v <= smin,
            (crate::Signedness::Signed, false) => v <= smax,
            (crate::Signedness::Signless, true) => v <= smin,
            (crate::Signedness::Signless, false) => v <= umax,
        }
    }

    fn float_bits(lit: &str, width: u32) -> bool {
        let Some(hex) = lit.strip_prefix("0x") else { return false };
        let digits = hex.trim_start_matches('0');
        let top = digits.chars().next().and_then(|c| c.to_digit(16)).map_or(0, |d| 32 - d.leading_zeros());
        (digits.len() as u32).saturating_sub(1) * 4 + top <= width
    }

    pub(super) fn same(a: &Type<'_>, b: &Type<'_>) -> bool {
        a == b || Self::canonical(a) == Self::canonical(b)
    }

    fn canonical(t: &Type<'_>) -> String {
        let text = match t {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => {
                let identity = |a: &Attribute<'_>| AffineMap::try_from(a).is_ok_and(|m| m.syms == 0 && m.is_identity());
                let mut extras: Vec<String> = s.extras.iter().filter(|a| !identity(a)).map(|a| match a {
                    Attribute::Int { lit, ty: None | Some(Type::Integer { width: 64, .. }) } => lit.to_string(),
                    a => a.to_string(),
                }).collect();
                if extras.last().is_some_and(|m| m == "0") {
                    extras.pop();
                }
                let shaped = Type::Shaped(alloc::boxed::Box::new(crate::Shaped { extras: Vec::new(), ..*s.clone() })).to_string();
                let head = shaped.strip_suffix('>').unwrap_or(&shaped);
                alloc::format!("{head}{}>", extras.iter().map(|e| alloc::format!(",{e}")).collect::<String>())
            }
            t => t.to_string(),
        };
        let text = text.chars().filter(|c| !c.is_whitespace()).collect::<String>().replace(",offset:0>", ">");
        #[cfg(feature = "dialect.quant")]
        return crate::dialects::quant::Quant::canonical(&text);
        #[cfg(not(feature = "dialect.quant"))]
        text
    }
}

impl Builtin {
    /// `builtin.module`'s verifier and its `NoRegionArguments` trait
    fn module(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        if op.name != "builtin.module" {
            return Ok(());
        }
        if let (Some(ir), Some(r)) = (v.ir(), op.regions.first())
            && ir.blocks(*r).first().is_some_and(|b| !ir.node(*b).args.is_empty())
        {
            return Err("region should have no arguments".into());
        }
        if let Some(a) = op.attributes.iter().find(|a| !a.name.contains('.') && !matches!(&*a.name, "sym_name" | "sym_visibility")) {
            return Err(alloc::format!("can only contain attributes with dialect-prefixed names, found: '{}'", a.name));
        }
        Ok(())
    }
}

impl DialectRules for Builtin {
    #[inline]
    fn namespace(&self) -> &str {
        "builtin"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::module(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}

impl VerifyDialect for Builtin {
    fn verify_type(&self, _: &VerifyCx<'_, '_>, t: &Type<'_>) -> Result<(), Invalid> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::Vector && matches!(*s.elem, Type::Shaped(_) | Type::Function(_) | Type::Tuple(_) | Type::NoneType | Type::Token | Type::Complex(_)) => Err(Invalid::VectorElement(s.elem.to_string())),
            _ => Ok(()),
        }
    }

    fn verify_attr(&self, v: &VerifyCx<'_, '_>, a: &Attribute<'_>) -> Result<(), Invalid> {
        match a {
            Attribute::Builtin { name, body, ty } => Keyword::try_from(&**name).map_or(Ok(()), |k| k.verify(body, ty.as_ref(), v.opt())),
            Attribute::Int { lit, ty: Some(t @ Type::Float(_)) } if !Self::float_bits(lit, t.bit_width().unwrap_or(128)) => Err(Invalid::FloatLiteral(a.to_string())),
            Attribute::Float { ty: Some(t), .. } if !matches!(t, Type::Float(_)) && !matches!(t, Type::Extended(e) if !e.name.contains('.')) => Err(Invalid::FloatType(a.to_string())),
            Attribute::Int { lit, ty: Some(Type::Integer { signedness, width }) } if !Self::fits(lit, *signedness, *width) => Err(Invalid::IntRange(a.to_string())),
            Attribute::DenseArray { ty, .. } if !matches!(ty, Type::Integer { .. } | Type::Float(_)) => Err(Invalid::DenseArrayType(ty.to_string())),
            Attribute::DenseArray { ty, .. } if ty.bit_width().is_some_and(|w| w > 1 && w % 8 != 0) => Err(Invalid::DenseArrayWidth(ty.to_string())),
            _ => Ok(()),
        }
    }
}
