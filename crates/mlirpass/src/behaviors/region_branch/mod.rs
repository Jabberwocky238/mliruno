//! 行为"region 分支"：带 region 的 op 里控制流在 op 与各 region 之间怎么走、带哪些值（MLIR 的
//! `RegionBranchOpInterface` 与 `RegionBranchTerminatorOpInterface`）。
//!
//! - 起点 [`Point`]：进入 op 时（`Parent`），或某个 region 里的终结符。
//! - 去向 [`Successor`]：第 i 个 region 的入口块，或回到 op 之后（`Parent`）。
//! - 去向的"后继输入"：入口块参数或 op 结果中的一段；起点传过去的"后继操作数"：op 或终结符操作数中的一段，
//!   与后继输入一一对应。不是后继输入的块参数 / 结果（如 `scf.for` 的归纳变量）语义由 op 自己定。
//!
//! 只有在 [`RegionBranchTable`] 登记了的 op、终结符才参与；查不到的按最坏情况，相关规则不做。

mod affine;
mod memref;
mod scf;

pub(crate) use self::scf::trip_count;

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::ops::Range;

use smallvec::{SmallVec, smallvec};

use super::{Entry, Table, Typed};
use mlircontext::{Attr, Op, OpId, ValueId};
use mlirformat::dialects;
use mlircontext::StaticSingleAssignment;

/// 区域间控制流的起点
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Point {
    /// 进入 op 时
    Parent,
    /// 某个 region 里的终结符
    Terminator(OpId)}

/// 区域间控制流的去向
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Successor {
    /// op 的第 i 个 region（的入口块）
    Region(usize),
    /// 回到 op 之后
    Parent}

/// 去向的列表（多数只有一两个，不另外分配）
pub(crate) type Successors = SmallVec<[Successor; 2]>;

/// 查询去向时可用的信息
pub struct BranchCx<'c, 'a> {
    ssa: &'c StaticSingleAssignment<'a>,
    konst: &'c dyn Fn(ValueId) -> Option<Attr>,
    operand_consts: bool}

impl<'c, 'a> BranchCx<'c, 'a> {
    /// `operand_consts`：可以按起点（op 或终结符）操作数的常量值缩小去向（MLIR 的 `getEntrySuccessorRegions` /
    /// 终结符的 `getSuccessorRegions(operands)`）；否则只能用 op 本身的性质（MLIR 的 `getSuccessorRegions`）
    /// `konst(v)`：`v` 的常量值
    pub(crate) fn new(ssa: &'c StaticSingleAssignment<'a>, konst: &'c dyn Fn(ValueId) -> Option<Attr>, operand_consts: bool) -> Self {
        Self { ssa, konst, operand_consts }
    }

    pub fn ssa(&self) -> &StaticSingleAssignment<'_> {
        self.ssa
    }

    /// `v` 由常量 op 定义时它的值（`m_Constant`；op 本身的性质，如静态迭代次数，可以随时用）
    pub fn constant(&self, v: ValueId) -> Option<Attr> {
        (self.konst)(v)
    }

    /// 起点的操作数 `v` 的常量值；只在可以按操作数缩小去向时有
    pub fn operand_constant(&self, v: ValueId) -> Option<Attr> {
        if self.operand_consts { (self.konst)(v) } else { None }
    }
}

