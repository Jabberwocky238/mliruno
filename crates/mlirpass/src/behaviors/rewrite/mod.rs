//! 行为"改写规则"：以某个 op 为根、匹配一片 IR 并改写（MLIR 的 `RewritePattern`）。
//!
//! - [`Rule`]：一条规则一个类型，绑定根 op 类型、带优先级；一个 op 可以有多条，外部 crate 也能给已有 op 加。
//! - [`RuleTable`]：按根 op 名分组、组内按优先级从大到小（同优先级按登记先后）排好，由用到它的 pass 保存。
//! - [`RuleRewriter`]：规则只能经它改 IR；它记下每一处改动（新建、修改、删除），规则返回后由驱动读取，决定哪些 op
//!   要再看一遍。没有回调。

mod affine;
mod amdgpu;
mod shard;
mod arith;
mod bounds;
mod bufferization;
mod cf;
pub(crate) use cf::uniform_block_args;
mod dealloc_simplify;
mod complex;
mod index;
mod linalg;
mod linalg_pack;
mod memref;
mod nvvm;
mod memref_alloca_scope;
mod memref_reshape;
mod memref_strided;
mod reshape_compose;
mod region_branch;
mod scf;
mod scf_forall;
mod scf_parallel;
mod tensor;
mod tensor_pad;
mod tensor_reshape;
mod tosa;
mod unit_dims;
mod vector;
pub(crate) use vector::register_mask_folds;
#[cfg(test)]
mod test_arith;
mod export;
pub(crate) use export::{after as rule_export_after, before as rule_export_before, sink as rule_export_sink};
#[cfg(test)]
mod test_cf;
#[cfg(test)]
mod test_complex;
#[cfg(test)]
mod test_scf;
#[cfg(test)]
mod test_tensor;

use alloc::boxed::Box;
use core::any::Any;
use core::marker::PhantomData;
use alloc::vec::Vec;

use super::{Table, Typed};
use mlircontext::{Op, OpId};
use mlircontext::StaticSingleAssignment;

use super::RuleRewriter;

pub(crate) use region_branch::BranchMap;
pub(crate) use dealloc_simplify::BufferOrigin;
pub(crate) use memref_strided::ExtractStridedMetadataConstants;
pub(crate) use tosa::{tosa_const_shape, tosa_equalize_ranks, tosa_storage};
pub(crate) use unit_dims::{concat_maps, inverse_permutation};
pub(crate) use tensor_reshape::groups_attr;
pub(crate) use vector::combine as vector_combine;
pub(crate) use cf::{Case as CfCase, case_bits as cf_case_bits, cases as cf_cases, make_switch as make_cf_switch};
pub(crate) use vector::masking as vector_masking;

/// 一条改写规则：根是 `Root` 类型的 op
pub trait Rule<'a>: Send + Sync {
    /// 根 op
    type Root: Op;
    /// 优先级：同一个根上大的先试（MLIR 的 benefit；DRR 规则是源模式里 op 的个数）
    const BENEFIT: u16 = 1;

    /// 匹配并改写以 `op`（结构体为 `root`）为根的 IR；匹配不上返回 `false`，此时不得改动任何东西
    fn rewrite(&self, root: &Self::Root, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool;

    /// 便宜的预判，不转换出根结构体：为假时 [`Self::rewrite`] 一定匹配不上（规则自己最先查的条件，如被调者的名字）。
    /// 一个根上所有规则都答假时驱动不转换结构体（转换要复制 op 的全部属性：统筹采样 regex_lite release 里 CallOp 根
    /// 约 2.4%）。默认为真
    fn may_match(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId) -> bool {
        true
    }
}

/// 改写由函数 `F` 给的规则，根是 `T`（见 [`op_rule`]）
pub(crate) struct OpRule<T, F, const B: u16 = 1> {
    f: F,
    _t: PhantomData<fn() -> T>,
}

/// 只是拿根的字段调一次共用函数的规则：登记时写成闭包，不各写一个类型
pub(crate) fn op_rule<T: Op, F: Fn(&T, OpId, &mut RuleRewriter<'_, '_>) -> bool + Send + Sync>(f: F) -> OpRule<T, F> {
    OpRule { f, _t: PhantomData }
}

