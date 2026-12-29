//! 值能否作仿射的维 / 符号（上游 `AffineOps.cpp` 的 `isValidSymbol` / `isValidDim` 及其辅助函数）。

use mlircontext::{Context, Dim, OpId, RegionId, Traits, Ty, TypeData, ValueId};
use mlirformat::Shaped;
use mlirformat::dialects::{affine, memref, tensor};
use mlircontext::{Def, StaticSingleAssignment};

use crate::Behaviors;

/// 借用 IR 与行为表回答"能否作维 / 符号"
pub(crate) struct AffineValidity<'c, 's, 'a> {
    ctx: &'c Context,
    dialects: &'c mlirformat::Dialects,
    ssa: &'s StaticSingleAssignment<'a>,
    behaviors: &'c Behaviors,
}

impl<'c, 's, 'a> AffineValidity<'c, 's, 'a> {
    pub(crate) fn new(ctx: &'c Context, dialects: &'c mlirformat::Dialects, ssa: &'s StaticSingleAssignment<'a>, behaviors: &'c Behaviors) -> Self {
        Self { ctx, dialects, ssa, behaviors }
    }

    fn is_index(&self, v: ValueId) -> bool {
        matches!(self.ssa.value(v).ty(), Ty::INDEX)
    }

    fn has_trait(&self, o: OpId, t: &str) -> bool {
        self.ctx.has_trait(self.ssa.op(o).data(), t)
    }

    /// 值所在的 region（结果：定义 op 所在的；块参数：块所在的）
    fn region_of(&self, v: ValueId) -> Option<RegionId> {
        let b = self.ssa.value(v).block()?;
        self.ssa.block(b).parent()
    }

    /// op 所在的 region
    fn op_region(&self, o: OpId) -> Option<RegionId> {
        let b = self.ssa.op(o).parent_block()?;
        self.ssa.block(b).parent()
    }

    /// 上游 `isTopLevelValue(Value)`：定义在 `AffineScope` op 的 region 顶层
    fn is_top_level(&self, v: ValueId) -> bool {
        let parent = match self.ssa.value(v).def() {
            Def::Arg(b, _) => self.ssa.block(b).parent_op(),
            Def::Result(o, _) => self.ssa.op(o).parent_op(),
            Def::Forward(_) => None,
        };
        parent.is_some_and(|p| self.has_trait(p, Traits::AFFINE_SCOPE))
    }

    /// 上游 `getAffineScope`：最近的 `AffineScope` 祖先里含 `op` 的那个 region
    fn affine_scope(&self, op: OpId) -> Option<RegionId> {
        let mut cur = op;
        while let Some(parent) = self.ssa.op(cur).parent_op() {
            if self.has_trait(parent, Traits::AFFINE_SCOPE) {
                return self.op_region(cur);
            }
            cur = parent;
        }
        None
    }

    /// 上游 `isTopLevelValueOrAbove`
    fn is_top_level_or_above(&self, v: ValueId, region: RegionId) -> bool {
        let parent = self.region_of(v);
        let mut region = Some(region);
        while let Some(r) = region {
            if parent == Some(r) {
                return true;
            }
            let Some(op) = self.ssa.region(r).parent() else { break };
            if self.has_trait(op, Traits::IS_ISOLATED_FROM_ABOVE) {
                break;
            }
            region = self.op_region(op);
        }
        false
    }

    /// 上游 `isAffineInductionVar`：`affine.for` 的归纳变量或 `affine.parallel` 的各归纳变量
    fn is_induction_var(&self, v: ValueId) -> bool {
        let Def::Arg(b, i) = self.ssa.value(v).def() else { return false };
        let Some(p) = self.ssa.block(b).parent_op() else { return false };
        (self.ssa.op(p).is::<affine::ForOp>() && i == 0) || self.ssa.op(p).is::<affine::ParallelOp>()
    }

    /// 上游 `isValidSymbol(Value)`
    pub(crate) fn is_valid_symbol(&self, ctx: &Context, v: ValueId) -> bool {
        if !self.is_index(v) {
            return false;
        }
        if self.is_top_level(v) {
            return true;
        }
        match self.ssa.value(v).defining_op() {
            Some(d) => self.is_valid_symbol_in(ctx, v, self.affine_scope(d)),
            None => false,
        }
    }

