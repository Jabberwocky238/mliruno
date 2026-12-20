use alloc::boxed::Box;
use alloc::vec::Vec;

use smallvec::SmallVec;

use crate::{Attr, Attribute, BlockId, Interners, NamedAttr, Sym, RegionId, Slot, SlotArity, Str, Ty, ValueId};

/// 几个 id，内联存放。
pub type Ids<T> = SmallVec<[T; 2]>;

/// op 的四类分组。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Operands,
    Results,
    Successors,
    Regions,
}

impl Part {
    const fn slot(self) -> usize {
        match self {
            Part::Operands => 0,
            Part::Results => 1,
            Part::Successors => 2,
            Part::Regions => 3,
        }
    }
}

/// op 的原始状态：没有类型可言。`SsaCfg` 中存放的就是它；
/// 结构化的 op 结构体通过 `TryFrom<&Operation>` 从它转换而来。
///
/// operand / result / successor / region 各自平铺存放，分组大小另存（`sizes`）。
/// 改动这些 id 要经 `SsaCfg`，才能维持 use-def。
#[derive(Debug, Clone, Default)]
pub struct Operation<'a> {
    /// 完整 op 名（`dialect.op`）
    name: Str<'a>,
    operands: Ids<ValueId>,
    results: Ids<ValueId>,
    /// 各结果的类型（驻留句柄，与 `SsaCfg` 值表中的类型同步）；单结果的 op 不另外分配
    result_types: SmallVec<[Ty; 1]>,
    /// 后继、region 与可丢弃属性：多数 op 都没有，有时才分配
    extra: Option<Box<Extra>>,
    /// 各分组的大小：operands、results、successors、regions 四类依次平铺（每类几组见 `groups`）
    sizes: SmallVec<[u32; 4]>,
    /// 四类各有几组
    groups: [u16; 4],
    /// properties 的值（通用格式里的 `<{...}>`），按槽位次序、缺席为 `None`，不存名字：名字按 `kind` 从驻留表登记的
    /// 槽位表取（[`Interners::kind_slots`]）；有分段属性的 op 末尾还有它们（[`Slot::prop_names`]）
    props: SmallVec<[Option<Attr>; 6]>,
    loc: Option<Str<'a>>,
    /// 注册表给的稠密编号（`Dialects` 中该 op 的下标），打印 / 读写时直接按它取实现；`None` 为尚未登记
    kind: Option<u32>,
}

/// [`Operation`] 中不常有的部分
#[derive(Debug, Clone, Default)]
struct Extra {
    successors: Ids<BlockId>,
    regions: Ids<RegionId>,
    /// 可丢弃属性（通用格式里的 `{...}`）：名字与值都驻留，按写入次序
    attrs: Vec<(Sym, Attr)>,
}

/// 逐项比较（没有后继 / region 时，有没有分配 `extra` 都一样）
impl PartialEq for Operation<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
            && self.operands == other.operands
            && self.results == other.results
            && self.result_types == other.result_types
            && self.successors() == other.successors()
            && self.regions() == other.regions()
            && self.sizes == other.sizes
            && self.groups == other.groups
            && self.props == other.props
            && self.attrs() == other.attrs()
            && self.loc == other.loc
            && self.kind == other.kind
    }
}

impl<'a> Operation<'a> {
    #[inline]
    pub fn new(name: impl Into<Str<'a>>) -> Self {
        Self { name: name.into(), ..Self::default() }
    }

