//! op：无类型的原始状态 [`Operation`]（建 op 也用它）、结构化的 op [`Op`]。

use alloc::boxed::Box;
use alloc::vec::Vec;

use smallvec::SmallVec;

use crate::{Attr, AttrData, BlockId, Context, RegionId, Slot, SlotArity, Sym, TraitNameType, Ty, ValueId};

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

/// op 的原始状态：没有类型可言。`ControlFlowGraph` 中存放的就是它，建 op 时交上去的也是它（`with_*` 各方法）；
/// 结构化的 op 结构体经 [`Op::from_op`] / [`Op::to_op`] 与它互转。
///
/// operand / result / successor / region 各自平铺存放，分组大小另存（`sizes`）。
/// 改动这些 id 要经 `ControlFlowGraph` / `StaticSingleAssignment`，才能维持边与 use-def。
#[derive(Debug, Clone, Default)]
pub struct Operation {
    /// 完整 op 名（`dialect.op`）
    name: Sym,
    operands: Ids<ValueId>,
    results: Ids<ValueId>,
    /// 各结果的类型（驻留句柄，`StaticSingleAssignment` 也从这里读）；单结果的 op 不另外分配
    result_types: SmallVec<[Ty; 1]>,
    /// 后继、region 与可丢弃属性：多数 op 都没有，有时才分配
    extra: Option<Box<Extra>>,
    /// 各分组的大小：operands、results、successors、regions 四类依次平铺（每类几组见 `groups`）
    sizes: SmallVec<[u32; 4]>,
    /// 四类各有几组
    groups: [u16; 4],
    /// properties 的值（通用格式里的 `<{...}>`），按槽位次序、缺席为 `None`，不存名字：名字按 `kind` 从驻留表登记的
    /// 槽位表取（[`Context::prop_names`]）；有分段属性的 op 末尾还有它们（[`Slot::prop_names`]）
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
    pub fn dialect<'s>(&self, ctx: &'s Context) -> &'s str {
        let name = ctx.sym_str(self.name);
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

    /// 各结果的类型（驻留句柄；结构见 `Context`）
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

    /// 名为 `name` 的 property 的序号（名字按 `kind` 从 `ctx` 取）
    pub fn prop_index(&self, ctx: &Context, name: &str) -> Option<usize> {
        ctx.prop_names(self.kind?)?.iter().position(|&n| ctx.sym_str(n) == name)
    }

    /// properties 里名为 `name` 的属性。热路径别按名字读，按槽位序号（[`Self::prop_at`]）读
    pub fn prop(&self, ctx: &Context, name: &str) -> Option<Attr> {
        self.prop_at(self.prop_index(ctx, name)?)
    }

    /// properties 的各项（名字、值），按槽位次序，缺席的不给
    pub fn prop_list<'s>(&'s self, ctx: &'s Context) -> impl Iterator<Item = (&'s str, Attr)> + 's {
        let names = self.kind.and_then(|k| ctx.prop_names(k));
        names.into_iter().flatten().zip(&self.props).filter_map(|(&n, v)| Some((ctx.sym_str(n), (*v)?)))
    }

    /// 可丢弃属性的各项（名字、值），按写入次序
    pub fn attr_list<'s>(&'s self, ctx: &'s Context) -> impl Iterator<Item = (&'s str, Attr)> + 's {
        self.attrs().iter().map(|&(n, v)| (ctx.sym_str(n), v))
    }

    /// properties（按槽位次序，缺席的不给）与可丢弃属性，都带名字：custom 形式打印属性字典用。名字取自 `T` 的槽位表，
    /// 不必已登记编号；`self` 须由 `T` 建出
    pub fn named<'s, T: Op>(&'s self, ctx: &'s Context) -> impl Iterator<Item = (&'s str, Attr)> + 's {
        let props = Slot::prop_names(T::SLOTS, T::SEGMENTS).zip(&self.props).filter_map(|(n, v)| Some((n, (*v)?)));
        props.chain(self.attr_list(ctx))
    }

    /// 可丢弃属性里名为 `name` 的
    pub fn attr(&self, ctx: &Context, name: &str) -> Option<Attr> {
        // 一个 op 只有几个，比名字比先查名字的编号快（那要算散列、探表）
        self.attr_list(ctx).find(|(n, _)| *n == name).map(|(_, a)| a)
    }

    /// 有没有名为 `name` 的可丢弃属性
    pub fn has_attr(&self, ctx: &Context, name: &str) -> bool {
        self.attr(ctx, name).is_some()
    }

    /// 属性 `name`：先找 properties，再找可丢弃属性
    #[inline]
    pub fn prop_or_attr(&self, ctx: &Context, name: &str) -> Option<Attr> {
        self.prop(ctx, name).or_else(|| self.attr(ctx, name))
    }

    /// 整数可丢弃属性 `name` 的值（放得进 `i64` 时）
    #[inline]
    pub fn int_attr(&self, ctx: &Context, name: &str) -> Option<i64> {
        ctx.attr_data(self.attr(ctx, name)?).as_i64()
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
        let one = arities.iter().filter(|a| **a == SlotArity::One).count();
        let variable = arities.len() - one;
        // 组数不多：放在栈上，不分配
        let sizes: SmallVec<[usize; 8]> = match segments {
            Some(AttrData::DenseArray { values, .. }) if variable > 1 => values.iter().map(|&v| usize::try_from(v).ok()).collect::<Option<_>>()?,
            Some(_) if variable > 1 => return None,
            _ => {
                let (rest, optional) = (n.checked_sub(one)?, arities.contains(&SlotArity::Optional));
                if variable > 1 && (optional || rest % variable != 0) || optional && rest > 1 {
                    return None;
                }
                arities.iter().map(|a| if *a == SlotArity::One { 1 } else { rest / variable }).collect()
            }
        };
        (sizes.len() == arities.len() && sizes.iter().sum::<usize>() == n).then(|| Self::ranges(sizes))
    }

    /// 各组依次平铺时的区间
    fn ranges(sizes: impl IntoIterator<Item = usize>) -> SmallVec<[(usize, usize); 8]> {
        let mut end = 0;
        let mut range = |k| {
            end += k;
            (end - k, end)
        };
        sizes.into_iter().map(&mut range).collect()
    }

    /// `part` 按槽位表 `slots`（[`Op::SLOTS`](crate::Op::SLOTS)）里这一部分各组的个数（同 [`split_groups`](Self::split_groups)）
    /// 分成区间：自带的分组个数对得上时用它（读汇编 / 机器码后补进的分组只更新它），否则按分段属性 `segments`
    /// （`operandSegmentSizes` 等）分。给 `#[mlir::op]` 生成的 `from_op` 用。
    pub fn groups(&self, ctx: &Context, part: Part, slots: &[Slot], segments: &str) -> Option<SmallVec<[(usize, usize); 8]>> {
        let arities: SmallVec<[SlotArity; 8]> = slots.iter().filter(|s| s.part == Some(part)).map(|s| s.arity).collect();
        let sizes = self.group_sizes(part);
        if sizes.len() == arities.len() {
            return Some(Self::ranges(sizes.iter().map(|&k| k as usize)));
        }
        let n = match part {
            Part::Operands => self.operands().len(),
            Part::Results => self.result_types().len(),
            Part::Successors => self.successors().len(),
            Part::Regions => self.regions().len(),
        };
        Self::split_groups(n, &arities, self.prop_or_attr(ctx, segments).map(|a| ctx.attr_data(a)))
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
    pub(crate) fn group_range(&self, part: Part, g: usize) -> core::ops::Range<usize> {
        let sizes = self.group_sizes(part);
        let start = sizes[..g].iter().sum::<u32>() as usize;
        start..start + sizes[g] as usize
    }

    #[inline]
    pub fn operand_group(&self, g: usize) -> &[ValueId] {
        &self.operands[self.group_range(Part::Operands, g)]
    }

    /// 第 `g` 组结果的类型（还没有结果 id 时也能取）
    #[inline]
    pub fn result_type_group(&self, g: usize) -> &[Ty] {
        &self.result_types[self.group_range(Part::Results, g)]
    }

    #[inline]
    pub fn successor_group(&self, g: usize) -> &[BlockId] {
        &self.successors()[self.group_range(Part::Successors, g)]
    }

    // ---- 底层改动：只给 ControlFlowGraph 与 StaticSingleAssignment 用，它们负责同步 ----

    #[inline]
    pub fn operands_mut(&mut self) -> &mut Ids<ValueId> {
        &mut self.operands
    }

    #[inline]
    pub(crate) fn results_mut(&mut self) -> &mut Ids<ValueId> {
        &mut self.results
    }

    #[inline]
    pub fn result_types_mut(&mut self) -> &mut SmallVec<[Ty; 1]> {
        &mut self.result_types
    }

    #[inline]
    pub(crate) fn successors_mut(&mut self) -> &mut Ids<BlockId> {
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
    pub fn set_attr_sorted(&mut self, ctx: &Context, name: Sym, value: Attr) {
        self.remove_attr(name);
        self.insert_attr_sorted(ctx, name, value);
    }

    /// 没有同名的才按名字有序插入；有就不动
    pub fn insert_attr_sorted(&mut self, ctx: &Context, name: Sym, value: Attr) {
        if self.attrs().iter().any(|a| a.0 == name) {
            return;
        }
        let text = ctx.sym_str(name);
        let at = self.attrs().iter().position(|x| ctx.sym_str(x.0) > text).unwrap_or(self.attrs().len());
        self.attrs_mut().insert(at, (name, value));
    }

    /// 可丢弃属性按名字排序（稳定）
    pub fn sort_attrs(&mut self, ctx: &Context) {
        if let Some(e) = &mut self.extra {
            e.attrs.sort_by_key(|a| ctx.sym_str(a.0));
        }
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

/// 建 op：先 [`Operation::new`]，再逐组追加。各方法按 op 结构体的字段次序调，同一类的组依次相接。
///
/// 这时还没有结果与 region 的 id：[`results`](Operation::results)、[`regions`](Operation::regions) 为空，只有结果类型与各组个数，
/// 放进 `ControlFlowGraph` 时才分配。
impl Operation {
    /// `part` 末尾添一组，有 `n` 个
    fn push_group(&mut self, part: Part, n: usize) {
        let end = self.span(part).end;
        self.sizes.insert(end, u32::try_from(n).expect("一组太大"));
        let count = &mut self.groups[part.slot()];
        *count = count.checked_add(1).expect("分组太多");
    }

    /// 一组，恰一个 operand
    #[inline]
    pub fn with_operand(self, v: ValueId) -> Self {
        self.with_operands([v])
    }

    /// 一组 operand（可缺或任意个）
    #[inline]
    pub fn with_operands(mut self, vs: impl IntoIterator<Item = ValueId>) -> Self {
        let n = self.operands.len();
        self.operands.extend(vs);
        self.push_group(Part::Operands, self.operands.len() - n);
        self
    }

    /// 一组，恰一个结果
    #[inline]
    pub fn with_result(self, t: Ty) -> Self {
        self.with_results([t])
    }

    /// 一组结果（可缺或任意个）
    #[inline]
    pub fn with_results(mut self, ts: impl IntoIterator<Item = Ty>) -> Self {
        let n = self.result_types.len();
        self.result_types.extend(ts);
        self.push_group(Part::Results, self.result_types.len() - n);
        self
    }

    /// 一组，恰一个后继
    #[inline]
    pub fn with_successor(self, b: BlockId) -> Self {
        self.with_successors([b])
    }

    /// 一组后继（可缺或任意个）；为空时不分配 `extra`
    #[inline]
    pub fn with_successors(mut self, bs: impl IntoIterator<Item = BlockId>) -> Self {
        let n = self.successors().len();
        let mut bs = bs.into_iter().peekable();
        if bs.peek().is_some() {
            self.successors_mut().extend(bs);
        }
        self.push_group(Part::Successors, self.successors().len() - n);
        self
    }

    /// 一组，恰一个空 region
    #[inline]
    pub fn with_region(self) -> Self {
        self.with_regions(1)
    }

    /// 一组，`n` 个空 region
    #[inline]
    pub fn with_regions(mut self, n: usize) -> Self {
        self.push_group(Part::Regions, n);
        self
    }

    /// 按槽位次序追加下一个 property 的值（`None`：缺席）
    #[inline]
    pub fn with_prop(mut self, a: Option<Attr>) -> Self {
        self.props.push(a);
        self
    }

    /// 追加可丢弃属性
    #[inline]
    pub fn with_attr(mut self, name: Sym, value: Attr) -> Self {
        self.push_attr(name, value);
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
    fn from_op(op: &Operation, ctx: &Context) -> Option<Self>;

    /// 建成无类型的 op：名字、各分组、properties 与属性（结果与 region 还没有 id），与 [`from_op`](Op::from_op) 成对
    fn to_op(&self, ctx: &Context) -> Operation;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 可丢弃属性：同名顶替、按名字插入、有同名的不插、去掉
    #[test]
    fn discardable_attrs() {
        let ctx = Context::default();
        let int = |v| ctx.attr(AttrData::int(v, None));
        let [a, b, c] = ["a", "b", "c"].map(|n| ctx.sym(n));
        let mut op = Operation::new(ctx.sym("t.op"));
        assert_eq!(op.dialect(&ctx), "t");
        op.push_attr(c, int(3));
        op.insert_attr_sorted(&ctx, a, int(1));
        op.insert_attr_sorted(&ctx, a, int(9));
        op.set_attr_sorted(&ctx, b, int(2));
        assert!(op.attr_list(&ctx).eq([("a", int(1)), ("b", int(2)), ("c", int(3))]));
        op.set_attr(a, Attr::UNIT);
        assert_eq!(op.attrs().last(), Some(&(a, Attr::UNIT)));
        op.remove_attr(b);
        assert_eq!((op.has_attr(&ctx, "b"), op.int_attr(&ctx, "c"), op.int_attr(&ctx, "a")), (false, Some(3), None));
    }

    /// property 按 `kind` 的槽位表找名字；没登记的编号、缺席的、没有的名字都为 `None`
    #[test]
    fn props_by_name() {
        const SLOTS: &[Slot] = &[Slot::prop("value"), Slot::prop("flags")];
        let mut ctx = Context::default();
        ctx.declare_slots(4, SLOTS, [false, false]);
        let mut op = Operation::new(ctx.sym("t.op"));
        op.props_mut().extend([Some(Attr::UNIT), None]);
        assert_eq!(op.prop(&ctx, "value"), None);
        op.set_kind(Some(4));
        assert_eq!((op.prop(&ctx, "value"), op.prop(&ctx, "flags"), op.prop(&ctx, "x")), (Some(Attr::UNIT), None, None));
        assert!(op.prop_list(&ctx).eq([("value", Attr::UNIT)]));
    }

    /// `t.pair`：一个 operand、任意个 operand、一个结果，`value` 可缺
    #[derive(Debug, Default, PartialEq)]
    struct Pair {
        first: ValueId,
        rest: Vec<ValueId>,
        ty: Ty,
        value: Option<Attr>,
    }

    impl Op for Pair {
        const NAME: &str = "pair";
        const DIALECT: &str = "t";
        const SLOTS: &[Slot] = &[Slot::prop("value")];

        fn from_op(op: &Operation, ctx: &Context) -> Option<Self> {
            if ctx.sym_str(op.name()) != "t.pair" || op.group_sizes(Part::Operands).len() != 2 {
                return None;
            }
            let ([first], [ty]) = (op.operand_group(0), op.result_type_group(0)) else { return None };
            Some(Self { first: *first, rest: op.operand_group(1).to_vec(), ty: *ty, value: op.prop_at(0) })
        }

        fn to_op(&self, ctx: &Context) -> Operation {
            Operation::new(ctx.sym("t.pair")).with_operand(self.first).with_operands(self.rest.iter().copied()).with_result(self.ty).with_prop(self.value)
        }
    }

    /// 结构体与无类型的 op 互转成对；未登记编号也能带名字列出属性；别的 op、分组不合的读不出
    #[test]
    fn op_round_trips() {
        let ctx = Context::default();
        let v = |i| ValueId::at(0, i);
        let pair = Pair { first: v(0), rest: alloc::vec![v(1), v(2)], ty: Ty::I32, value: Some(Attr::UNIT) };
        let mut op = pair.to_op(&ctx);
        assert_eq!(Pair::from_op(&op, &ctx), Some(pair));
        assert!(op.results().is_empty(), "还没放进 IR，没有结果 id");
        op.push_attr(ctx.sym("z"), Attr::UNIT);
        op.push_attr(ctx.sym("a"), Attr::UNIT);
        op.sort_attrs(&ctx);
        assert!(op.named::<Pair>(&ctx).eq([("value", Attr::UNIT), ("a", Attr::UNIT), ("z", Attr::UNIT)]));
        assert_eq!(Pair::from_op(&Operation::new(ctx.sym("t.other")), &ctx), None);
        assert_eq!(Pair::from_op(&Operation::new(ctx.sym("t.pair")).with_operand(v(0)), &ctx), None);
    }

    /// 四类的组交错着追加，各类自己的分组不乱；空的后继组、region 组只记个数，不分配
    #[test]
    fn groups_added_in_any_order() {
        let (v, b) = (|i| ValueId::at(0, i), |i| BlockId::at(0, i));
        let op = Operation::default().with_regions(2).with_successor(b(0)).with_result(Ty::I1).with_operand(v(0)).with_results([Ty::I8, Ty::I16]).with_operands([]).with_successors([b(1), b(2)]);
        assert_eq!(op.group_sizes(Part::Operands), &[1, 0]);
        assert_eq!(op.group_sizes(Part::Results), &[1, 2]);
        assert_eq!(op.group_sizes(Part::Successors), &[1, 2]);
        assert_eq!(op.group_sizes(Part::Regions), &[2]);
        assert_eq!((op.result_type_group(1), op.successor_group(1), op.operand_group(1)), (&[Ty::I8, Ty::I16][..], &[b(1), b(2)][..], &[][..]));
        assert!(Operation::default().with_successors([]).with_region().extra.is_none());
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

    /// 各种分法与分不出的情形
    #[test]
    fn split_by_arity() {
        use SlotArity::{One, Optional, Variadic};
        let ctx = Context::default();
        let seg = |values: &[i64]| AttrData::DenseArray { elem: Ty::I32, values: values.into() };
        let split = |n, arities: &[SlotArity], segments: Option<&AttrData>| Operation::split_groups(n, arities, segments).map(|x| x.to_vec());
        assert_eq!(split(0, &[], None), Some(vec![]));
        assert_eq!(split(2, &[One, One], None), Some(vec![(0, 1), (1, 2)]));
        assert_eq!(split(4, &[One, Variadic, One], None), Some(vec![(0, 1), (1, 3), (3, 4)]));
        assert_eq!((split(1, &[One, Optional], None), split(2, &[One, Optional], None)), (Some(vec![(0, 1), (1, 1)]), Some(vec![(0, 1), (1, 2)])));
        // 都是任意个：平分剩下的
        assert_eq!(split(5, &[One, Variadic, Variadic], None), Some(vec![(0, 1), (1, 3), (3, 5)]));
        // 多于一个可变组才看分段属性
        assert_eq!(split(3, &[Optional, Variadic], Some(&seg(&[0, 3]))), Some(vec![(0, 0), (0, 3)]));
        assert_eq!(split(2, &[One, Variadic], Some(&seg(&[9, 9]))), Some(vec![(0, 1), (1, 2)]));
        for (n, arities, segments) in [
            (1, &[][..], None),
            (1, &[One, One], None),
            (3, &[One, Optional], None),
            (0, &[One, Variadic], None),
            (4, &[One, Variadic, Variadic], None),
            (1, &[Optional, Variadic], None),
            (3, &[Optional, Variadic], Some(seg(&[1, 1]))),
            (3, &[Optional, Variadic], Some(seg(&[3]))),
            (3, &[Optional, Variadic], Some(seg(&[-1, 4]))),
            (3, &[Optional, Variadic], Some(ctx.attr_data(Attr::UNIT).clone())),
        ] {
            assert_eq!(split(n, arities, segments.as_ref()), None, "{n} {arities:?} {segments:?}");
        }
    }
}
