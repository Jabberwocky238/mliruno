use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;

use crate::trait_names::{known_bit, KNOWN_BITS};
use crate::{Attr, Attribute, IdMap, Interner, IntoStatic, KindSlots, NamedAttr, Operation, Slot, Sym, Ty, Type, TypeData};

/// 驻留表（类型、字符串；SPEC 12.24 T45）：[`Context`] 与它建出的各个 IR（及其 fork、借出的子 IR）共享同一份，
/// 所以各处驻留出的句柄可以直接比较
#[derive(Debug, Clone)]
pub struct Interners {
    types: Arc<Interner<TypeData>>,
    syms: Arc<Interner<Box<str>>>,
    /// S2/S3a 过渡（S4 删）：值与 op 结果的类型先以旧的结构化 `Type` 驻留，[`Ty`] 指向这张表
    legacy: Arc<Interner<Type<'static>>>,
    /// S5 过渡：属性先以旧的结构化 `Attribute` 驻留，[`Attr`] 指向这张表
    attrs: Arc<Interner<Attribute<'static>>>,
    /// 各 op 的槽位表，按注册编号（properties 的名字从这里取）
    kinds: Arc<Interner<KindSlots>>,
}

impl Default for Interners {
    fn default() -> Self {
        Self { types: Arc::new(Interner::types()), syms: Arc::new(Interner::new()), legacy: Arc::new(Interner::legacy()), attrs: Arc::new(Interner::legacy_attrs()), kinds: Arc::new(Interner::new()) }
    }
}

impl Interners {
    /// 与 `o` 是不是同一份表：是才能拿一边的句柄到另一边取
    #[inline]
    pub fn same(&self, o: &Self) -> bool {
        Arc::ptr_eq(&self.legacy, &o.legacy)
    }

    /// 类型的驻留表
    #[inline]
    pub fn types(&self) -> &Interner<TypeData> {
        &self.types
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

    /// 字符串 `s` 驻留过就给出句柄（不驻留）
    pub fn find_sym(&self, s: &str) -> Option<Sym> {
        self.syms.find_by(s, |x, k| **x == *k).map(Sym::at)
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

    /// S3a 过渡（S4 删）：句柄 `t` 对应的旧结构化类型
    #[inline]
    pub fn legacy_type(&self, t: Ty) -> &Type<'static> {
        self.legacy.get(t.index())
    }

    /// S2/S3a 过渡（S4 删）：驻留旧的结构化类型，给出句柄；只在第一次见到时拷一份（字符串转成自有）
    pub fn legacy_ty(&self, ty: &Type<'_>) -> Ty {
        Ty::at(self.legacy.intern_by(
            ty,
            |s, k| {
                let s: &Type<'_> = s;
                s == k
            },
            || ty.clone().into_static(),
        ))
    }
}

/// 编译上下文，对应 MLIR 的 `MLIRContext`。
///
/// 相对单例：一次编译建一个，显式传递 / 借用，用来避免重复构建、让类型与属性在其内唯一可匹配。
/// 不是进程级全局对象。
///
/// 维护 op trait 的位图表：每个 trait 名（[`Traits`](crate::Traits) 的常量）分一个位，每个 op 编号
/// （注册时分配的稠密编号）一张位图；[`has_trait`](Self::has_trait) 查表即得。
#[derive(Debug, Default)]
pub struct Context {
    /// [`Traits`](crate::Traits) 之外的 trait 名 → 位号（`Traits` 里的名字位号固定，见 `known_bit`）
    bits: IdMap<&'static str, u32>,
    /// op 编号 → 位图
    ops: Vec<Vec<u64>>,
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
            self.ops.resize_with(k + 1, Vec::new);
        }
        let mut map = Vec::new();
        for t in traits {
            let b = self.trait_bit(t) as usize;
            if map.len() <= b / 64 {
                map.resize(b / 64 + 1, 0u64);
            }
            map[b / 64] |= 1 << (b % 64);
        }
        self.ops[k] = map;
    }

    /// 编号为 `kind` 的 op 是否有 trait `name`（总是内联：`name` 是常量时 [`known_bit`] 在编译期算出位号，只剩查位）
    #[inline(always)]
    pub fn kind_has_trait(&self, kind: u32, name: &str) -> bool {
        let (Some(b), Some(map)) = (known_bit(name).or_else(|| self.bits.get(name).copied()), self.ops.get(kind as usize)) else { return false };
        let b = b as usize;
        map.get(b / 64).is_some_and(|w| w >> (b % 64) & 1 == 1)
    }

    /// `op` 是否有 trait `name`（按它注册时的编号查位图；未登记的 op 没有任何 trait）
    #[inline(always)]
    pub fn has_trait(&self, op: &Operation<'_>, name: &str) -> bool {
        op.kind().is_some_and(|k| self.kind_has_trait(k, name))
    }
}