    /// 完整 op 名（`dialect.op`）。
    #[inline]
    pub fn name(&self) -> &Str<'a> {
        &self.name
    }

    /// 方言前缀（第一个 `.` 之前）。
    #[inline]
    pub fn dialect(&self) -> &str {
        self.name.split_once('.').map_or(&*self.name, |(d, _)| d)
    }

    #[inline]
    pub fn operands(&self) -> &[ValueId] {
        &self.operands
    }

    #[inline]
    pub fn results(&self) -> &[ValueId] {
        &self.results
    }

    /// 各结果的类型（驻留句柄；结构见 `Interners`）
    #[inline]
    pub fn result_types(&self) -> &[Ty] {
        &self.result_types
    }

    #[inline]
    pub fn successors(&self) -> &[BlockId] {
        self.extra.as_deref().map_or(&[], |e| &e.successors)
    }

    #[inline]
    pub fn regions(&self) -> &[RegionId] {
        self.extra.as_deref().map_or(&[], |e| &e.regions)
    }

    /// properties 的值，按槽位次序（缺席为 `None`；见字段说明）
    #[inline]
    pub fn props(&self) -> &[Option<Attr>] {
        &self.props
    }

    /// 第 `k` 个 property（按槽位次序；宏生成的 `from_op` 静态知道序号）
    #[inline]
    pub fn prop_at(&self, k: usize) -> Option<Attr> {
        self.props.get(k).copied().flatten()
    }

    /// 名为 `name` 的 property 的序号（按 `kind` 取驻留表登记的槽位表）
    pub fn prop_index(&self, itn: &Interners, name: &str) -> Option<usize> {
        itn.kind_slots(self.kind?)?.prop_names().position(|n| n == name)
    }

    /// properties 里名为 `name` 的属性（unit 属性得 `Attribute::Unit`）。`itn` 是建这份 IR 的驻留表；
    /// 热路径别按名字读，按槽位序号（[`Self::prop_at`]）读
    pub fn prop<'s>(&'s self, itn: &'s Interners, name: &str) -> Option<&'s Attribute<'a>> {
        let a = self.prop_at(self.prop_index(itn, name)?)?;
        Some(itn.legacy_attr(a))
    }

    /// properties 的各项（名字、值；unit 属性得 `Attribute::Unit`），按槽位次序，缺席的不给
    pub fn prop_list<'s>(&'s self, itn: &'s Interners) -> impl Iterator<Item = (&'s str, &'s Attribute<'a>)> + 's {
        let names = self.kind.and_then(|k| itn.kind_slots(k));
        names.into_iter().flat_map(|k| k.prop_names()).zip(self.props.iter()).filter_map(move |(n, v)| -> Option<(&'s str, &'s Attribute<'a>)> { Some((n, itn.legacy_attr((*v)?))) })
    }

    /// 可丢弃属性的各项（名字、值；unit 属性得 `Attribute::Unit`），按写入次序
    pub fn attr_list<'s>(&'s self, itn: &'s Interners) -> impl Iterator<Item = (&'s str, &'s Attribute<'a>)> + 's {
        self.attrs().iter().map(move |&(n, v)| -> (&'s str, &'s Attribute<'a>) { (itn.sym_str(n), itn.legacy_attr(v)) })
    }

    /// 有没有名为 `name` 的可丢弃属性
    pub fn has_attr(&self, itn: &Interners, name: &str) -> bool {
        self.attr(itn, name).is_some()
    }

    /// properties 与可丢弃属性都相同（CSE、去重函数等比较 op 时用；S5b-2 起比句柄）
    pub fn same_attrs(&self, o: &Self) -> bool {
        self.props == o.props && self.attrs() == o.attrs()
    }

    /// 可丢弃属性（名字与值的句柄），按写入次序
    #[inline]
    pub fn attrs(&self) -> &[(Sym, Attr)] {
        self.extra.as_deref().map_or(&[], |e| &e.attrs)
    }

    /// 属性 `name`：先找 properties，再找可丢弃属性；unit 属性得 `Attribute::Unit`
    #[inline]
    pub fn prop_or_attr<'s>(&'s self, itn: &'s Interners, name: &str) -> Option<&'s Attribute<'a>> {
        self.prop(itn, name).or_else(|| self.attr(itn, name))
    }

    /// unit 属性的值
    const UNIT: &'static Attribute<'static> = &Attribute::Unit;

    /// 把 `n` 个值按各组个数（[`SlotArity`]）分成区间；多于一个可变组时按 `segments`
    /// （`operandSegmentSizes` 等）分；没有 `segments` 而可变组都是任意个时，各组平分剩下的值
    /// （MLIR 的 `SameVariadicOperandSize` / `SameVariadicResultSize`，如 `memref.extract_strided_metadata`）。
    /// 分不出时为 `None`。
    pub fn split_groups(n: usize, arities: &[SlotArity], segments: Option<&Attribute<'_>>) -> Option<SmallVec<[(usize, usize); 8]>> {
        let variable = arities.iter().filter(|a| **a != SlotArity::One).count();
        // 组数不多：放在栈上，不分配
        let sizes: SmallVec<[usize; 8]> = if variable > 1 {
            match segments {
                Some(Attribute::DenseArray { values, .. }) => values.iter().map(|&v| usize::try_from(v).ok()).collect::<Option<SmallVec<[usize; 8]>>>()?,
                Some(_) => return None,
                None if arities.iter().all(|a| *a != SlotArity::Optional) => {
                    let rest = n.checked_sub(arities.len() - variable)?;
                    if rest % variable != 0 {
                        return None;
                    }
                    arities.iter().map(|a| if *a == SlotArity::One { 1 } else { rest / variable }).collect()
                }
                None => return None,
            }
        } else {
            let fixed = arities.iter().filter(|a| **a == SlotArity::One).count();
            let rest = n.checked_sub(fixed)?;
            arities
                .iter()
                .map(|a| match a {
                    SlotArity::One => Some(1),
                    SlotArity::Optional if rest <= 1 => Some(rest),
                    SlotArity::Optional => None,
                    SlotArity::Variadic => Some(rest),
                })
                .collect::<Option<SmallVec<[usize; 8]>>>()?
        };
        if sizes.len() != arities.len() || sizes.iter().sum::<usize>() != n {
            return None;
        }
        let mut at = 0;
        Some(
            sizes
                .into_iter()
                .map(|k| {
                    let r = (at, at + k);
                    at += k;
                    r
                })
                .collect(),
        )
    }

    /// `part` 按槽位表 `slots`（[`Op::SLOTS`](crate::Op::SLOTS)）里这一部分各组的个数（同 [`split_groups`](Self::split_groups)）
    /// 分成区间：自带的分组个数对得上时用它（读汇编 / 机器码后补进的分组只更新它），否则按分段属性 `segments`
    /// （`operandSegmentSizes` 等）分。给 `#[mlir::op]` 生成的 `TryFrom` 用。
    pub fn groups(&self, itn: &Interners, part: Part, slots: &[Slot], segments: &str) -> Option<SmallVec<[(usize, usize); 8]>> {
        let g = self.group_sizes(part);
        if g.len() == slots.iter().filter(|s| s.part == Some(part)).count() {
            let mut at = 0usize;
            return Some(
                g.iter()
                    .map(|&k| {
                        let r = (at, at + k as usize);
                        at = r.1;
                        r
                    })
                    .collect(),
            );
        }
        let n = match part {
            Part::Operands => self.operands().len(),
            Part::Results => self.result_types().len(),
            Part::Successors => self.successors().len(),
            Part::Regions => self.regions().len(),
        };
        let arities: SmallVec<[SlotArity; 8]> = slots.iter().filter(|s| s.part == Some(part)).map(|s| s.arity).collect();
        Self::split_groups(n, &arities, self.prop_or_attr(itn, segments))
    }

    /// 可丢弃属性里名为 `name` 的（unit 属性得 `Attribute::Unit`）；同 [`prop`](Self::prop)
    pub fn attr<'s>(&'s self, itn: &'s Interners, name: &str) -> Option<&'s Attribute<'a>> {
        let attrs = self.attrs();
        if attrs.is_empty() {
            return None;
        }
        // 名字没驻留过，就一定没有这个属性
        let s = itn.find_sym(name)?;
        attrs.iter().find(|a| a.0 == s).map(|a| itn.legacy_attr(a.1))
    }

    /// 整数可丢弃属性 `name` 的值（放得进 `i64` 时）
    #[inline]
    pub fn int_attr(&self, itn: &Interners, name: &str) -> Option<i64> {
        self.attr(itn, name)?.as_i64()
    }

    #[inline]
    pub fn loc(&self) -> Option<&Str<'a>> {
        self.loc.as_ref()
    }

    /// `part` 的分组大小在 `sizes` 中的位置
    #[inline]
    fn span(&self, part: Part) -> core::ops::Range<usize> {
        let slot = part.slot();
        let start: usize = self.groups[..slot].iter().map(|&n| n as usize).sum();
        start..start + self.groups[slot] as usize
    }

    /// `part` 各分组的大小。
    #[inline]
    pub fn group_sizes(&self, part: Part) -> &[u32] {
        &self.sizes[self.span(part)]
    }

    /// `part` 第 `g` 组在平铺列表中的位置。
    #[inline]
    pub fn group_range(&self, part: Part, g: usize) -> core::ops::Range<usize> {
        let sizes = self.group_sizes(part);
        let start = sizes[..g].iter().sum::<u32>() as usize;
        start..start + sizes[g] as usize
    }

    #[inline]
    pub fn operand_group(&self, g: usize) -> &[ValueId] {
        &self.operands[self.group_range(Part::Operands, g)]
    }

    #[inline]
    pub fn result_group(&self, g: usize) -> &[ValueId] {
        &self.results[self.group_range(Part::Results, g)]
    }

    #[inline]
    pub fn successor_group(&self, g: usize) -> &[BlockId] {
        &self.successors()[self.group_range(Part::Successors, g)]
    }

    #[inline]
    pub fn region_group(&self, g: usize) -> &[RegionId] {
        &self.regions()[self.group_range(Part::Regions, g)]
    }

    // ---- 底层改动：只给 SsaCfg 用，它负责同步 use-def ----

    #[inline]
    pub fn operands_mut(&mut self) -> &mut Ids<ValueId> {
        &mut self.operands
    }

    #[inline]
    pub fn results_mut(&mut self) -> &mut Ids<ValueId> {
        &mut self.results
    }

    #[inline]
    pub fn result_types_mut(&mut self) -> &mut SmallVec<[Ty; 1]> {
        &mut self.result_types
    }

    #[inline]
    pub fn successors_mut(&mut self) -> &mut Ids<BlockId> {
        &mut self.extra.get_or_insert_with(Box::default).successors
    }

    #[inline]
    pub fn regions_mut(&mut self) -> &mut Ids<RegionId> {
        &mut self.extra.get_or_insert_with(Box::default).regions
    }

    /// 改 `part` 已有各组的大小（组数不变；要换组用 [`set_group_sizes`](Self::set_group_sizes)）
    #[inline]
    pub fn group_sizes_mut(&mut self, part: Part) -> &mut [u32] {
        let r = self.span(part);
        &mut self.sizes[r]
    }

    /// `part` 的分组整个换成 `sizes`
    pub fn set_group_sizes(&mut self, part: Part, sizes: impl IntoIterator<Item = u32>) {
        let r = self.span(part);
        // 常见情形：这一类在最后（新建 op 时依次设置），截断后追加即可
        if r.end == self.sizes.len() {
            self.sizes.truncate(r.start);
            self.sizes.extend(sizes);
            self.groups[part.slot()] = u16::try_from(self.sizes.len() - r.start).expect("分组太多");
            return;
        }
        let tail: SmallVec<[u32; 4]> = self.sizes.drain(r.start..).skip(r.len()).collect();
        let before = self.sizes.len();
        self.sizes.extend(sizes);
        self.groups[part.slot()] = u16::try_from(self.sizes.len() - before).expect("分组太多");
        self.sizes.extend(tail);
    }

    /// properties 的值（按槽位次序；见字段说明）
    #[inline]
    pub fn props_mut(&mut self) -> &mut SmallVec<[Option<Attr>; 6]> {
        &mut self.props
    }

    /// 可丢弃属性整个换成 `attrs`；为空时不分配 `extra`
    #[inline]
    pub fn set_attrs(&mut self, attrs: Vec<(Sym, Attr)>) {
        match &mut self.extra {
            Some(e) => e.attrs = attrs,
            None if attrs.is_empty() => {}
            None => self.extra = Some(Box::new(Extra { attrs, ..Extra::default() })),
        }
    }

    #[inline]
    pub fn attrs_mut(&mut self) -> &mut Vec<(Sym, Attr)> {
        &mut self.extra.get_or_insert_with(Box::default).attrs
    }

    // ---- 可丢弃属性的写法（与存储无关；`itn` 是建这份 IR 的驻留表，S5b-2 起名字与值都驻留在它里面） ----

    /// 追加可丢弃属性 `a`（不查重名）
    pub fn push_attr(&mut self, itn: &Interners, a: NamedAttr<'a>) {
        let a = itn.named_attr(&a);
        self.attrs_mut().push(a);
    }

    /// 依次追加 `attrs`（不查重名）
    pub fn extend_attrs(&mut self, itn: &Interners, attrs: impl IntoIterator<Item = NamedAttr<'a>>) {
        for a in attrs {
            self.push_attr(itn, a);
        }
    }

    /// 去掉同名的，再把 `a` 追加在末尾
    pub fn set_attr(&mut self, itn: &Interners, a: NamedAttr<'a>) {
        self.remove_attr(itn, &a.name);
        self.push_attr(itn, a);
    }

    /// 去掉同名的，再把 `a` 按名字有序插入（插在第一个名字比它大的之前）
    pub fn set_attr_sorted(&mut self, itn: &Interners, a: NamedAttr<'a>) {
        self.remove_attr(itn, &a.name);
        self.insert_attr_sorted(itn, a);
    }

    /// 没有同名的才把 `a` 按名字有序插入；有就不动
    pub fn insert_attr_sorted(&mut self, itn: &Interners, a: NamedAttr<'a>) {
        if self.has_attr(itn, &a.name) {
            return;
        }
        let at = self.attrs().iter().position(|x| itn.sym_str(x.0) > &*a.name).unwrap_or(self.attrs().len());
        let a = itn.named_attr(&a);
        self.attrs_mut().insert(at, a);
    }

    /// 去掉名为 `name` 的可丢弃属性
    pub fn remove_attr(&mut self, itn: &Interners, name: &str) {
        self.retain_attrs(itn, |n, _| n != name);
    }

    /// 只留 `keep(名字, 值)` 为真的可丢弃属性（unit 属性的值为 `Attribute::Unit`），次序不变
    pub fn retain_attrs(&mut self, itn: &Interners, mut keep: impl FnMut(&str, &Attribute<'a>) -> bool) {
        if let Some(e) = &mut self.extra {
            e.attrs.retain(|a| keep(itn.sym_str(a.0), itn.legacy_attr(a.1)));
        }
    }

    #[inline]
    pub fn set_loc(&mut self, loc: Option<Str<'a>>) {
        self.loc = loc;
    }

    /// 注册表给的稠密编号
    #[inline]
    pub fn kind(&self) -> Option<u32> {
        self.kind
    }

    #[inline]
    pub fn set_kind(&mut self, kind: Option<u32>) {
        self.kind = kind;
    }
}