/// 行为"region 分支"：按带 region 的 op 实现
pub trait RegionBranch<'a>: Op {
    /// 从 `from` 出发可能的去向（按 MLIR 中的顺序）
    fn successors(&self, cx: &BranchCx<'_, 'a>, op: OpId, from: Point) -> Successors;

    /// 进入 `to` 时 op 传过去的操作数（op 操作数中的位置）
    fn entry_operands(&self, _to: Successor) -> Range<usize> {
        0..0
    }

    /// `to` 的后继输入：入口块参数（`Region`）或 op 结果（`Parent`）中的位置。缺省：region 没有，回到 op 之后的是全部结果
    fn inputs(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, to: Successor) -> Range<usize> {
        match to {
            Successor::Region(_) => 0..0,
            Successor::Parent => 0..ssa.op(op).results().len(),
        }
    }

    /// op 每执行一次，每个 region 都至多执行一次（MLIR `getRegionInvocationBounds` 的上界都 ≤ 1）
    fn regions_at_most_once(&self) -> bool {
        false
    }

    /// 能否把 op 内联到外面（只有一条无环路径时）
    fn inlinable(&self) -> bool {
        true
    }

    /// 内联时，不是后继输入的块参数 / 结果 `v` 换成什么；不知道就不内联
    fn non_input_replacement(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId, _v: ValueId) -> Option<ValueId> {
        None
    }

    /// 后继操作数 → 它流向的后继输入（全部起点；按起点、去向的先后，MLIR 的 `getSuccessorOperandInputMapping`）；
    /// 终结符从 `table` 查，查不到的为 `None`
    fn operand_inputs(&self, table: &RegionBranchTable, cx: &BranchCx<'_, 'a>, op: OpId) -> Option<OperandInputs> {
        let ssa = cx.ssa;
        let mut out: OperandInputs = Vec::new();
        for from in table.points(ssa, op) {
            for to in self.successors(cx, op, from) {
                let (owner, range) = match from {
                    Point::Parent => (op, self.entry_operands(to)),
                    Point::Terminator(x) => (x, table.terminator_handler(ssa, x)?.successor_operands(ssa, x, to)?),
                };
                let r = self.inputs(ssa, op, to);
                let inputs: &[ValueId] = match to {
                    Successor::Region(i) => match ssa.region(*ssa.op(op).regions().get(i)?).blocks().first() {
                        Some(&b) => ssa.block(b).args().get(r)?,
                        None => &[],
                    },
                    Successor::Parent => ssa.op(op).results().get(r)?,
                };
                for (k, &input) in range.zip(inputs) {
                    match out.iter_mut().find(|e| e.0 == (owner, k)) {
                        Some(e) => e.1.push(input),
                        None => out.push(((owner, k), smallvec![input])),
                    }
                }
            }
        }
        Some(out)
    }
}

/// for 一类循环的后继输入：入口块除归纳变量（第 0 个）外的参数，或全部结果
fn loop_inputs(ssa: &StaticSingleAssignment<'_>, op: OpId, to: Successor) -> Range<usize> {
    match to {
        Successor::Region(_) => 1..ssa.op(op).regions().first().and_then(|&r| ssa.region(r).blocks().first()).map_or(1, |&b| ssa.block(b).args().len()),
        Successor::Parent => 0..ssa.op(op).results().len(),
    }
}

/// 行为"region 分支终结符"：按终结符实现
pub trait RegionTerminator<'a>: Op {
    /// 去 `to` 时传过去的操作数（终结符操作数中的位置）
    fn successor_operands(&self, to: Successor) -> Range<usize>;
}

pub trait OpHandler: Send + Sync {
    fn successors(&self, cx: &BranchCx<'_, '_>, op: OpId, from: Point) -> Option<Successors>;
    fn entry_operands(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, to: Successor) -> Option<Range<usize>>;
    fn inputs(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, to: Successor) -> Option<Range<usize>>;
    fn regions_at_most_once(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<bool>;
    /// 见 [`RegionBranchTable::operand_inputs`]；op 只转换成结构体一次
    fn operand_inputs(&self, table: &RegionBranchTable, cx: &BranchCx<'_, '_>, op: OpId) -> Option<OperandInputs>;
}

pub trait TerminatorHandler: Send + Sync {
    fn successor_operands(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, to: Successor) -> Option<Range<usize>>;
}

impl<T: for<'a> RegionBranch<'a>> OpHandler for Typed<T> {
    fn successors(&self, cx: &BranchCx<'_, '_>, op: OpId, from: Point) -> Option<Successors> {
        Some(cx.ssa.op(op).get::<T>()?.successors(cx, op, from))
    }

    fn entry_operands(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, to: Successor) -> Option<Range<usize>> {
        Some(ssa.op(op).get::<T>()?.entry_operands(to))
    }

