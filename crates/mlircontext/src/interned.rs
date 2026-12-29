//! 驻留后的句柄（SPEC 12.24 T45）：类型 [`Ty`]、属性 [`Attr`]、字符串 [`Sym`] 在 Context 的 [`Interner`] 里各存一份，
//! IR 里只存 4 字节的句柄，比较比句柄。句柄不实现 `Ord`：编号随并行调度而不确定，不许进产物次序。
//!
//! [`TypeData`] 是类型驻留的值：子类型、属性、名字都已是句柄，哈希与比较都是浅的。常用的标量类型预置在固定编号
//! （[`Ty::NONE`] 为 0，op 结构体的 `Default` 用它），不用查表。

use alloc::boxed::Box;
use core::hash::{Hash, Hasher};

use crate::{Attribute, Dim, Slot, FloatBits, FloatKind, IntBits, Interner, ShapedKind, Signedness, Type};

/// 驻留的类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ty(u32);

/// 驻留的属性。内部存编号 + 1（NonZero）：`Option<Attr>` 也只有 4 字节（缺席的 property 为 `None`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Attr(core::num::NonZeroU32);

/// 驻留的字符串（符号名、字符串属性、位置的文件名等）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sym(u32);

impl Ty {
    pub const NONE: Ty = Ty(0);
    pub const I1: Ty = Ty(1);
    pub const I8: Ty = Ty(2);
    pub const I16: Ty = Ty(3);
    pub const I32: Ty = Ty(4);
    pub const I64: Ty = Ty(5);
    pub const INDEX: Ty = Ty(6);
    pub const F16: Ty = Ty(7);
    pub const BF16: Ty = Ty(8);
    pub const F32: Ty = Ty(9);
    pub const F64: Ty = Ty(10);

    /// 驻留表给的编号
    #[inline]
    pub const fn index(self) -> u32 {
        self.0
    }
}

/// `none`：op 结构体以 `Default` 建出、类型还没填时的值
impl Default for Ty {
    #[inline]
    fn default() -> Self {
        Ty::NONE
    }
}

impl Attr {
    /// 单元属性（预置，`Default` 用它）
    pub const UNIT: Attr = Attr(core::num::NonZeroU32::MIN);

    /// 驻留表给出的编号转成句柄（只给本 crate 的驻留表用）
    #[inline]
    pub(crate) const fn at(id: u32) -> Self {
        match core::num::NonZeroU32::new(id.wrapping_add(1)) {
            Some(n) => Self(n),
            None => panic!("属性编号溢出"),
        }
    }

    /// 驻留表给的编号
    #[inline]
    pub const fn index(self) -> u32 {
        self.0.get() - 1
    }
}

/// 单元属性
impl Default for Attr {
    #[inline]
    fn default() -> Self {
        Attr::UNIT
    }
}

impl Sym {
    /// 驻留表给出的编号转成句柄（只给本 crate 的驻留表用）
    #[inline]
    pub(crate) const fn at(id: u32) -> Self {
        Self(id)
    }

    #[inline]
    pub const fn index(self) -> u32 {
        self.0
    }
}

/// 驻留的类型的值：子类型、属性、名字都存句柄
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TypeData {
    Integer { signedness: Signedness, width: u32 },
    Float(FloatKind),
    Index,
    NoneType,
    Token,
    Complex(Ty),
    Tuple(Box<[Ty]>),
    Function { inputs: Box<[Ty]>, results: Box<[Ty]> },
    Shaped { kind: ShapedKind, shape: Option<Box<[Dim]>>, elem: Ty, extras: Box<[Attr]> },
    Extended { name: Sym, body: Option<Sym>, params: Box<[Attr]> },
}

impl TypeData {
    /// 宽度为 `w` 的整数（不论符号；`index` 不算）
    #[inline]
    pub fn is_int(&self, w: u32) -> bool {
        matches!(self, TypeData::Integer { width, .. } if *width == w)
    }

    /// 浮点的种类
    #[inline]
    pub fn float(&self) -> Option<FloatKind> {
        match self {
            TypeData::Float(k) => Some(*k),
            _ => None,
        }
    }

    /// 有形状（tensor / memref / vector）
    #[inline]
    pub fn is_shaped(&self) -> bool {
        matches!(self, TypeData::Shaped { .. })
    }
}

impl Eq for Dim {}

impl Hash for Dim {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match *self {
            Dim::Static(n) => (0u8, n).hash(state),
            Dim::Dynamic => 1u8.hash(state),
            Dim::Scalable(n) => (2u8, n).hash(state),
        }
    }
}

