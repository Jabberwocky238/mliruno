//! 编译上下文 [`Context`]：类型、属性、字符串的内容，op 的 trait，方言类型与属性的写法。

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use fixedbitset::FixedBitSet;

use crate::interner::Interner;
use crate::traits::{KNOWN_BITS, known_bit};
use crate::ty::{PRESETS, preset};
use crate::{Attr, AttrData, Dim, IdMap, Operation, ShapedKind, Signedness, Slot, Sym, TraitNameType, Ty, TypeData};

/// 方言类型或方言属性的写法：参数（`Extended` 的 `params`）与名字之后的文字互转，由方言登记进 [`Context`]
#[derive(Debug, Clone, Copy)]
pub struct Syntax {
    /// 读名字之后的文字：给出参数与读掉的字节数；失败给出位置与说明
    pub parse: fn(&Context, &str) -> Result<(Box<[Attr]>, usize), (usize, String)>,
    /// 写名字之后的文字，接在末尾
    pub print: fn(&Context, &[Attr], &mut String),
}

/// 编译上下文，对应 MLIR 的 `MLIRContext`。
///
/// 相对单例：一次编译建一个，显式传递，不是进程级全局对象。复制得到的是同一个上下文的又一个引用；由它建出的图
/// （及 fork、借出的子图）都带着一个，见 [`ControlFlowGraph::ctx`](crate::ControlFlowGraph::ctx)。
///
/// 类型、属性、字符串的内容在这里各存一份，各处只拿句柄（[`Ty`]、[`Attr`]、[`Sym`]），句柄相等即内容相同。存取不加锁，
/// 几个线程可以同时用。
///
/// 方言在建图之前登记（`&mut self` 的方法）：op 的 trait、方言类型与属性的写法。每个 trait 名（[`Traits`](crate::Traits)
/// 的常量）分一个位，每个 op 编号一张位图；[`has_trait`](Self::has_trait) 查表即得。
#[derive(Debug, Clone, Default)]
pub struct Context(Arc<Inner>);

/// [`Context`] 的内容
#[derive(Debug)]
struct Inner {
    /// [`Traits`](crate::Traits) 之外的 trait 名 → 位号（`Traits` 里的名字位号固定，见 `known_bit`）
    bits: IdMap<&'static TraitNameType, u32>,
    /// op 编号 → 它的 trait 位集
    ops: Vec<FixedBitSet>,
    /// op 编号 → 它的 property 名，按存的次序；没登记的为 `None`
    props: Vec<Option<Box<[Sym]>>>,
    /// 方言类型的写法，按带方言前缀的名字（`gpu.mma_matrix`）
    type_syntax: IdMap<Sym, Syntax>,
    /// 方言属性的写法，同上
    attr_syntax: IdMap<Sym, Syntax>,
    /// 打印时取别名的属性：名字 → 别名的基础名
    aliases: IdMap<Sym, Sym>,
    types: Interner<TypeData>,
    attrs: Interner<AttrData>,
    syms: Interner<Box<str>>,
}

/// 预置的类型、单元属性、空串已在各自的固定编号上
impl Default for Inner {
    fn default() -> Self {
        let (types, attrs, syms) = (Interner::new(), Interner::new(), Interner::new());
        for (ty, data) in PRESETS {
            let id = types.intern(data);
            debug_assert_eq!(id, ty.index());
        }
        let (unit, empty) = (attrs.intern(AttrData::Unit), syms.intern(Box::from("")));
        debug_assert_eq!((unit, empty), (Attr::UNIT.index(), Sym::EMPTY.index()));
        Self { bits: IdMap::default(), ops: Vec::new(), props: Vec::new(), type_syntax: IdMap::default(), attr_syntax: IdMap::default(), aliases: IdMap::default(), types, attrs, syms }
    }
}

impl Context {
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记方言用：内容还没被别处引用时才能改
    fn registry(&mut self) -> &mut Inner {
        Arc::get_mut(&mut self.0).expect("方言要在建图之前登记")
    }

    /// 与 `o` 是不是同一个上下文：是才能拿一边的句柄到另一边取
    #[inline]
    pub fn same(&self, o: &Self) -> bool {
        Arc::ptr_eq(&self.0, &o.0)
    }

    /// trait `name` 的位号（第一次见到时分配）
    fn trait_bit(&mut self, name: &'static TraitNameType) -> u32 {
        if let Some(b) = known_bit(name) {
            return b;
        }
        let bits = &mut self.registry().bits;
        let next = KNOWN_BITS + bits.len() as u32;
        *bits.entry(name).or_insert(next)
    }

