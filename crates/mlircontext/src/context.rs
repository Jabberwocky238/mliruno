use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;

use crate::trait_names::{known_bit, KNOWN_BITS};
use fixedbitset::FixedBitSet;
use crate::interned::TyEntry;
use crate::{Attr, Attribute, Dim, IdMap, Interner, IntoStatic, KindSlots, NamedAttr, Operation, ShapedKind, Signedness, Slot, Str, Sym, Ty, Type, TypeData};

/// 驻留表（类型、字符串；SPEC 12.24 T45）：[`Context`] 与它建出的各个 IR（及其 fork、借出的子 IR）共享同一份，
/// 所以各处驻留出的句柄可以直接比较
#[derive(Debug, Clone)]
pub struct Interners {
    /// 类型：正本是 [`TypeData`]，每项带同编号的旧结构化 `Type` 缓存（S4a；S4b 迁完删缓存）
    types: Arc<Interner<TyEntry>>,
    syms: Arc<Interner<Box<str>>>,
    /// S5 过渡：属性先以旧的结构化 `Attribute` 驻留，[`Attr`] 指向这张表
    attrs: Arc<Interner<Attribute<'static>>>,
    /// 各 op 的槽位表，按注册编号（properties 的名字从这里取）
    kinds: Arc<Interner<KindSlots>>,
}

impl Default for Interners {
    fn default() -> Self {
        Self { types: Arc::new(Interner::types()), syms: Arc::new(Interner::new()), attrs: Arc::new(Interner::legacy_attrs()), kinds: Arc::new(Interner::new()) }
    }
}

impl Interners {
    /// 与 `o` 是不是同一份表：是才能拿一边的句柄到另一边取
    #[inline]
    pub fn same(&self, o: &Self) -> bool {
        Arc::ptr_eq(&self.types, &o.types)
    }

    /// 句柄 `t` 的类型
    #[inline]
    pub fn ty_data(&self, t: Ty) -> &TypeData {
        &self.types.get(t.index()).data
    }

    /// 驻留类型（子类型、属性、名字已是句柄）
    pub fn ty(&self, data: TypeData) -> Ty {
        if let Some(t) = Ty::preset(&data) {
            return t;
        }
        Ty::at(self.types.intern_by(&data, |e, k| e.data == *k, || TyEntry { legacy: self.legacy_of(&data), data: data.clone() }))
    }

    /// 无符号约定的 `width` 位整数（`i32`）
    #[inline]
    pub fn int(&self, width: u32) -> Ty {
        self.ty(TypeData::Integer { signedness: Signedness::Signless, width })
    }

    /// 定长向量 `vector<AxBx..xelem>`
    pub fn vector(&self, dims: &[i64], elem: Ty) -> Ty {
        let shape = Some(dims.iter().map(|&n| Dim::Static(n)).collect());
        self.ty(TypeData::Shaped { kind: ShapedKind::Vector, shape, elem, extras: Box::from([]) })
    }

    /// 元素类型（没有形状的就是它自己）
    #[inline]
    pub fn elem(&self, t: Ty) -> Ty {
        match self.ty_data(t) {
            TypeData::Shaped { elem, .. } => *elem,
            _ => t,
        }
    }

    /// 元素的位宽（`index` 按 64）；元素不是整数、浮点为 `None`
    pub fn bit_width(&self, t: Ty) -> Option<u32> {
        match self.ty_data(self.elem(t)) {
            TypeData::Integer { width, .. } => Some(*width),
            TypeData::Index => Some(64),
            TypeData::Float(k) => Some(k.bits()),
            _ => None,
        }
    }

    /// 元素个数（没有形状的为 1，可伸缩维按最小长度）；有动态维、无秩、放不下为 `None`
    pub fn element_count(&self, t: Ty) -> Option<usize> {
        let TypeData::Shaped { shape, .. } = self.ty_data(t) else { return Some(1) };
        shape.as_deref()?.iter().try_fold(1usize, |n, d| match d {
            Dim::Static(k) | Dim::Scalable(k) => n.checked_mul(usize::try_from(*k).ok()?),
            Dim::Dynamic => None,
        })
    }

