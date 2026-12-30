//! 选指令的公共遍历 [`InstructionSelect<T>`]：llvm → 目标方言（x86 / aarch64 / riscv）共用一份骨架，
//! 目标差异都在 [`SelectTarget`] 的实现里。
//!
//! 每个函数：
//! 1. 函数体：目标的准备（[`SelectTarget::prologue`]：块参数按调用约定换成寄存器、帧对象等），再按轮次
//!    （[`SelectTarget::round`]）逐个 op 试规则表：其余的 op；铺满（倒着做，没人用就删）；常量（最后做，能折成立即数的
//!    用完就没人用了，删掉）。之后删掉没人用的 `insertvalue` 链等（[`SelectTarget::dead_llvm`]），还剩 llvm op 就报错。
//! 2. 函数头：有函数体的 `llvm.func` 换成 `func.func`，声明删掉。
//!
//! 下游方言里与已有 op 同义的 op（如 `calvx.s.addi` ≅ `arith.addi`）实现 [`SelectAs`]、经 [`InstructionSelect::select_as`]
//! 登记：每个函数的规则轮次之前先原位换成同义的 op，之后完全照它选（公共的 Select 规则与目标自己的规则都算）。
//!
//! 3. 收尾：[`SelectTarget::join`]，[`ReconcileUnrealizedCasts`] 消掉成对的转换，再删掉结果没人用、也没有副作用的目标指令。

use alloc::vec::Vec;
use core::marker::PhantomData;

use functable::Executor;
use mlircontext::{Op, OpId, ValueId};
use mlirformat::dialects::llvm;
use mlircontext::StaticSingleAssignment;
use smallvec::SmallVec;

use super::llvm_lower::header;
use super::{ReconcileUnrealizedCasts, Split};
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter, Rule, RuleTable, VecOp};

/// 选指令时把这个 op 当成同义的 op 来选（下游方言里与 arith 等同义的 op，如 `calvx.s.addi` ≅ `arith.addi`）。
/// 经 [`InstructionSelect::select_as`] 登记
pub trait SelectAs<'a>: Op {
    /// 同义的 op：操作数、结果一一对应（个数、次序、类型都相同）
    type As: Op;

    /// 同义的 op（属性——谓词、fastmath、overflow 等——在这里换成它的写法）
    fn select_as(&self) -> Self::As;
}

/// 把 `O` 原位换成 `O::As`（结果按位置接上）
struct SelectAsRule<O>(PhantomData<fn() -> O>);

impl<'a, O: SelectAs<'a>> Rule<'a> for SelectAsRule<O> {
    type Root = O;

    fn rewrite(&self, root: &O, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let n = rw.create(&root.select_as(), op);
        let results: Vec<ValueId> = rw.ssa().op(n).results().to_vec();
        rw.replace(op, &results);
        true
    }
}

/// 选指令的目标：公共遍历之外的差异
pub trait SelectTarget: Send + Sync {
    /// pass 名
    fn name(&self) -> &str;

    /// 向量寄存器的位宽（0：没有向量，缺省）
    fn vector_bits() -> u32
    where
        Self: Sized,
    {
        0
    }

    /// 道宽 `lane` 位（`float` 是浮点道）的向量运算 `op` 选得出来（前端据此决定出向量还是逐道展开；缺省没有向量）
    fn vector_op(_op: VecOp, _lane: u32, _float: bool) -> bool
    where
        Self: Sized,
    {
        false
    }

    /// 函数 `f` 的函数体走规则之前的准备；`Ok(false)` 时函数体没有要转换的（声明）
    fn prologue(&self, pass: &str, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, f: OpId, behaviors: &Behaviors) -> Result<bool, PassError>;

    /// op `o` 的转换轮次：0 其余的 op，1 标量常量的铺满（倒着做），2 常量
    fn round(&self, ssa: &StaticSingleAssignment<'_>, o: OpId) -> u8 {
        if ssa.op(o).is::<llvm::ConstantOp>() { 2 } else { 0 }
    }

    /// 规则做完后结果没人用就删掉的 llvm op（拼结构体的 `insertvalue` 链与它的起点等）
    fn dead_llvm(&self, name: &str) -> bool {
        matches!(name, "llvm.insertvalue" | "llvm.mlir.undef" | "llvm.mlir.poison")
    }

    /// 整个模块一起做时，函数 `f` 换函数头之前
    fn before_header(&self, _cx: PassCx<'_>, _ssa: &mut StaticSingleAssignment<'_>, _f: OpId) {}