    /// 记下编号为 `kind` 的 op 有哪些 trait（覆盖之前的记录）
    pub fn declare_op(&mut self, kind: u32, traits: &[&'static TraitNameType]) {
        let mut set = FixedBitSet::new();
        for t in traits {
            set.grow_and_insert(self.trait_bit(t) as usize);
        }
        let (ops, k) = (&mut self.registry().ops, kind as usize);
        if ops.len() <= k {
            ops.resize_with(k + 1, FixedBitSet::new);
        }
        ops[k] = set;
    }

    /// 登记方言类型 `name`（带方言前缀，不带 `!`）的写法（覆盖之前的记录）
    pub fn declare_type(&mut self, name: &str, syntax: Syntax) {
        let name = self.sym(name);
        self.registry().type_syntax.insert(name, syntax);
    }

    /// 登记方言属性 `name`（带方言前缀，不带 `#`）的写法（覆盖之前的记录）
    pub fn declare_attr(&mut self, name: &str, syntax: Syntax) {
        let name = self.sym(name);
        self.registry().attr_syntax.insert(name, syntax);
    }

    /// 登记打印时取别名的属性（MLIR 的 `OpAsmDialectInterface::getAlias`）：名为 `name`（方言属性带前缀，不带 `#`）的写成 `#base`、`#base1`、..
    pub fn declare_alias(&mut self, name: &str, base: &str) {
        let (name, base) = (self.sym(name), self.sym(base));
        self.registry().aliases.insert(name, base);
    }

    /// 名为 `name` 的属性的别名基础名；不取别名为 `None`
    #[inline]
    pub fn alias(&self, name: Sym) -> Option<&str> {
        self.0.aliases.get(&name).map(|&b| self.sym_str(b))
    }

    /// 方言类型 `name` 的写法；没有登记为 `None`
    #[inline]
    pub fn type_syntax(&self, name: Sym) -> Option<&Syntax> {
        self.0.type_syntax.get(&name)
    }

    /// 方言属性 `name` 的写法；没有登记为 `None`
    #[inline]
    pub fn attr_syntax(&self, name: Sym) -> Option<&Syntax> {
        self.0.attr_syntax.get(&name)
    }

    /// 编号为 `kind` 的 op 是否有 trait `name`（总是内联：`name` 是常量时 `known_bit` 在编译期算出位号，只剩查位）
    #[inline(always)]
    pub fn kind_has_trait(&self, kind: u32, name: &TraitNameType) -> bool {
        let (Some(b), Some(map)) = (known_bit(name).or_else(|| self.0.bits.get(name).copied()), self.0.ops.get(kind as usize)) else { return false };
        map.contains(b as usize)
    }

    /// `op` 是否有 trait `name`（按它注册时的编号查位图；未登记的 op 没有任何 trait）
    #[inline(always)]
    pub fn has_trait(&self, op: &Operation, name: &TraitNameType) -> bool {
        op.kind().is_some_and(|k| self.kind_has_trait(k, name))
    }

    // ---- 类型 ----

    /// 驻留类型
    #[inline]
    pub fn ty(&self, data: TypeData) -> Ty {
        preset(&data).unwrap_or_else(|| Ty::at(self.0.types.intern(data)))
    }

    /// 类型 `t` 的内容
    #[inline]
    pub fn ty_data(&self, t: Ty) -> &TypeData {
        self.0.types.get(t.index())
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

    // ---- 属性 ----

    /// 驻留属性
    #[inline]
    pub fn attr(&self, data: AttrData) -> Attr {
        if data == AttrData::Unit { Attr::UNIT } else { Attr::at(self.0.attrs.intern(data)) }
    }

    /// 属性 `a` 的内容
    #[inline]
    pub fn attr_data(&self, a: Attr) -> &AttrData {
        self.0.attrs.get(a.index())
    }

    // ---- 字符串 ----

    /// 驻留字符串；已有的不分配
    pub fn sym(&self, s: &str) -> Sym {
        Sym::at(self.0.syms.intern_by(s, |x, k| **x == *k, || Box::from(s)))
    }

    /// 字符串 `s` 的内容
    #[inline]
    pub fn sym_str(&self, s: Sym) -> &str {
        self.0.syms.get(s.index())
    }

    // ---- op 的 property 名 ----

    /// 按槽位表 `slots` 登记编号为 `kind` 的 op 的 property 名（覆盖之前的记录）；`segs`：有没有 operand / 结果分段属性
    pub fn declare_slots(&mut self, kind: u32, slots: &[Slot], segs: [bool; 2]) {
        let names = Slot::prop_names(slots, segs).map(|n| self.sym(n)).collect();
        let (props, k) = (&mut self.registry().props, kind as usize);
        if props.len() <= k {
            props.resize_with(k + 1, || None);
        }
        props[k] = Some(names);
    }

    /// 编号为 `kind` 的 op 的 property 名，按存的次序：各 property 槽，再是分段属性（有的话）；没登记过为 `None`
    #[inline]
    pub fn prop_names(&self, kind: u32) -> Option<&[Sym]> {
        self.0.props.get(kind as usize)?.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FloatKind;

    #[test]
    fn presets_at_fixed_ids() {
        let t = Context::new();
        for (ty, data) in PRESETS {
            assert_eq!(t.ty_data(ty), &data);
            assert_eq!(t.ty(data), ty);
        }
        assert_eq!(t.attr(AttrData::Unit), Attr::default());
        assert_eq!(t.attr_data(Attr::UNIT), &AttrData::Unit);
        assert_eq!((t.sym(""), t.sym_str(Sym::default())), (Sym::EMPTY, ""));
    }

    /// 内容相同给同一个句柄；符号、宽度、形状、参数不同的各是各的
    #[test]
    fn same_content_same_handle() {
        let t = Context::new();
        assert_eq!(t.vector(&[4], Ty::F32), t.vector(&[4], Ty::F32));
        assert_ne!(t.vector(&[4], Ty::F32), t.vector(&[2, 2], Ty::F32));
        assert_ne!(t.ty(TypeData::Integer { signedness: Signedness::Unsigned, width: 32 }), Ty::I32);
        let array = |n: i64, elem| {
            let params = Box::from([t.attr(AttrData::int(n.into(), None)), t.attr(AttrData::Type(elem))]);
            t.ty(TypeData::Extended { name: t.sym("llvm.array"), params })
        };
        assert_eq!(array(4, Ty::I32), array(4, Ty::I32));
        assert_ne!(array(4, Ty::I32), array(5, Ty::I32));
        assert_ne!(array(4, Ty::I32), array(4, Ty::I64));
    }

    /// 浮点按位区分：0 与 -0、两种 NaN 各是各的，嵌在数组、字典里也一样
    #[test]
    fn floats_by_bits() {
        let t = Context::new();
        let float = |bits| t.attr(AttrData::Float { kind: FloatKind::F64, bits: [bits, 0], ty: Some(Ty::F64) });
        let nested = |a| t.attr(AttrData::Dict(Box::from([(t.sym("k"), t.attr(AttrData::Array(Box::from([a]))))])));
        let bits = [0, 1 << 63, 0x7ff8_0000_0000_0000, 0x7ff8_0000_0000_0001];
        for (i, &a) in bits.iter().enumerate() {
            for (j, &b) in bits.iter().enumerate() {
                assert_eq!(float(a) == float(b), i == j);
                assert_eq!(nested(float(a)) == nested(float(b)), i == j);
            }
        }
    }

    #[test]
    fn element_queries() {
        let t = Context::new();
        let shaped = |kind, shape: Option<&[Dim]>, elem| t.ty(TypeData::Shaped { kind, shape: shape.map(Box::from), elem, extras: Box::from([]) });
        let v = t.vector(&[2, 3], Ty::BF16);
        assert_eq!((t.elem(v), t.bit_width(v), t.element_count(v)), (Ty::BF16, Some(16), Some(6)));
        assert_eq!((t.elem(Ty::INDEX), t.bit_width(Ty::INDEX), t.element_count(Ty::INDEX)), (Ty::INDEX, Some(64), Some(1)));
        assert_eq!(t.element_count(shaped(ShapedKind::Vector, Some(&[Dim::Scalable(4)]), Ty::I8)), Some(4));
        assert_eq!(t.element_count(shaped(ShapedKind::Tensor, Some(&[Dim::Static(2), Dim::Dynamic]), Ty::I8)), None);
        assert_eq!(t.element_count(shaped(ShapedKind::MemRef, None, Ty::I8)), None);
        assert_eq!(t.bit_width(t.ty(TypeData::Complex(Ty::F32))), None);
    }

    #[test]
    fn slots_by_kind() {
        const SLOTS: &[Slot] = &[Slot::prop("value")];
        let mut t = Context::new();
        t.declare_slots(7, SLOTS, [true, false]);
        assert!(t.prop_names(7).unwrap().iter().map(|&n| t.sym_str(n)).eq(["value", "operandSegmentSizes"]));
        assert!(t.prop_names(3).is_none() && t.prop_names(8).is_none());
        t.declare_slots(7, &[], [false, false]);
        assert_eq!(t.prop_names(7), Some(&[][..]));
    }

    /// 复制出的是同一个上下文；类型与属性的写法各登记各的
    #[test]
    fn shared_and_registered() {
        let mut t = Context::new();
        let syntax = |tag: &'static str| match tag {
            "a" => Syntax { parse: |_, s| Ok((Box::default(), s.len())), print: |_, ps, out| out.push_str(if ps.is_empty() { "<a>" } else { "" }) },
            _ => Syntax { parse: |_, _| Err((0, String::from("no"))), print: |_, _, _| {} },
        };
        t.declare_type("x.a", syntax("a"));
        t.declare_attr("x.b", syntax("b"));
        let c = t.clone();
        assert!(c.same(&t) && !c.same(&Context::new()));
        let (a, b) = (c.sym("x.a"), c.sym("x.b"));
        assert!(c.type_syntax(b).is_none() && c.attr_syntax(a).is_none());
        let mut out = String::new();
        (c.type_syntax(a).unwrap().print)(&c, &[], &mut out);
        assert_eq!(out, "<a>");
        assert_eq!((c.attr_syntax(b).unwrap().parse)(&c, "<b>"), Err((0, String::from("no"))));
    }

    /// 建图之后不能再登记
    #[test]
    #[should_panic(expected = "方言要在建图之前登记")]
    fn late_registration_panics() {
        let mut t = Context::new();
        let _cfg = crate::ControlFlowGraph::new(&t);
        t.declare_op(0, &[]);
    }
}