    /// S4a 过渡（S4b 删）：由 `TypeData` 拼出旧结构化类型，作驻留表里的缓存
    fn legacy_of(&self, data: &TypeData) -> Type<'static> {
        let ty = |t: &Ty| self.legacy_type(*t).clone();
        let tys = |ts: &[Ty]| ts.iter().map(ty).collect::<Vec<_>>();
        let attrs = |a: &[Attr]| a.iter().map(|a| self.legacy_attr(*a).clone()).collect::<Vec<_>>();
        let s = |x: Sym| Str::from(alloc::string::String::from(self.sym_str(x)));
        match data {
            TypeData::Integer { signedness, width } => Type::Integer { signedness: *signedness, width: *width },
            TypeData::Float(k) => Type::Float(*k),
            TypeData::Index => Type::Index,
            TypeData::NoneType => Type::NoneType,
            TypeData::Token => Type::Token,
            TypeData::Complex(t) => Type::Complex(Box::new(ty(t))),
            TypeData::Tuple(ts) => Type::Tuple(Box::new(tys(ts))),
            TypeData::Function { inputs, results } => Type::Function(Box::new(crate::FunctionType { inputs: tys(inputs), results: tys(results) })),
            TypeData::Shaped { kind, shape, elem, extras } => Type::Shaped(Box::new(crate::Shaped { kind: *kind, shape: shape.as_ref().map(|d| d.to_vec()), elem: Box::new(ty(elem)), extras: attrs(extras) })),
            TypeData::Extended { name, body, params } => Type::Extended(Box::new(crate::Extended { name: s(*name), body: body.map(s), params: attrs(params) })),
        }
    }

    /// 字符串的驻留表
    #[inline]
    pub fn syms(&self) -> &Interner<Box<str>> {
        &self.syms
    }

    /// 登记编号为 `kind` 的 op 的槽位表（注册时；同一编号只记第一次的）与它有没有 operand / 结果分段属性
    pub fn declare_slots(&self, kind: u32, slots: &'static [Slot], segs: [bool; 2]) {
        self.kinds.intern_by(&kind, |k, &kind| k.kind() == kind, || KindSlots::new(kind, slots, segs));
    }

    /// 编号为 `kind` 的 op 的槽位表；没登记过为 `None`
    pub fn kind_slots(&self, kind: u32) -> Option<&KindSlots> {
        self.kinds.find_by(&kind, |k, &kind| k.kind() == kind).map(|id| self.kinds.get(id))
    }

    /// 驻留字符串
    pub fn sym(&self, s: &str) -> Sym {
        Sym::at(self.syms.intern_by(s, |x, k| **x == *k, || Box::from(s)))
    }

    /// 句柄 `s` 的字符串
    #[inline]
    pub fn sym_str(&self, s: Sym) -> &str {
        self.syms.get(s.index())
    }

    /// 驻留可丢弃属性：名字与值（unit 值为 [`Attr::UNIT`]）
    pub fn named_attr(&self, a: &NamedAttr<'_>) -> (Sym, Attr) {
        (self.sym(&a.name), a.value.as_ref().map_or(Attr::UNIT, |v| self.legacy_attr_id(v)))
    }

    /// S5 过渡：句柄 `a` 对应的结构化属性（借的是驻留表，与表同寿）
    #[inline]
    pub fn legacy_attr(&self, a: Attr) -> &Attribute<'static> {
        self.attrs.get(a.index())
    }

    /// S5 过渡：驻留结构化属性，给出句柄；只在第一次见到时拷一份（字符串转成自有）
    pub fn legacy_attr_id(&self, a: &Attribute<'_>) -> Attr {
        if matches!(a, Attribute::Unit) {
            return Attr::UNIT;
        }
        Attr::at(self.attrs.intern_by(
            a,
            |s, k| {
                let s: &Attribute<'_> = s;
                s == k
            },
            || a.clone().into_static(),
        ))
    }

    /// 驻留没有参数、不带类型的扩展属性 `#name body`（`body` 含尖括号）：与 [`Self::legacy_attr_id`] 给同一个句柄，
    /// 但已驻留过时不建临时属性、不分配（溢出标记这类每个 op 写一次的属性走这里）
    pub fn ext_attr_id(&self, name: &str, body: &str) -> Attr {
        Attr::at(self.attrs.intern_by(
            &crate::interned::ExtKey { name, body },
            |s, k| matches!(s, Attribute::Extended { ext, ty: None } if ext.params.is_empty() && ext.name == *k.name && ext.body.as_deref() == Some(k.body)),
            || Attribute::Extended {
                ext: Box::new(crate::Extended { name: crate::Str::from(alloc::string::String::from(name)), body: Some(crate::Str::from(alloc::string::String::from(body))), params: Vec::new() }),
                ty: None,
            },
        ))
    }

    /// S4b 过渡（迁完删）：句柄 `t` 对应的旧结构化类型（驻留表里同编号的缓存）
    #[inline]
    pub fn legacy_type(&self, t: Ty) -> &Type<'static> {
        &self.types.get(t.index()).legacy
    }

    /// S4b 过渡（迁完删）：驻留旧的结构化类型，给出句柄。先逐层转成 [`TypeData`]（子类型、属性、名字各自驻留），
    /// 按它浅查；第一次见到时把原样拷一份作缓存
    pub fn legacy_ty(&self, ty: &Type<'_>) -> Ty {
        let data = match ty {
            Type::Integer { signedness, width } => TypeData::Integer { signedness: *signedness, width: *width },
            Type::Float(k) => TypeData::Float(*k),
            Type::Index => return Ty::INDEX,
            Type::NoneType => return Ty::NONE,
            Type::Token => TypeData::Token,
            Type::Complex(t) => TypeData::Complex(self.legacy_ty(t)),
            Type::Tuple(ts) => TypeData::Tuple(ts.iter().map(|t| self.legacy_ty(t)).collect()),
            Type::Function(f) => TypeData::Function { inputs: f.inputs.iter().map(|t| self.legacy_ty(t)).collect(), results: f.results.iter().map(|t| self.legacy_ty(t)).collect() },
            Type::Shaped(s) => TypeData::Shaped {
                kind: s.kind,
                shape: s.shape.as_deref().map(Box::from),
                elem: self.legacy_ty(&s.elem),
                extras: s.extras.iter().map(|a| self.legacy_attr_id(a)).collect(),
            },
            Type::Extended(e) => TypeData::Extended { name: self.sym(&e.name), body: e.body.as_deref().map(|b| self.sym(b)), params: e.params.iter().map(|a| self.legacy_attr_id(a)).collect() },
        };
        if let Some(t) = Ty::preset(&data) {
            return t;
        }
        Ty::at(self.types.intern_by(&data, |e, k| e.data == *k, || TyEntry { legacy: ty.clone().into_static(), data: data.clone() }))
    }
}