/// What an op is made with besides its struct (MLIR's `OperationState`): its operands, result types,
/// successors (each laid end to end, with the size of each group) and regions (how many in each
/// group), its discardable attributes and its location
///
/// 扁平存放（同 [`Operation`]）：建 op 时直接搬进去，不为每组另分配。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OperationState<'a> {
    /// 全部 operand，各组首尾相接
    pub operands: Ids<ValueId>,
    /// 各组 operand 的个数
    pub operand_groups: SmallVec<[u32; 4]>,
    /// 全部结果类型，各组首尾相接
    pub results: SmallVec<[Ty; 1]>,
    /// 各组结果的个数
    pub result_groups: SmallVec<[u32; 2]>,
    /// 全部后继，各组首尾相接
    pub successors: Ids<BlockId>,
    /// 各组后继的个数
    pub successor_groups: SmallVec<[u32; 2]>,
    pub regions: Vec<u32>,
    /// properties 的值，按槽位次序（同 [`Operation::props`]）
    pub props: SmallVec<[Option<Attr>; 6]>,
    /// 可丢弃属性（名字与值的句柄）
    pub attrs: Vec<(Sym, Attr)>,
    /// 产生它的 op 结构体的槽位表与分段属性（`#[mlir::op]` 生成的 `state` 填）：[`Self::named`] 据此给 properties 起名
    pub slots: Option<(&'static [Slot], [bool; 2])>,
    pub loc: Option<Str<'a>>,
    /// 注册表给的稠密编号（见 [`Operation::kind`]）
    pub kind: Option<u32>,
}