    /// 收尾时、[`ReconcileUnrealizedCasts`] 之前接上目标自己认得的成对转换
    fn join(&self, _ssa: &mut StaticSingleAssignment<'_>, _root: OpId) {}

    /// 结果没人用就能删的目标指令（目标方言里没有副作用的）
    fn removable(&self, name: &str) -> bool;

    /// 函数 op（缺省 `llvm.func`；arith → riscv 是 `func.func`）
    fn is_func(&self, ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
        ssa.op(o).is::<llvm::LLVMFuncOp>()
    }

    /// 函数体选完后还剩就报错的源方言 op（缺省 `llvm.*`）
    fn is_source(&self, name: &str) -> bool {
        name.starts_with("llvm.")
    }

    /// 函数头（缺省：有函数体的 `llvm.func` 换成 `func.func`，声明删掉）；`single` 时 pass 只跑在这一个函数上
    fn header(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, f: OpId, _single: bool) {
        header(cx, ssa, f);
    }

    /// 按函数跑（见 [`Pass::per_function`]；缺省是）
    fn per_function(&self) -> bool {
        true
    }
}

/// llvm → 目标方言的选指令（目标是 `T`）
pub struct InstructionSelect<T> {
    rules: RuleTable,
    /// [`SelectAs`] 登记的 op：规则轮次之前原位换成同义的 op（`None`：没有登记，不过这一遍）
    aliases: Option<RuleTable>,
    behaviors: Behaviors,
    target: T,
}

impl<T: SelectTarget> InstructionSelect<T> {
    /// 见 [`SelectTarget::vector_bits`]
    pub fn vector_bits() -> u32 {
        T::vector_bits()
    }

    /// 见 [`SelectTarget::vector_op`]
    pub fn vector_op(op: VecOp, lane: u32, float: bool) -> bool {
        T::vector_op(op, lane, float)
    }

    pub(super) fn with_rules(target: T, rules: RuleTable) -> Self {
        Self { rules, aliases: None, behaviors: Behaviors::upstream(), target }
    }

    pub(super) const fn target_mut(&mut self) -> &mut T {
        &mut self.target
    }

    /// 选指令规则表：外部扩展可以往里加（同一个根的规则按收益依次试）
    pub fn rules_mut(&mut self) -> &mut RuleTable {
        &mut self.rules
    }

    /// 登记 `O`：每个函数的规则轮次之前，先把 `O` 原位换成 `O::As`，之后完全照 `O::As` 选
    pub fn select_as<O: for<'a> SelectAs<'a> + 'static>(&mut self) -> &mut Self {
        self.aliases.get_or_insert_with(RuleTable::new).add(SelectAsRule::<O>(PhantomData));
        self
    }
}

impl<T: SelectTarget, E: Executor + Sync> Pass<E> for InstructionSelect<T> {
    fn name(&self) -> &str {
        self.target.name()
    }