/// S2 过渡（S4 删）：值的类型先以旧的结构化 [`Type`] 驻留（`Interners::legacy_types`），比较照旧按结构。
/// 属性只按个数入哈希（相等的一定同哈希；属性有别而其余相同的碰撞再按结构比），不随 T43 改属性的写法而变
impl Hash for Type<'_> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        core::mem::discriminant(self).hash(h);
        match self {
            Type::Integer { signedness, width } => (signedness, width).hash(h),
            Type::Float(k) => k.hash(h),
            Type::Index | Type::NoneType | Type::Token => {}
            Type::Complex(t) => t.hash(h),
            Type::Tuple(ts) => ts.hash(h),
            Type::Function(f) => (&f.inputs, &f.results).hash(h),
            Type::Shaped(s) => (s.kind, &s.shape, &s.elem, s.extras.len()).hash(h),
            Type::Extended(e) => (&e.name, &e.body, e.params.len()).hash(h),
        }
    }
}

impl Eq for Type<'_> {}

/// S5 过渡：属性先以结构化 [`Attribute`] 驻留（`Interners::legacy_attr`）。数值按位入哈希（浮点存的是位，NaN 按位
/// 相等，与 `PartialEq` 一致）；数组、字典、扩展的参数各项都入哈希。
///
/// 数组原来也只按个数：长度相同的数组全在同一条探测链上，每次驻留都要与链上每一个逐项比。内联给读写接别名域
/// （`alias_scopes` / `noalias_scopes`，同长度的列表成千上万）时这是平方级的：rustc 后端编 syn，`inline` 单线程
/// 5.1 s 里 4.1 s 在这里的 `legacy_attr_id`（采样）。编号按存入的先后给，与哈希无关，产物不变。
/// 字典同理：x86 地址属性 `{scale, disp}` 只有位移不同，长直线代码里上万个挤在一条链上
impl Hash for Attribute<'_> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        if let Attribute::Extended { ext, ty } = self {
            return ext_hash(h, &ext.name, ext.body.as_deref(), &ext.params, ty.as_ref());
        }
        core::mem::discriminant(self).hash(h);
        match self {
            Attribute::Unit => {}
            Attribute::Bool(b) => b.hash(h),
            Attribute::Int { value, ty } => {
                match value {
                    IntBits::Small(v) => v.hash(h),
                    IntBits::Big(v) => v.hash(h),
                }
                ty.hash(h)
            }
            Attribute::Float { value, ty } => {
                match value {
                    FloatBits::Narrow(f) => (f.kind, f.bits).hash(h),
                    FloatBits::Wide(w) => w.hash(h),
                }
                ty.hash(h)
            }
            Attribute::Str { lit, ty } => (lit, ty).hash(h),
            Attribute::Type(t) => t.hash(h),
            Attribute::Array(a) => {
                a.len().hash(h);
                for x in a {
                    x.hash(h);
                }
            }
            Attribute::Dict(d) => {
                d.len().hash(h);
                for n in d {
                    (&n.name, &n.value).hash(h);
                }
            }
            Attribute::SymbolRef(s) => s.hash(h),
            Attribute::DenseArray { ty, values } => (ty, values).hash(h),
            Attribute::Builtin { name, body, ty } => (name, body, ty).hash(h),
            Attribute::Extended { .. } => unreachable!(),
        }
    }
}

/// 扩展属性（`#ns.name<..>`）的哈希：[`Attribute`] 的 `Hash` 与按名字和体直接查表的 `Interners::ext_attr_id` 共用，
/// 两边因此一定同哈希
pub(crate) fn ext_hash<H: Hasher>(h: &mut H, name: &str, body: Option<&str>, params: &[Attribute<'_>], ty: Option<&Type<'_>>) {
    (0x45u8, name, body, params, ty).hash(h)
}

/// `Interners::ext_attr_id` 的键：没有参数、不带类型的扩展属性
pub(crate) struct ExtKey<'k> {
    pub name: &'k str,
    pub body: &'k str,
}

impl Hash for ExtKey<'_> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        ext_hash(h, self.name, Some(self.body), &[], None)
    }
}

impl Eq for Attribute<'_> {}

impl Interner<Attribute<'static>> {
    /// S5 过渡：属性的驻留表，单元属性预置在 [`Attr::UNIT`]（编号 0）
    pub fn legacy_attrs() -> Self {
        let t = Self::new();
        let id = t.intern(Attribute::Unit);
        debug_assert_eq!(id, Attr::UNIT.index());
        t
    }
}

