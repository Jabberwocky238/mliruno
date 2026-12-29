//! op：无类型的原始状态 [`Operation`]、建 op 用的 [`OperationState`]、结构化的 op [`Op`]。

use alloc::boxed::Box;
use alloc::vec::Vec;

use smallvec::SmallVec;

use crate::{Attr, AttrData, BlockId, Interners, RegionId, Slot, SlotArity, Sym, TraitNameType, Ty, ValueId};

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
/// 结构化的 op 结构体经 [`Op::from_op`] 从它取出。
///
/// operand / result / successor / region 各自平铺存放，分组大小另存（`sizes`）。
/// 改动这些 id 要经 `SsaCfg`，才能维持 use-def。
#[derive(Debug, Clone, Default)]
pub struct Operation {
    /// 完整 op 名（`dialect.op`）
    name: Sym,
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
    loc: Option<Sym>,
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
impl PartialEq for Operation {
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

impl Operation {
    #[inline]
    pub fn new(name: Sym) -> Self {
        Self { name, ..Self::default() }
    }

    /// 完整 op 名（`dialect.op`）。
    #[inline]
    pub fn name(&self) -> Sym {
        self.name
    }

    /// 方言前缀（第一个 `.` 之前）。
    #[inline]
    pub fn dialect<'s>(&self, itn: &'s Interners) -> &'s str {
        let name = itn.sym_str(self.name);
        name.split_once('.').map_or(name, |(d, _)| d)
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
        itn.kind_slots(self.kind?)?.prop_names().iter().position(|&n| itn.sym_str(n) == name)
    }

    /// properties 里名为 `name` 的属性。热路径别按名字读，按槽位序号（[`Self::prop_at`]）读
    pub fn prop(&self, itn: &Interners, name: &str) -> Option<Attr> {
        self.prop_at(self.prop_index(itn, name)?)
    }