    /// 上游 `isValidSymbol(Value, Region *)`
    pub(crate) fn is_valid_symbol_in(&self, ctx: &Context, v: ValueId, region: Option<RegionId>) -> bool {
        if !self.is_index(v) {
            return false;
        }
        if region.is_some_and(|r| self.is_top_level_or_above(v, r)) {
            return true;
        }
        let Some(d) = self.ssa.value(v).defining_op() else { return false };
        if self.has_trait(d, Traits::CONSTANT_LIKE) {
            return true;
        }
        if self.behaviors.speculation().pure(self.ctx, self.dialects, self.ssa, d) && self.ssa.op(d).operands().iter().all(|&o| self.is_valid_symbol_in(ctx, o, region)) {
            return true;
        }
        match self.dim_op(d) {
            Some((source, index)) => self.dim_op_valid_symbol(ctx, source, index, region),
            None => false,
        }
    }

    /// `memref.dim` / `tensor.dim`（上游 `ShapedDimOpInterface`）：（源，下标）
    fn dim_op(&self, d: OpId) -> Option<(ValueId, ValueId)> {
        if let Some(x) = self.ssa.op(d).get::<memref::DimOp>() {
            return Some((x.source, x.index));
        }
        self.ssa.op(d).get::<tensor::DimOp>().map(|x| (x.source, x.index))
    }

    /// 上游 `isDimOpValidSymbol`
    fn dim_op_valid_symbol(&self, ctx: &Context, source: ValueId, index: ValueId, region: Option<RegionId>) -> bool {
        if self.is_top_level(source) {
            return true;
        }
        let Some(mut op) = self.ssa.value(source).defining_op() else { return false };
        let Some(i) = self.constant(index) else { return false };
        while let Some(c) = self.ssa.op(op).get::<memref::CastOp>() {
            if Shaped::memref(self.ssa.value(c.source).ty(), ctx).is_some_and(|m| !m.rank().is_some()) {
                return false;
            }
            let Some(d) = self.ssa.value(c.source).defining_op() else { return false };
            op = d;
        }
        let ssa = self.ssa;
        let (ty, dynamic) = if let Some(x) = ssa.op(op).get::<memref::ViewOp>() {
            (x.result, x.sizes)
        } else if let Some(x) = ssa.op(op).get::<memref::SubViewOp>() {
            (x.result, x.sizes)
        } else if let Some(x) = ssa.op(op).get::<memref::AllocOp>() {
            (x.memref, x.dynamic_sizes)
        } else {
            return false;
        };
        self.memref_size_valid_symbol(ctx, ty, &dynamic, i, region)
    }

    /// 上游 `isMemRefSizeValidSymbol`
    fn memref_size_valid_symbol(&self, ctx: &Context, ty: Ty, dynamic: &[ValueId], i: i64, region: Option<RegionId>) -> bool {
        let Some(shape) = Shaped::memref(ty, ctx).and_then(|m| m.shape.map(<[Dim]>::to_vec)) else { return false };
        let Ok(i) = usize::try_from(i) else { return false };
        if i >= shape.len() {
            return false;
        }
        if matches!(shape[i], Dim::Static(_)) {
            return true;
        }
        let pos = shape[..i].iter().filter(|d| !matches!(d, Dim::Static(_))).count();
        dynamic.get(pos).is_some_and(|&v| self.is_valid_symbol_in(ctx, v, region))
    }

    /// 常量整数（上游 `getConstantIntValue`）
    pub(crate) fn constant(&self, v: ValueId) -> Option<i64> {
        self.behaviors.fold().constant_of(self.ctx, self.ssa, v)?.scalar_i64()
    }

    /// 上游 `isValidDim(Value)`
    pub(crate) fn is_valid_dim(&self, ctx: &Context, v: ValueId) -> bool {
        if !self.is_index(v) {
            return false;
        }
        if let Some(d) = self.ssa.value(v).defining_op() {
            return self.is_valid_dim_in(ctx, v, self.affine_scope(d));
        }
        if self.is_induction_var(v) {
            return true;
        }
        let Def::Arg(b, _) = self.ssa.value(v).def() else { return false };
        self.ssa.block(b).parent_op().is_some_and(|p| self.has_trait(p, Traits::AFFINE_SCOPE))
    }

    /// 上游 `isValidDim(Value, Region *)`
    pub(crate) fn is_valid_dim_in(&self, ctx: &Context, v: ValueId, region: Option<RegionId>) -> bool {
        if !self.is_index(v) {
            return false;
        }
        if self.is_valid_symbol_in(ctx, v, region) {
            return true;
        }
        let Some(d) = self.ssa.value(v).defining_op() else { return self.is_induction_var(v) };
        let op = self.ssa.op(d);
        if op.is::<affine::ApplyOp>() || op.is::<affine::DelinearizeIndexOp>() || op.is::<affine::LinearizeIndexOp>() {
            return op.operands().iter().all(|&o| self.is_valid_dim_in(ctx, o, region));
        }
        match self.dim_op(d) {
            Some((source, _)) => self.is_top_level(source),
            None => false,
        }
    }
}