/// 预置的类型，次序即 [`Ty`] 常量的编号
const PRESETS: [(Ty, TypeData); 11] = [
    (Ty::NONE, TypeData::NoneType),
    (Ty::I1, TypeData::Integer { signedness: Signedness::Signless, width: 1 }),
    (Ty::I8, TypeData::Integer { signedness: Signedness::Signless, width: 8 }),
    (Ty::I16, TypeData::Integer { signedness: Signedness::Signless, width: 16 }),
    (Ty::I32, TypeData::Integer { signedness: Signedness::Signless, width: 32 }),
    (Ty::I64, TypeData::Integer { signedness: Signedness::Signless, width: 64 }),
    (Ty::INDEX, TypeData::Index),
    (Ty::F16, TypeData::Float(FloatKind::F16)),
    (Ty::BF16, TypeData::Float(FloatKind::BF16)),
    (Ty::F32, TypeData::Float(FloatKind::F32)),
    (Ty::F64, TypeData::Float(FloatKind::F64)),
];

/// 类型驻留表的一项：正本是浅的 [`TypeData`]（哈希、比较只看它）；`legacy` 是同一类型的旧结构化 [`Type`]，
/// S4a 起只作同编号的只读缓存，给还没迁走的 `Interners::legacy_type` 读（S4b 迁完删）
#[derive(Debug)]
pub(crate) struct TyEntry {
    pub(crate) data: TypeData,
    pub(crate) legacy: Type<'static>,
}

impl Hash for TyEntry {
    #[inline]
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.data.hash(h)
    }
}

impl PartialEq for TyEntry {
    #[inline]
    fn eq(&self, o: &Self) -> bool {
        self.data == o.data
    }
}

impl Eq for TyEntry {}

impl Ty {
    /// 驻留表给出的编号转成句柄（只给本 crate 的驻留表用）
    #[inline]
    pub(crate) const fn at(id: u32) -> Self {
        Self(id)
    }

    /// 预置的标量类型直接给句柄，不查表
    #[inline]
    pub(crate) fn preset(data: &TypeData) -> Option<Ty> {
        Some(match *data {
            TypeData::NoneType => Ty::NONE,
            TypeData::Index => Ty::INDEX,
            TypeData::Integer { signedness: Signedness::Signless, width } => match width {
                1 => Ty::I1,
                8 => Ty::I8,
                16 => Ty::I16,
                32 => Ty::I32,
                64 => Ty::I64,
                _ => return None,
            },
            TypeData::Float(FloatKind::F16) => Ty::F16,
            TypeData::Float(FloatKind::BF16) => Ty::BF16,
            TypeData::Float(FloatKind::F32) => Ty::F32,
            TypeData::Float(FloatKind::F64) => Ty::F64,
            _ => return None,
        })
    }
}

impl Interner<TyEntry> {
    /// 类型的驻留表：预置类型已在各自的固定编号上
    pub(crate) fn types() -> Self {
        let t = Self::new();
        for (ty, data) in PRESETS {
            let legacy = match data {
                TypeData::NoneType => Type::NoneType,
                TypeData::Integer { signedness, width } => Type::Integer { signedness, width },
                TypeData::Index => Type::Index,
                TypeData::Float(k) => Type::Float(k),
                _ => unreachable!(),
            };
            let id = t.intern(TyEntry { data, legacy });
            debug_assert_eq!(id, ty.0);
        }
        t
    }
}

impl Interner<Box<str>> {
    /// 驻留字符串
    #[inline]
    pub fn sym(&self, s: &str) -> Sym {
        Sym(self.intern(Box::from(s)))
    }