/// 同 [`op_rule`]，优先级为 `B`
fn op_rule_of<const B: u16, T: Op, F: Fn(&T, OpId, &mut RuleRewriter<'_, '_>) -> bool + Send + Sync>(f: F) -> OpRule<T, F, B> {
    OpRule { f, _t: PhantomData }
}

impl<'a, T: Op, F: Fn(&T, OpId, &mut RuleRewriter<'_, '_>) -> bool + Send + Sync, const B: u16> Rule<'a> for OpRule<T, F, B> {
    type Root = T;
    const BENEFIT: u16 = B;

    fn rewrite(&self, r: &T, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        (self.f)(r, op, rw)
    }
}

/// 根类型为 `T` 的一条规则（去掉生命周期参数后的样子，好放进同一张列表）
trait RootRule<T>: Send + Sync {
    fn rewrite<'a>(&self, root: &T, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool;
    fn may_match(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool;
    /// 规则的类型名（规则导出用）
    fn name(&self) -> &'static str;
}

impl<T, R: for<'a> Rule<'a, Root = T>> RootRule<T> for R {
    fn name(&self) -> &'static str {
        core::any::type_name::<R>()
    }

    fn rewrite<'a>(&self, root: &T, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        Rule::rewrite(self, root, op, rw)
    }

    fn may_match(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        Rule::may_match(self, ssa, op)
    }
}

/// 一个根 op 上的全部规则：op 只转换成结构体一次，依次试（没匹配上的规则不改 IR，结构体一直有效）
trait RootRules: Send + Sync {
    fn apply<'a>(&self, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool;
    /// 登记时取回具体类型
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// 延后谓词（[`RuleTable::defer`]）
type Defer = dyn Fn(OpId, &mut RuleRewriter<'_, '_>) -> bool + Send + Sync;

/// 根类型为 `T` 的规则，按优先级从大到小；`defers` 有一条为真时这个 op 先不转换
struct Rules<T: 'static> {
    list: Vec<(u16, Box<dyn RootRule<T>>)>,
    defers: Vec<Box<Defer>>,
}

impl<T: Op + 'static> RootRules for Rules<T> {
    fn apply<'a>(&self, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        // 预判都答假的根不转换结构体；答假的规则不试（它的 rewrite 一定返回假、不改 IR，结果相同）
        if !self.list.iter().any(|(_, r)| r.may_match(rw.ssa(), op)) {
            return false;
        }
        if self.defers.iter().any(|d| d(op, rw)) {
            return false;
        }
        let Some(root) = rw.ssa().op(op).get::<T>() else { return false };
        self.list.iter().any(|(_, r)| {
            let hit = r.may_match(rw.ssa(), op) && r.rewrite(&root, op, rw);
            if hit {
                rw.fired(r.name());
            }
            hit
        })
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// 改写规则表：完整根 op 名 → 规则（按优先级从大到小）。由用到它的 pass 保存
#[derive(Default)]
pub struct RuleTable {
    rules: Table<dyn RootRules>,
}

impl RuleTable {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记了上游方言规范化规则的表
    pub fn upstream() -> Self {
        let mut t = Self::new();
        affine::register(&mut t);
        amdgpu::register(&mut t);
        shard::register(&mut t);
        arith::register(&mut t);
        bufferization::register(&mut t);
        cf::register(&mut t);
        complex::register(&mut t);
        index::register(&mut t);
        linalg::register(&mut t);
        linalg_pack::register(&mut t);
        tosa::register(&mut t);
        memref::register(&mut t);
        memref_reshape::register(&mut t);
        memref_alloca_scope::register(&mut t);
        memref_strided::register(&mut t);
        nvvm::register(&mut t);
        scf::register(&mut t);
        scf_forall::register(&mut t);
        scf_parallel::register(&mut t);
        tensor::register(&mut t);
        tensor_reshape::register(&mut t);
        tensor_pad::register(&mut t);
        vector::register(&mut t);
        t
    }