    fn inputs(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, to: Successor) -> Option<Range<usize>> {
        Some(ssa.op(op).get::<T>()?.inputs(ssa, op, to))
    }
    fn regions_at_most_once(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<bool> {
        Some(ssa.op(op).get::<T>()?.regions_at_most_once())
    }

    fn operand_inputs(&self, table: &RegionBranchTable, cx: &BranchCx<'_, '_>, op: OpId) -> Option<OperandInputs> {
        cx.ssa.op(op).get::<T>()?.operand_inputs(table, cx, op)
    }
}

impl<T: for<'a> RegionTerminator<'a>> TerminatorHandler for Typed<T> {
    fn successor_operands(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, to: Successor) -> Option<Range<usize>> {
        Some(ssa.op(op).get::<T>()?.successor_operands(to))
    }
}

/// 后继操作数：（所属 op，操作数位置）
pub(crate) type Operand = (OpId, usize);

/// 后继操作数 → 它流向的后继输入（多数只流向一两个，不另外分配）
pub(crate) type OperandInputs = Vec<(Operand, SmallVec<[ValueId; 2]>)>;

/// 后继输入 → 流向它的后继操作数（多数只有一两个，不另外分配）
pub(crate) type InputOperands = Vec<(ValueId, SmallVec<[Operand; 2]>)>;

/// "region 分支"的注册表：完整 op 名 → 实现（op 与终结符各一张）。由用到它的 pass 保存
impl<T: for<'a> RegionBranch<'a> + 'static> Entry<T> for dyn OpHandler {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

impl<T: for<'a> RegionTerminator<'a> + 'static> Entry<T> for dyn TerminatorHandler {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

#[derive(Default)]
pub struct RegionBranchTable {
    ops: Table<dyn OpHandler>,
    terminators: Table<dyn TerminatorHandler>}

impl RegionBranchTable {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记了上游方言全部实现的表
    pub fn upstream() -> Self {
        let mut t = Self::new();
        t.add_op::<dialects::affine::ForOp>().add_op::<dialects::affine::IfOp>();
        t.add_terminator::<dialects::affine::YieldOp>();
        t.add_op::<dialects::scf::For>()
            .add_op::<dialects::scf::If>()
            .add_op::<dialects::scf::While>()
            .add_op::<dialects::scf::ExecuteRegion>()
            .add_op::<dialects::scf::IndexSwitch>();
        t.add_terminator::<dialects::scf::YieldOp>().add_terminator::<dialects::scf::ConditionOp>();
        t.add_op::<dialects::memref::AllocaScopeOp>().add_terminator::<dialects::memref::AllocaScopeReturnOp>();
        t
    }

    /// 登记带 region 的 op `T`（同名的旧登记被替换）
    pub fn add_op<T: for<'a> RegionBranch<'a> + 'static>(&mut self) -> &mut Self {
        self.ops.add::<T>();
        self
    }

    /// 登记终结符 `T`（同名的旧登记被替换）
    pub fn add_terminator<T: for<'a> RegionTerminator<'a> + 'static>(&mut self) -> &mut Self {
        self.terminators.add::<T>();
        self
    }