    /// 字符串的值
    #[inline]
    pub fn sym_str(&self, sym: Sym) -> &str {
        self.get(sym.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 按名字和体查到的扩展属性，与先建属性再驻留的是同一个句柄（谁先来都一样）
    #[test]
    fn ext_attr_id_matches_structural() {
        let make = |name: &'static str, body: &'static str| Attribute::Extended {
            ext: Box::new(crate::Extended { name: crate::Str::from(name), body: Some(crate::Str::from(body)), params: alloc::vec::Vec::new() }),
            ty: None,
        };
        let itn = crate::Interners::default();
        let a = itn.ext_attr_id("llvm.overflow", "<nsw>");
        assert_eq!(itn.legacy_attr_id(&make("llvm.overflow", "<nsw>")), a);
        let b = itn.legacy_attr_id(&make("arith.overflow", "<nsw, nuw>"));
        assert_eq!(itn.ext_attr_id("arith.overflow", "<nsw, nuw>"), b);
        assert_ne!(a, b);
        assert_ne!(itn.ext_attr_id("arith.overflow", "<none>"), b);
        // 带类型的不是同一个属性
        let typed = Attribute::Extended { ext: Box::new(crate::Extended { name: crate::Str::from("llvm.overflow"), body: Some(crate::Str::from("<nsw>")), params: alloc::vec::Vec::new() }), ty: Some(Type::I1) };
        assert_ne!(itn.legacy_attr_id(&typed), a);
        assert_eq!(itn.ext_attr_id("llvm.overflow", "<nsw>"), a);
    }

    /// 内容进散列之后：相等的（含浮点按位相等的 NaN、嵌在字典与扩展参数里的）仍是同一个句柄，位型不同的（0 与 -0、
    /// 两种 NaN）各是各的
    #[test]
    fn nested_values_keep_identity() {
        let float = |bits: u128| Attribute::Float { value: FloatBits::of_bits(FloatKind::F64, bits).unwrap(), ty: Some(Type::Float(FloatKind::F64)) };
        let dict = |v: Attribute<'static>| Attribute::Dict(alloc::vec![crate::NamedAttr { name: crate::Str::from("k"), value: Some(v) }, crate::NamedAttr { name: crate::Str::from("unit"), value: None }]);
        let ext = |v: Attribute<'static>| Attribute::Extended { ext: Box::new(crate::Extended { name: crate::Str::from("t.p"), body: None, params: alloc::vec![v] }), ty: None };
        let bits = [0, 1 << 63, 0x7ff8_0000_0000_0000, 0x7ff8_0000_0000_0001];
        let itn = crate::Interners::default();
        let all = || bits.iter().flat_map(|&b| [float(b), dict(float(b)), dict(dict(float(b))), ext(float(b)), ext(dict(float(b)))]).map(|a| itn.legacy_attr_id(&a)).collect::<alloc::vec::Vec<_>>();
        let first = all();
        assert_eq!(all(), first);
        let mut distinct = first.iter().map(|a| a.index()).collect::<alloc::vec::Vec<_>>();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(distinct.len(), first.len());
    }

    /// 只有内容不同的字典，散列值也各不相同：驻留表按散列的高半认、低位找位置，两样都要散得开，否则都挤在一条探测链上，
    /// 每次驻留与链上每个比（平方级）
    #[test]
    fn many_dicts_do_not_share_a_chain() {
        use alloc::collections::BTreeSet;
        use core::hash::{BuildHasher, BuildHasherDefault};
        let hash = |i: i64| {
            let value = Some(Attribute::Int { value: IntBits::Small(i * 64), ty: Some(Type::int(64)) });
            BuildHasherDefault::<crate::IdHasher>::default().hash_one(Attribute::Dict(alloc::vec![crate::NamedAttr { name: crate::Str::from("disp"), value }]))
        };
        let tags: BTreeSet<u64> = (0..8000).map(|i| hash(i) >> 32).collect();
        let slots: BTreeSet<u64> = (0..8000).map(|i| hash(i) & 0x3fff).collect();
        assert!(tags.len() > 7900 && slots.len() > 4000, "高半 {} 种，位置 {} 个", tags.len(), slots.len());
    }

    #[test]
    fn presets_at_fixed_ids() {
        let t = crate::Interners::default();
        assert_eq!(t.ty(TypeData::Integer { signedness: Signedness::Signless, width: 32 }), Ty::I32);
        assert_eq!(t.ty(TypeData::Index), Ty::INDEX);
        assert_eq!(t.ty_data(Ty::F64), &TypeData::Float(FloatKind::F64));
        assert_eq!(t.legacy_ty(&Type::Float(FloatKind::F64)), Ty::F64);
        assert_eq!(Ty::default(), Ty::NONE);
        let v = t.ty(TypeData::Shaped { kind: ShapedKind::Vector, shape: Some(Box::from([Dim::Static(4)])), elem: Ty::F32, extras: Box::from([]) });
        assert_eq!(t.ty(TypeData::Shaped { kind: ShapedKind::Vector, shape: Some(Box::from([Dim::Static(4)])), elem: Ty::F32, extras: Box::from([]) }), v);
        assert_ne!(v, Ty::F32);
    }

    /// 由 TypeData 建与由旧结构化类型驻留，给同一个句柄；旧结构化的缓存与原样一致
    #[test]
    fn typedata_and_legacy_agree() {
        let t = crate::Interners::default();
        let vec4 = Type::Shaped(Box::new(crate::Shaped { kind: ShapedKind::Vector, shape: Some(alloc::vec![Dim::Static(4)]), elem: Box::new(Type::int(32)), extras: alloc::vec::Vec::new() }));
        let a = t.legacy_ty(&vec4);
        assert_eq!(t.ty(TypeData::Shaped { kind: ShapedKind::Vector, shape: Some(Box::from([Dim::Static(4)])), elem: Ty::I32, extras: Box::from([]) }), a);
        assert_eq!(t.legacy_type(a), &vec4);
        let ptr = Type::Extended(Box::new(crate::Extended { name: crate::Str::from("llvm.ptr"), body: None, params: alloc::vec::Vec::new() }));
        let p = t.legacy_ty(&ptr);
        let made = t.ty(TypeData::Extended { name: t.sym("llvm.ptr"), body: None, params: Box::from([]) });
        assert_eq!(made, p);
        assert_eq!(t.legacy_type(made), &ptr);
        // 新建的（先由 TypeData 来）也能读到旧结构化
        let f = t.ty(TypeData::Function { inputs: Box::from([Ty::I64, p]), results: Box::from([Ty::I1]) });
        let ft = Type::Function(Box::new(crate::FunctionType { inputs: alloc::vec![Type::int(64), ptr.clone()], results: alloc::vec![Type::I1] }));
        assert_eq!(t.legacy_type(f), &ft);
        assert_eq!(t.legacy_ty(&ft), f);
    }

    /// 元素、位宽、个数的查询与旧结构化类型的同名方法一致：标量、向量、可伸缩、动态、无秩、没有位宽的
    #[test]
    fn queries_agree_with_legacy() {
        let t = crate::Interners::default();
        let shaped = |kind, shape: Option<&[Dim]>, elem| t.ty(TypeData::Shaped { kind, shape: shape.map(Box::from), elem, extras: Box::from([]) });
        let all = [
            Ty::I32,
            t.int(7),
            Ty::INDEX,
            Ty::BF16,
            Ty::NONE,
            t.vector(&[2, 3], Ty::F64),
            shaped(ShapedKind::Vector, Some(&[Dim::Scalable(4)]), Ty::I8),
            shaped(ShapedKind::Tensor, Some(&[Dim::Static(2), Dim::Dynamic]), Ty::F32),
            shaped(ShapedKind::MemRef, None, Ty::INDEX),
            t.ty(TypeData::Complex(Ty::F32)),
        ];
        for ty in all {
            let old = t.legacy_type(ty);
            assert_eq!(t.legacy_type(t.elem(ty)), old.element_type(), "{old}");
            assert_eq!(t.bit_width(ty), old.bit_width(), "{old}");
            assert_eq!(t.element_count(ty), old.element_count(), "{old}");
            assert_eq!(t.ty_data(ty).is_shaped(), old.shaped().is_some(), "{old}");
            assert_eq!(t.ty_data(ty).is_int(32), old.is_int(32), "{old}");
        }
        assert_eq!(t.legacy_ty(&Type::vector(&[2, 3], &[], Type::Float(FloatKind::F64))), t.vector(&[2, 3], Ty::F64));
    }

    #[test]
    fn syms() {
        let s: Interner<Box<str>> = Interner::new();
        let a = s.sym("main");
        assert_eq!(s.sym("main"), a);
        assert_ne!(s.sym("foo"), a);
        assert_eq!(s.sym_str(a), "main");
    }
}

/// 一种 op 的槽位表，按注册编号登记（[`Interners::declare_slots`](crate::Interners::declare_slots)）：
/// properties 按槽位次序只存值，名字从这里取
#[derive(Debug)]
pub struct KindSlots {
    kind: u32,
    slots: &'static [Slot],
    segs: [bool; 2],
}

/// 只按编号比较、入哈希（与按编号查的键 `u32` 同哈希）
impl Hash for KindSlots {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.kind.hash(h);
    }
}

impl PartialEq for KindSlots {
    fn eq(&self, o: &Self) -> bool {
        self.kind == o.kind
    }
}

impl Eq for KindSlots {}

impl KindSlots {
    pub(crate) fn new(kind: u32, slots: &'static [Slot], segs: [bool; 2]) -> Self {
        Self { kind, slots, segs }
    }

    pub(crate) fn kind(&self) -> u32 {
        self.kind
    }

    /// 槽位表
    pub fn slots(&self) -> &'static [Slot] {
        self.slots
    }

    /// properties 的名字，按存的次序：各 property 槽，再是分段属性（有的话）
    pub fn prop_names(&self) -> impl Iterator<Item = &'static str> + '_ {
        Slot::prop_names(self.slots, self.segs)
    }
}