/// 编译上下文，对应 MLIR 的 `MLIRContext`。
///
/// 相对单例：一次编译建一个，显式传递 / 借用，用来避免重复构建、让类型与属性在其内唯一可匹配。
/// 不是进程级全局对象。
///
/// 维护 op trait 的位集表（[`FixedBitSet`]）：每个 trait 名（[`Traits`](crate::Traits) 的常量）分一个位，每个 op 编号
/// （注册时分配的稠密编号）一张位图；[`has_trait`](Self::has_trait) 查表即得。
#[derive(Debug, Default)]
pub struct Context {
    /// [`Traits`](crate::Traits) 之外的 trait 名 → 位号（`Traits` 里的名字位号固定，见 `known_bit`）
    bits: IdMap<&'static str, u32>,
    /// op 编号 → 它的 trait 位集
    ops: Vec<FixedBitSet>,
    interners: Interners,
}

impl Context {
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// 驻留表（建 IR 时交给它，见 [`Interners`]）
    #[inline]
    pub fn interners(&self) -> &Interners {
        &self.interners
    }

    /// trait `name` 的位号（第一次见到时分配）
    pub fn trait_bit(&mut self, name: &'static str) -> u32 {
        if let Some(b) = known_bit(name) {
            return b;
        }
        let next = KNOWN_BITS + self.bits.len() as u32;
        *self.bits.entry(name).or_insert(next)
    }

    /// 记下编号为 `kind` 的 op 有哪些 trait（覆盖之前的记录）
    pub fn declare_op(&mut self, kind: u32, traits: &[&'static str]) {
        let k = kind as usize;
        if self.ops.len() <= k {
            self.ops.resize_with(k + 1, FixedBitSet::new);
        }
        let mut set = FixedBitSet::new();
        for t in traits {
            set.grow_and_insert(self.trait_bit(t) as usize);
        }
        self.ops[k] = set;
    }

    /// 编号为 `kind` 的 op 是否有 trait `name`（总是内联：`name` 是常量时 [`known_bit`] 在编译期算出位号，只剩查位）
    #[inline(always)]
    pub fn kind_has_trait(&self, kind: u32, name: &str) -> bool {
        let (Some(b), Some(map)) = (known_bit(name).or_else(|| self.bits.get(name).copied()), self.ops.get(kind as usize)) else { return false };
        map.contains(b as usize)
    }

    /// `op` 是否有 trait `name`（按它注册时的编号查位图；未登记的 op 没有任何 trait）
    #[inline(always)]
    pub fn has_trait(&self, op: &Operation<'_>, name: &str) -> bool {
        op.kind().is_some_and(|k| self.kind_has_trait(k, name))
    }
}