    /// 各函数互不依赖：按函数跑时每个函数做完函数体、函数头（`llvm.func` 原位换成 `func.func`，声明删掉）与收尾，
    /// 与前后的按函数 pass 合成一组（见 [`Pass::per_function`]）
    fn per_function(&self) -> bool {
        self.target.per_function()
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        if self.target.is_func(ssa, op) {
            return self.one((exec, cx), ssa, op);
        }
        let name = Pass::<E>::name(self);
        Split::run((exec, cx), name, ssa, op, &|ssa: &mut StaticSingleAssignment<'_>, root: OpId, skip: &[OpId]| self.work(name, cx, ssa, root, skip))?;
        self.finish((exec, cx), ssa, op)
    }
}

impl<T: SelectTarget> InstructionSelect<T> {
    /// 只做函数 `f`（按函数跑时）：函数体、函数头，再在换上的 `func.func` 上收尾；声明删掉后没有收尾
    fn one(&self, (exec, cx): (&(impl Executor + Sync), PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, f: OpId) -> Result<(), PassError> {
        let name = self.target.name();
        self.body(name, cx, ssa, f).map_err(|e| e.or_at(f))?;
        let (block, prev, next) = (ssa.op(f).parent_block(), ssa.op(f).prev(), ssa.op(f).next());
        self.target.header(cx, ssa, f, true);
        // 函数头把新的 `func.func` 建在原位（原来的前一个之后）；那里是原来的后一个时，是删掉了的声明
        let at = match prev {
            Some(q) => ssa.op(q).next(),
            None => block.and_then(|b| ssa.block(b).first_op()),
        };
        if let Some(n) = at.filter(|&n| Some(n) != next) {
            self.finish((exec, cx), ssa, n)?;
        }
        Ok(())
    }

    /// 一个任务：`root` 是函数时只做它的函数体（函数头留给外层）；否则做其中各函数（`skip` 里的函数体已做过）的
    /// 函数体与函数头
    fn work(&self, pass: &str, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, skip: &[OpId]) -> Result<(), PassError> {
        if self.target.is_func(ssa, root) {
            return self.body(pass, cx, ssa, root).map_err(|e| e.or_at(root));
        }
        let funcs: Vec<OpId> = Split::ops_within(ssa, root, skip).into_iter().filter(|&o| self.target.is_func(ssa, o)).collect();
        for f in funcs {
            if !skip.contains(&f) {
                self.body(pass, cx, ssa, f).map_err(|e| e.or_at(f))?;
            }
            self.target.before_header(cx, ssa, f);
            self.target.header(cx, ssa, f, false);
        }
        Ok(())
    }

    /// 函数 `f` 的函数体
    fn body(&self, pass: &str, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, f: OpId) -> Result<(), PassError> {
        if !self.target.prologue(pass, cx, ssa, f, &self.behaviors)? {
            return Ok(());
        }
        if let Some(aliases) = &self.aliases {
            for o in Split::ops_within(ssa, f, &[]) {
                if ssa.op(o).exists() {
                    let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
                    aliases.apply(o, &mut rw);
                }
            }
        }
        apply_rounds(cx, ssa, f, &self.rules, &self.behaviors, |ssa, o| self.target.round(ssa, o));
        dead_code(ssa, f, |name| self.target.dead_llvm(name));
        if let Some(o) = Split::ops_within(ssa, f, &[]).into_iter().find(|&o| self.target.is_source(ssa.op(o).name())) {
            return Err(PassError::new(pass, alloc::format!("`{}` 没能转换", ssa.op(o).name())).at(o));
        }
        Ok(())
    }

    /// 收尾：目标的成对转换、[`ReconcileUnrealizedCasts`]、删死指令
    fn finish(&self, (exec, cx): (&(impl Executor + Sync), PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, root: OpId) -> Result<(), PassError> {
        self.target.join(ssa, root);
        ReconcileUnrealizedCasts::new().run((exec, cx), ssa, root)?;
        dead_code(ssa, root, |name| self.target.removable(name));
        Ok(())
    }
}

/// 对函数 `f` 里的 op 按轮次（`round`：0 其余，1 铺满，2 常量）逐个试 `rules`：第 0 轮按次序；第 1 轮倒着、
/// 第 2 轮按次序，这两轮结果没人用的直接删掉
pub(super) fn apply_rounds(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, f: OpId, rules: &RuleTable, behaviors: &Behaviors, round: impl Fn(&StaticSingleAssignment<'_>, OpId) -> u8) {
    let mut rounds: [Vec<OpId>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    for o in Split::ops_within(ssa, f, &[]) {
        rounds[usize::from(round(ssa, o).min(2))].push(o);
    }
    let [others, splats, consts] = rounds;
    for o in others {
        if ssa.op(o).exists() {
            let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), behaviors);
            rules.apply(o, &mut rw);
        }
    }
    for o in splats.into_iter().rev().chain(consts) {
        if !ssa.op(o).exists() {
            continue;
        }
        // 有结果而没人用的删掉（没有结果的 op，如 `llvm.resume`，照常做）
        if ssa.op(o).results().first().is_some_and(|&r| !ssa.value(r).has_uses()) {
            ssa.op_mut(o).erase();
            continue;
        }
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), behaviors);
        rules.apply(o, &mut rw);
    }
}

/// 删掉 `root` 里结果都没人用、`removable` 的 op，连同因此没人用了的；`removable` 的 op 不带 region
fn dead_code(ssa: &mut StaticSingleAssignment<'_>, root: OpId, removable: impl Fn(&str) -> bool) {
    let dead = |ssa: &StaticSingleAssignment<'_>, o: OpId| {
        let o = ssa.op(o);
        removable(o.name()) && !o.results().is_empty() && o.results().iter().all(|&r| !ssa.value(r).has_uses())
    };
    let mut work: Vec<OpId> = Split::ops_within(ssa, root, &[]).into_iter().filter(|&o| dead(ssa, o)).collect();
    while let Some(o) = work.pop() {
        // 同一个 op 供给几个操作数时放进来过几次
        if !ssa.op(o).exists() {
            continue;
        }
        debug_assert!(ssa.op(o).regions().is_empty(), "`{}` 带 region：里面用到的值追不出去", ssa.op(o).name());
        debug_assert!(ssa.op(o).ancestors().any(|x| x == root), "`{}` 在 root 之外", ssa.op(o).name());
        let operands: SmallVec<[ValueId; 4]> = ssa.op(o).operands().iter().copied().collect();
        ssa.op_mut(o).erase();
        work.extend(operands.into_iter().filter_map(|v| ssa.value(v).defining_op()).filter(|&d| dead(ssa, d)));
    }
}

#[cfg(test)]
mod test_dead_code;