impl<'a> OperationState<'a> {
    /// A group of one operand
    #[inline]
    pub fn operand(mut self, v: ValueId) -> Self {
        self.operands.push(v);
        self.operand_groups.push(1);
        self
    }

    /// A group of operands (an optional or variadic one)
    #[inline]
    pub fn operands(mut self, vs: impl IntoIterator<Item = ValueId>) -> Self {
        let n = self.operands.len();
        self.operands.extend(vs);
        self.operand_groups.push((self.operands.len() - n) as u32);
        self
    }

    /// A group of one result, by its interned handle
    #[inline]
    pub fn result_ty(mut self, t: Ty) -> Self {
        self.results.push(t);
        self.result_groups.push(1);
        self
    }

    /// A group of results, by their interned handles
    #[inline]
    pub fn results_ty(mut self, ts: impl IntoIterator<Item = Ty>) -> Self {
        let n = self.results.len();
        self.results.extend(ts);
        self.result_groups.push((self.results.len() - n) as u32);
        self
    }

    #[inline]
    pub fn successor(mut self, b: BlockId) -> Self {
        self.successors.push(b);
        self.successor_groups.push(1);
        self
    }

    #[inline]
    pub fn successors(mut self, bs: impl IntoIterator<Item = BlockId>) -> Self {
        let n = self.successors.len();
        self.successors.extend(bs);
        self.successor_groups.push((self.successors.len() - n) as u32);
        self
    }