    fn op_handler(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<&dyn OpHandler> {
        self.ops.handler(ssa, op)
    }

    fn terminator_handler(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<&dyn TerminatorHandler> {
        self.terminators.handler(ssa, op)
    }

    /// 从 `from` 出发的去向
    pub(crate) fn successors(&self, cx: &BranchCx<'_, '_>, op: OpId, from: Point) -> Option<Successors> {
        self.op_handler(cx.ssa, op)?.successors(cx, op, from)
    }

    /// op 每执行一次，每个 region 都至多执行一次；没登记的为 `false`
    pub(crate) fn regions_at_most_once(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        self.op_handler(ssa, op).and_then(|h| h.regions_at_most_once(ssa, op)) == Some(true)
    }

    /// `to` 的后继输入的位置
    pub(crate) fn input_range(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, to: Successor) -> Option<Range<usize>> {
        self.op_handler(ssa, op)?.inputs(ssa, op, to)
    }

    /// 从 `from` 去 `to` 时传过去的操作数（所属 op 与位置）
    pub(crate) fn successor_operands(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, from: Point, to: Successor) -> Option<(OpId, Range<usize>)> {
        match from {
            Point::Parent => Some((op, self.op_handler(ssa, op)?.entry_operands(ssa, op, to)?)),
            Point::Terminator(t) => Some((t, self.terminator_handler(ssa, t)?.successor_operands(ssa, t, to)?))}
    }

    /// `t` 是登记了的终结符
    pub(crate) fn is_terminator(&self, ssa: &StaticSingleAssignment<'_>, t: OpId) -> bool {
        self.terminator_handler(ssa, t).is_some()
    }

    /// `op` 登记了 region 分支（上游 `RegionBranchOpInterface`；规则拿着已转换好的结构体时，用它确认 op 参与 region 分支）
    pub(crate) fn is_branch_op(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        self.op_handler(ssa, op).is_some()
    }

    /// `op` 的第 `from` 个 region 经各终结符的去向能走到第 `to` 个（上游 `isRegionReachable`）
    pub(crate) fn region_reaches(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, from: usize, to: usize) -> bool {
        let none = |_: ValueId| None;
        let cx = BranchCx::new(ssa, &none, false);
        let regions = ssa.op(op).regions();
        let next = |r: usize| -> Vec<usize> {
            let mut out = Vec::new();
            let Some(&rid) = regions.get(r) else { return out };
            for &b in ssa.region(rid).blocks() {
                let Some(t) = ssa.block(b).ops().last() else { continue };
                if !self.is_terminator(ssa, t) {
                    continue;
                }
                for s in self.successors(&cx, op, Point::Terminator(t)).unwrap_or_default() {
                    if let Successor::Region(j) = s
                        && !out.contains(&j)
                    {
                        out.push(j);
                    }
                }
            }
            out
        };
        let mut seen = Vec::new();
        let mut work = next(from);
        while let Some(r) = work.pop() {
            if r == to {
                return true;
            }
            if seen.contains(&r) {
                continue;
            }
            seen.push(r);
            work.extend(next(r));
        }
        false
    }

    /// 有 region 能绕回自身（上游 `RegionBranchOpInterface::hasLoop`）
    pub(crate) fn has_loop(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        self.is_branch_op(ssa, op) && (0..ssa.op(op).regions().len()).any(|i| self.region_reaches(ssa, op, i, i))
    }

    /// 全部起点：`Parent`，以及各 region 各块末尾登记了的终结符（MLIR 的 `getAllRegionBranchPoints`）
    pub(crate) fn points(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> SmallVec<[Point; 4]> {
        let mut out: SmallVec<[Point; 4]> = smallvec![Point::Parent];
        for &r in ssa.op(op).regions() {
            for &b in ssa.region(r).blocks() {
                if let Some(t) = ssa.block(b).last_op()
                    && self.is_terminator(ssa, t)
                {
                    out.push(Point::Terminator(t));
                }
            }
        }
        out
    }

    /// 后继操作数 → 它流向的后继输入（全部起点；按起点、去向的先后，MLIR 的 `getSuccessorOperandInputMapping`）
    pub(crate) fn operand_inputs(&self, cx: &BranchCx<'_, '_>, op: OpId) -> Option<OperandInputs> {
        self.op_handler(cx.ssa, op)?.operand_inputs(self, cx, op)
    }
}

/// 后继输入 → 流向它的后继操作数（`operand_inputs` 倒过来，键按第一次出现的先后）
pub(crate) fn invert(map: &[(Operand, SmallVec<[ValueId; 2]>)]) -> InputOperands {
    let mut out: InputOperands = Vec::new();
    for (operand, inputs) in map {
        for &v in inputs {
            match out.iter_mut().find(|e| e.0 == v) {
                Some(e) => e.1.push(*operand),
                None => out.push((v, smallvec![*operand]))}
        }
    }
    out
}