    /// properties 的各项（名字、值），按槽位次序，缺席的不给
    pub fn prop_list<'s>(&'s self, itn: &'s Interners) -> impl Iterator<Item = (&'s str, Attr)> + 's {
        let names = self.kind.and_then(|k| itn.kind_slots(k));
        names.into_iter().flat_map(|k| k.prop_names()).zip(&self.props).filter_map(|(&n, v)| Some((itn.sym_str(n), (*v)?)))
    }

    /// 可丢弃属性的各项（名字、值），按写入次序
    pub fn attr_list<'s>(&'s self, itn: &'s Interners) -> impl Iterator<Item = (&'s str, Attr)> + 's {
        self.attrs().iter().map(|&(n, v)| (itn.sym_str(n), v))
    }

    /// 可丢弃属性里名为 `name` 的
    pub fn attr(&self, itn: &Interners, name: &str) -> Option<Attr> {
        // 一个 op 只有几个，比名字比先查名字的编号快（那要算散列、探表）
        self.attr_list(itn).find(|(n, _)| *n == name).map(|(_, a)| a)
    }

    /// 有没有名为 `name` 的可丢弃属性
    pub fn has_attr(&self, itn: &Interners, name: &str) -> bool {
        self.attr(itn, name).is_some()
    }

    /// 属性 `name`：先找 properties，再找可丢弃属性
    #[inline]
    pub fn prop_or_attr(&self, itn: &Interners, name: &str) -> Option<Attr> {
        self.prop(itn, name).or_else(|| self.attr(itn, name))
    }

    /// 整数可丢弃属性 `name` 的值（放得进 `i64` 时）
    #[inline]
    pub fn int_attr(&self, itn: &Interners, name: &str) -> Option<i64> {
        itn.attr_data(self.attr(itn, name)?).as_i64()
    }

    /// properties 与可丢弃属性都相同（CSE、去重函数等比较 op 时用）
    pub fn same_attrs(&self, o: &Self) -> bool {
        self.props == o.props && self.attrs() == o.attrs()
    }

    /// 可丢弃属性（名字与值的句柄），按写入次序
    #[inline]
    pub fn attrs(&self) -> &[(Sym, Attr)] {
        self.extra.as_deref().map_or(&[], |e| &e.attrs)
    }

    /// 把 `n` 个值按各组个数（[`SlotArity`]）分成区间；多于一个可变组时按 `segments`
    /// （`operandSegmentSizes` 等）分；没有 `segments` 而可变组都是任意个时，各组平分剩下的值
    /// （MLIR 的 `SameVariadicOperandSize` / `SameVariadicResultSize`，如 `memref.extract_strided_metadata`）。
    /// 分不出时为 `None`。
    pub fn split_groups(n: usize, arities: &[SlotArity], segments: Option<&AttrData>) -> Option<SmallVec<[(usize, usize); 8]>> {
        let variable = arities.iter().filter(|a| **a != SlotArity::One).count();
        // 组数不多：放在栈上，不分配
        let sizes: SmallVec<[usize; 8]> = if variable > 1 {
            match segments {
                Some(AttrData::DenseArray { values, .. }) => values.iter().map(|&v| usize::try_from(v).ok()).collect::<Option<SmallVec<[usize; 8]>>>()?,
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
    /// （`operandSegmentSizes` 等）分。给 `#[mlir::op]` 生成的 `from_op` 用。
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
        Self::split_groups(n, &arities, self.prop_or_attr(itn, segments).map(|a| itn.attr_data(a)))
    }

    /// 位置（驻留的写法）
    #[inline]
    pub fn loc(&self) -> Option<Sym> {
        self.loc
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

    /// 追加可丢弃属性（不查重名）
    #[inline]
    pub fn push_attr(&mut self, name: Sym, value: Attr) {
        self.attrs_mut().push((name, value));
    }

    /// 去掉同名的，再追加在末尾
    pub fn set_attr(&mut self, name: Sym, value: Attr) {
        self.remove_attr(name);
        self.push_attr(name, value);
    }

    /// 去掉同名的，再按名字有序插入（插在第一个名字比它大的之前）
    pub fn set_attr_sorted(&mut self, itn: &Interners, name: Sym, value: Attr) {
        self.remove_attr(name);
        self.insert_attr_sorted(itn, name, value);
    }

    /// 没有同名的才按名字有序插入；有就不动
    pub fn insert_attr_sorted(&mut self, itn: &Interners, name: Sym, value: Attr) {
        if self.attrs().iter().any(|a| a.0 == name) {
            return;
        }
        let text = itn.sym_str(name);
        let at = self.attrs().iter().position(|x| itn.sym_str(x.0) > text).unwrap_or(self.attrs().len());
        self.attrs_mut().insert(at, (name, value));
    }

    /// 去掉名为 `name` 的可丢弃属性
    #[inline]
    pub fn remove_attr(&mut self, name: Sym) {
        self.retain_attrs(|n, _| n != name);
    }

    /// 只留 `keep(名字, 值)` 为真的可丢弃属性，次序不变
    pub fn retain_attrs(&mut self, mut keep: impl FnMut(Sym, Attr) -> bool) {
        if let Some(e) = &mut self.extra {
            e.attrs.retain(|a| keep(a.0, a.1));
        }
    }

    #[inline]
    pub fn set_loc(&mut self, loc: Option<Sym>) {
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

/// 建 op 用的数据（MLIR 的 `OperationState`）：operand、结果类型、后继（各自首尾相接，另存每组个数）、每组几个 region、
/// properties、可丢弃属性与位置。还没有结果与 region 的 id，那是建出来以后才有的。
///
/// 扁平存放（同 [`Operation`]）：建 op 时直接搬进去，不为每组另分配。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OperationState {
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
    /// 产生它的 op 结构体的槽位表与分段属性（`#[mlir::op]` 生成的 `state` 填）：[`Self::named`] 据此给 properties 配名字
    pub slots: Option<(&'static [Slot], [bool; 2])>,
    pub loc: Option<Sym>,
    /// 注册表给的稠密编号（见 [`Operation::kind`]）
    pub kind: Option<u32>,
}

impl OperationState {
    /// 一组，恰一个 operand
    #[inline]
    pub fn operand(mut self, v: ValueId) -> Self {
        self.operands.push(v);
        self.operand_groups.push(1);
        self
    }

    /// 一组 operand（可缺或任意个）
    #[inline]
    pub fn operands(mut self, vs: impl IntoIterator<Item = ValueId>) -> Self {
        let n = self.operands.len();
        self.operands.extend(vs);
        self.operand_groups.push((self.operands.len() - n) as u32);
        self
    }

    /// 一组，恰一个结果
    #[inline]
    pub fn result(mut self, t: Ty) -> Self {
        self.results.push(t);
        self.result_groups.push(1);
        self
    }

    /// 一组结果（可缺或任意个）
    #[inline]
    pub fn results(mut self, ts: impl IntoIterator<Item = Ty>) -> Self {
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

    /// 一组，恰一个空 region
    #[inline]
    pub fn region(mut self) -> Self {
        self.regions.push(1);
        self
    }

    /// 一组，`n` 个空 region
    #[inline]
    pub fn regions(mut self, n: u32) -> Self {
        self.regions.push(n);
        self
    }

    /// 按槽位次序追加下一个 property 的值（`None`：缺席）
    #[inline]
    pub fn prop(mut self, a: Option<Attr>) -> Self {
        self.props.push(a);
        self
    }

    /// 追加可丢弃属性
    #[inline]
    pub fn attr(mut self, name: Sym, value: Attr) -> Self {
        self.attrs.push((name, value));
        self
    }

    /// properties（按槽位次序，缺席的不给）与可丢弃属性，都带名字：custom 形式打印属性字典用。
    /// 不知道槽位表时（不是宏生成的 `state`）只有可丢弃属性
    pub fn named<'s>(&'s self, itn: &'s Interners) -> impl Iterator<Item = (&'s str, Attr)> + 's {
        let names = self.slots.into_iter().flat_map(|(slots, segs)| Slot::prop_names(slots, segs));
        let props = names.zip(&self.props).filter_map(|(n, v)| Some((n, (*v)?)));
        props.chain(self.attrs.iter().map(|&(n, a)| (itn.sym_str(n), a)))
    }

    /// 可丢弃属性按名字排序（稳定）
    pub fn sort_attrs(&mut self, itn: &Interners) {
        self.attrs.sort_by_key(|a| itn.sym_str(a.0));
    }

    #[inline]
    pub fn loc(mut self, l: Sym) -> Self {
        self.loc = Some(l);
        self
    }
}

/// 结构化的 op：一个 `#[derive(Default)]`、字段 `pub` 的结构体，与无类型的 [`Operation`] 互转。
pub trait Op: Default {
    /// op 名，不含方言前缀（`arith.addi` 的 `addi`）。
    const NAME: &str;
    /// 所属方言的命名空间（`arith.addi` 的 `arith`）。
    const DIALECT: &str;
    /// region 是否与外部隔离（MLIR 的 `IsolatedFromAbove`）：custom 形式打印时值编号在此重新开始。
    const ISOLATED_FROM_ABOVE: bool = false;
    /// region 内 op 的默认方言（MLIR 的 `getDefaultDialect`）：其中的 op 可省略这一前缀。
    const DEFAULT_DIALECT: &str = "";
    /// op 的 trait 名（[`Traits`](crate::Traits) 的常量）；[`Context`](crate::Context) 按它们建位图。
    const TRAITS: &[&TraitNameType] = &[];
    /// 槽位表：每个字段一项，按字段次序（[`Slot`]）。`#[mlir::op]` 生成；手写的 op 可以不给。
    const SLOTS: &[Slot] = &[];
    /// 有没有 operand / 结果分段属性（`operandSegmentSizes` / `resultSegmentSizes`）：有的话存在 properties 的末尾
    /// （见 [`Slot::prop_names`]）。`#[mlir::op]` 按可变组个数与 `SameVariadic*` 算
    const SEGMENTS: [bool; 2] = [false, false];
    /// 字节码里的指令编号（宏参数 `opcode = N`）：按编号编码的方言（CalVX 的 `.cvxo`）用；没有为 `None`。
    const OPCODE: Option<u32> = None;

    /// 从无类型的 `op` 取出；不是本 op 或分组不合为 `None`
    fn from_op(op: &Operation, itn: &Interners) -> Option<Self>;

    /// 建成 op 所需的各分组、properties 与属性，与 [`from_op`](Op::from_op) 成对
    fn state(&self, itn: &Interners) -> OperationState;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 可丢弃属性：同名顶替、按名字插入、有同名的不插、去掉
    #[test]
    fn discardable_attrs() {
        let itn = Interners::default();
        let int = |v| itn.attr(AttrData::int(v, None));
        let [a, b, c] = ["a", "b", "c"].map(|n| itn.sym(n));
        let mut op = Operation::new(itn.sym("t.op"));
        assert_eq!(op.dialect(&itn), "t");
        op.push_attr(c, int(3));
        op.insert_attr_sorted(&itn, a, int(1));
        op.insert_attr_sorted(&itn, a, int(9));
        op.set_attr_sorted(&itn, b, int(2));
        assert!(op.attr_list(&itn).eq([("a", int(1)), ("b", int(2)), ("c", int(3))]));
        op.set_attr(a, Attr::UNIT);
        assert_eq!(op.attrs().last(), Some(&(a, Attr::UNIT)));
        op.remove_attr(b);
        assert_eq!((op.has_attr(&itn, "b"), op.int_attr(&itn, "c"), op.int_attr(&itn, "a")), (false, Some(3), None));
    }

    /// property 按 `kind` 的槽位表找名字；没登记的编号、缺席的、没有的名字都为 `None`
    #[test]
    fn props_by_name() {
        const SLOTS: &[Slot] = &[Slot::prop("value"), Slot::prop("flags")];
        let itn = Interners::default();
        itn.declare_slots(4, SLOTS, [false, false]);
        let mut op = Operation::new(itn.sym("t.op"));
        op.props_mut().extend([Some(Attr::UNIT), None]);
        assert_eq!(op.prop(&itn, "value"), None);
        op.set_kind(Some(4));
        assert_eq!((op.prop(&itn, "value"), op.prop(&itn, "flags"), op.prop(&itn, "x")), (Some(Attr::UNIT), None, None));
        assert!(op.prop_list(&itn).eq([("value", Attr::UNIT)]));
        let state = OperationState { slots: Some((SLOTS, [false, false])), ..Default::default() }.prop(Some(Attr::UNIT)).prop(None).attr(itn.sym("z"), Attr::UNIT);
        assert!(state.named(&itn).eq([("value", Attr::UNIT), ("z", Attr::UNIT)]));
    }

    /// 分组：一个可变组吃剩下的；多个可变组要分段属性，对不上总数的分不出
    #[test]
    fn groups_from_segments() {
        use SlotArity::{One, Optional, Variadic};
        let split = |n, a: &[SlotArity], s: Option<&[i64]>| {
            let seg = s.map(|v| AttrData::DenseArray { elem: Ty::I32, values: Box::from(v) });
            Operation::split_groups(n, a, seg.as_ref()).map(|g| g.to_vec())
        };
        assert_eq!(split(4, &[One, Variadic], None), Some(alloc::vec![(0, 1), (1, 4)]));
        assert_eq!(split(3, &[One, Optional], None), None);
        assert_eq!(split(3, &[Optional, Variadic], Some(&[0, 3])), Some(alloc::vec![(0, 0), (0, 3)]));
        assert_eq!(split(3, &[Optional, Variadic], Some(&[1, 3])), None);
        assert_eq!(split(3, &[Optional, Variadic], None), None);
        assert_eq!(split(4, &[Variadic, Variadic], None), Some(alloc::vec![(0, 2), (2, 4)]));
        assert_eq!(split(3, &[Variadic, Variadic], None), None);
    }
}
