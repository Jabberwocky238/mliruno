use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use smallvec::SmallVec;

use crate::{Attribute, BlockId, NamedAttr, RegionId, Str, Type, ValueId};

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
    /// 各结果的类型（与 `SsaCfg` 值表中的类型同步）；单结果的 op 不另外分配
    result_types: SmallVec<[Type<'a>; 1]>,
    /// 后继与 region：多数 op 都没有，有时才分配
    extra: Option<Box<Extra>>,
    /// 各分组的大小：operands、results、successors、regions 四类依次平铺（每类几组见 `groups`）
    sizes: SmallVec<[u32; 6]>,
    /// 四类各有几组
    groups: [u16; 4],
    /// properties（通用格式里的 `<{...}>`）
    props: Option<Attribute<'a>>,
    /// 可丢弃属性（通用格式里的 `{...}`）
    attrs: Vec<NamedAttr<'a>>,
    loc: Option<Str<'a>>,
    /// 注册表给的稠密编号（`Dialects` 中该 op 的下标），打印 / 读写时直接按它取实现；`None` 为尚未登记
    kind: Option<u32>,
}

/// [`Operation`] 中不常有的部分
#[derive(Debug, Clone, Default)]
struct Extra {
    successors: Ids<BlockId>,
    regions: Ids<RegionId>,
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
            && self.attrs == other.attrs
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

    /// 各结果的类型
    #[inline]
    pub fn result_types(&self) -> &[Type<'a>] {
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

    /// properties（通用格式里的 `<{...}>`）
    #[inline]
    pub fn props(&self) -> Option<&Attribute<'a>> {
        self.props.as_ref()
    }

    /// properties 中名为 `name` 的一项（properties 是字典时）
    pub fn prop(&self, name: &str) -> Option<&NamedAttr<'a>> {
        match &self.props {
            Some(Attribute::Dict(d)) => d.iter().find(|a| *a.name == *name),
            _ => None,
        }
    }

    #[inline]
    pub fn attrs(&self) -> &[NamedAttr<'a>] {
        &self.attrs
    }

    /// 属性 `name`：先找 properties，再找可丢弃属性；unit 属性得 `Attribute::Unit`
    #[inline]
    pub fn prop_or_attr(&self, name: &str) -> Option<Attribute<'a>> {
        let a = self.prop(name).or_else(|| self.attr(name))?;
        Some(a.value.clone().unwrap_or(Attribute::Unit))
    }

    /// 把 `n` 个值按各组个数（0：恰一个；1：零或一个；2：任意个）分成区间；多于一个可变组时按 `segments`
    /// （`operandSegmentSizes` 等）分；没有 `segments` 而可变组都是任意个时，各组平分剩下的值
    /// （MLIR 的 `SameVariadicOperandSize` / `SameVariadicResultSize`，如 `memref.extract_strided_metadata`）。
    /// 分不出时为 `None`。
    pub fn split_groups(n: usize, arities: &[u8], segments: Option<&Attribute<'_>>) -> Option<Vec<(usize, usize)>> {
        let variable = arities.iter().filter(|a| **a != 0).count();
        let sizes: Vec<usize> = if variable > 1 {
            match segments {
                Some(Attribute::DenseArray { values, .. }) => values.iter().map(|v| v.trim().parse().ok()).collect::<Option<Vec<usize>>>()?,
                Some(_) => return None,
                None if arities.iter().all(|a| *a != 1) => {
                    let rest = n.checked_sub(arities.len() - variable)?;
                    if rest % variable != 0 {
                        return None;
                    }
                    arities.iter().map(|a| if *a == 0 { 1 } else { rest / variable }).collect()
                }
                None => return None,
            }
        } else {
            let fixed = arities.iter().filter(|a| **a == 0).count();
            let rest = n.checked_sub(fixed)?;
            arities
                .iter()
                .map(|a| match a {
                    0 => Some(1),
                    1 if rest <= 1 => Some(rest),
                    1 => None,
                    _ => Some(rest),
                })
                .collect::<Option<Vec<usize>>>()?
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

    #[inline]
    pub fn attr(&self, name: &str) -> Option<&NamedAttr<'a>> {
        self.attrs.iter().find(|a| *a.name == *name)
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
    pub fn result_types_mut(&mut self) -> &mut SmallVec<[Type<'a>; 1]> {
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
        let tail: SmallVec<[u32; 6]> = self.sizes.drain(r.start..).skip(r.len()).collect();
        let before = self.sizes.len();
        self.sizes.extend(sizes);
        self.groups[part.slot()] = u16::try_from(self.sizes.len() - before).expect("分组太多");
        self.sizes.extend(tail);
    }

    #[inline]
    pub fn props_mut(&mut self) -> &mut Option<Attribute<'a>> {
        &mut self.props
    }

    #[inline]
    pub fn attrs_mut(&mut self) -> &mut Vec<NamedAttr<'a>> {
        &mut self.attrs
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

/// What an op is made with besides its struct (MLIR's `OperationState`): a group of each of its
/// operands, result types, successors and regions (how many), its discardable attributes and its
/// location
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OperationState<'a> {
    pub operands: Vec<Vec<ValueId>>,
    pub results: Vec<Vec<Type<'a>>>,
    pub successors: Vec<Vec<BlockId>>,
    pub regions: Vec<u32>,
    /// properties（通用格式里的 `<{...}>`）
    pub props: Option<Attribute<'a>>,
    pub attrs: Vec<NamedAttr<'a>>,
    pub loc: Option<Str<'a>>,
    /// 注册表给的稠密编号（见 [`Operation::kind`]）
    pub kind: Option<u32>,
}

impl<'a> OperationState<'a> {
    /// A group of one operand
    #[inline]
    pub fn operand(mut self, v: ValueId) -> Self {
        self.operands.push(vec![v]);
        self
    }

    /// A group of operands (an optional or variadic one)
    #[inline]
    pub fn operands(mut self, vs: impl IntoIterator<Item = ValueId>) -> Self {
        self.operands.push(vs.into_iter().collect());
        self
    }

    /// A group of one result
    #[inline]
    pub fn result(mut self, t: Type<'a>) -> Self {
        self.results.push(vec![t]);
        self
    }

    #[inline]
    pub fn results(mut self, ts: impl IntoIterator<Item = Type<'a>>) -> Self {
        self.results.push(ts.into_iter().collect());
        self
    }

    #[inline]
    pub fn successor(mut self, b: BlockId) -> Self {
        self.successors.push(vec![b]);
        self
    }

    #[inline]
    pub fn successors(mut self, bs: impl IntoIterator<Item = BlockId>) -> Self {
        self.successors.push(bs.into_iter().collect());
        self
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
    pub fn attr(mut self, a: NamedAttr<'a>) -> Self {
        self.attrs.push(a);
        self
    }

    #[inline]
    pub fn loc(mut self, l: Str<'a>) -> Self {
        self.loc = Some(l);
        self
    }
}