    /// 再登记 `bufferization.dealloc` 的规范化规则（MLIR `populateDeallocOpCanonicalizationPatterns`）
    pub(crate) fn dealloc_canonicalization(&mut self) -> &mut Self {
        bufferization::register_dealloc(self);
        self
    }

    /// tosa 各 op 的规范化规则（`-tosa-layerwise-constant-fold` 等 tosa pass 自带的那一份）
    pub(crate) fn tosa_canonicalization(&mut self) -> &mut Self {
        tosa::register(self);
        self
    }

    /// `linalg-fold-unit-extent-dims` 第一段：generic 去掉单次循环、pad 去掉单位维（MLIR `populateFoldUnitExtentDimsPatterns`）；
    /// `slices` 即用降秩切片代替重排
    pub(crate) fn fold_unit_extent_dims(&mut self, slices: bool) -> &mut Self {
        unit_dims::register_drop(self, slices);
        self
    }

    /// `linalg-fold-unit-extent-dims` 第二段：init 挪进输入、降秩切片，重排策略下加 collapse / expand 的规范化；
    /// `tensor.empty` 的规范化（MLIR `populateMoveInitOperandsToInputPattern` + `populateFoldUnitExtentDimsCanonicalizationPatterns`）
    pub(crate) fn fold_unit_extent_dims_canonicalization(&mut self, slices: bool) -> &mut Self {
        unit_dims::register_canonicalization(self, slices);
        if !slices {
            tensor_reshape::register(self);
        }
        linalg::register_fill(self);
        tensor::register_empty(self);
        self
    }

    /// 再登记 vector 方言的向量到向量规范化规则（MLIR `populateVectorToVectorCanonicalizationPatterns`）
    pub(crate) fn vector_to_vector(&mut self) -> &mut Self {
        vector::register_to_vector(self);
        self
    }

    /// 根类型为 `T` 的规则组（没有时建一个空的）
    fn group<T: Op + 'static>(&mut self) -> &mut Rules<T> {
        let groups = self.rules.list_mut(Typed::<T>::name());
        if groups.is_empty() {
            groups.push(Box::new(Rules::<T> { list: Vec::new(), defers: Vec::new() }));
        }
        let Some(rules) = groups[0].as_any_mut().downcast_mut::<Rules<T>>() else {
            panic!("同一个 op 名登记了不同的根类型：{}", Typed::<T>::name());
        };
        rules
    }

    /// 登记延后：`defer(op, rw)` 为真时根为 `T` 的 `op` 先不转换（哪条规则都不试），由吃掉它的规则（如 aarch64 掩码合并的
    /// 外层 `xor` 连同内层的 `and` / `xor` 一起选）删掉。没人删的，选指令收尾报"没能转换"
    pub(crate) fn defer<T: Op + 'static>(&mut self, defer: impl Fn(OpId, &mut RuleRewriter<'_, '_>) -> bool + Send + Sync + 'static) -> &mut Self {
        self.group::<T>().defers.push(Box::new(defer));
        self
    }

    /// 登记一条规则；同优先级的排在已登记的之后
    pub fn add<T: Op + 'static, R: for<'a> Rule<'a, Root = T> + 'static>(&mut self, rule: R) -> &mut Self {
        let rules = self.group::<T>();
        let b = <R as Rule<'static>>::BENEFIT;
        let at = rules.list.iter().position(|h| h.0 < b).unwrap_or(rules.list.len());
        rules.list.insert(at, (b, Box::new(rule)));
        self
    }

    /// 依次试以 `op` 为根的规则，第一条成功的生效；有改写返回 `true`
    /// 有以 `name` 为根的规则
    pub(crate) fn covers(&self, name: &str) -> bool {
        self.rules.contains(name)
    }

    pub(crate) fn apply(&self, op: OpId, rw: &mut RuleRewriter<'_, '_>) -> bool {
        let ctx = rw.ctx();
        *rw.branch_map() = None;
        let done = self.rules.get(ctx.sym_str(rw.ssa().op(op).data().name())).is_some_and(|h| h.apply(op, rw));
        *rw.branch_map() = None;
        done
    }
}