    /// 第 `i` 组 operand
    pub fn operand_group(&self, i: usize) -> &[ValueId] {
        let start: u32 = self.operand_groups[..i].iter().sum();
        &self.operands[start as usize..(start + self.operand_groups[i]) as usize]
    }

    /// 第 `i` 组结果类型
    pub fn result_group(&self, i: usize) -> &[Ty] {
        let start: u32 = self.result_groups[..i].iter().sum();
        &self.results[start as usize..(start + self.result_groups[i]) as usize]
    }

    /// A group of one region, empty
    #[inline]
    pub fn region(mut self) -> Self {
        self.regions.push(1);
        self
    }

    /// A group of `n` regions, empty
    #[inline]
    pub fn regions(mut self, n: u32) -> Self {
        self.regions.push(n);
        self
    }

    #[inline]
    /// 追加可丢弃属性 `a`（同 [`Operation::push_attr`]）
    pub fn push_attr(&mut self, itn: &Interners, a: NamedAttr<'a>) {
        self.attrs.push(itn.named_attr(&a));
    }

    /// properties（有名字的，按槽位次序）与可丢弃属性，还原成带名字的属性（unit 值为 `None`）：custom 形式打印
    /// 属性字典用。不知道槽位表时（不是宏生成的 `state`）只有可丢弃属性
    pub fn named(&self, itn: &Interners) -> Vec<NamedAttr<'static>> {
        let named = |n: &str, a: Attr| {
            let v = itn.legacy_attr(a);
            NamedAttr { name: Str::from(alloc::string::String::from(n)), value: (!matches!(v, Attribute::Unit)).then(|| v.clone()) }
        };
        let mut out: Vec<NamedAttr<'static>> = Vec::new();
        if let Some((slots, segs)) = self.slots {
            out.extend(Slot::prop_names(slots, segs).zip(&self.props).filter_map(|(n, v)| Some(named(n, (*v)?))));
        }
        out.extend(self.attrs.iter().map(|&(n, a)| named(itn.sym_str(n), a)));
        out
    }

    /// 按槽位次序追加下一个 property 的值（`None`：缺席），值当场驻留
    pub fn push_prop(&mut self, itn: &Interners, a: Option<&Attribute<'_>>) {
        self.props.push(a.map(|a| itn.legacy_attr_id(a)));
    }

    /// 同 [`Self::push_prop`]，值已是驻留句柄
    #[inline]
    pub fn push_prop_id(&mut self, a: Option<crate::Attr>) {
        self.props.push(a);
    }

    /// 依次追加 `attrs`
    pub fn with_attrs(mut self, itn: &Interners, attrs: impl IntoIterator<Item = NamedAttr<'a>>) -> Self {
        for a in attrs {
            self.push_attr(itn, a);
        }
        self
    }

    /// 可丢弃属性按名字排序（稳定）
    pub fn sort_attrs(&mut self, itn: &Interners) {
        self.attrs.sort_by(|a, b| itn.sym_str(a.0).cmp(itn.sym_str(b.0)));
    }

    #[inline]
    pub fn loc(mut self, l: Str<'a>) -> Self {
        self.loc = Some(l);
        self
    }
}
