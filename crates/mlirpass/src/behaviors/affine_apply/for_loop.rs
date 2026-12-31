//! `affine.for` 的查询（上游 `AffineForOp` 的 `getStaticTripCount`、`hasConstantBounds` 等）。

use mlircontext::{ValueId, Context, AttrTrait};
use mlirformat::{AffineExpr, AffineMap};
use mlirformat::dialects::affine;

use super::MapComposer;

pub(crate) struct AffineForLoop<'c, 's, 'a> {
    composer: MapComposer<'c, 's, 'a>,
    f: affine::ForOp,
}

impl<'c, 's, 'a> AffineForLoop<'c, 's, 'a> {
    pub(crate) fn new(composer: MapComposer<'c, 's, 'a>, f: affine::ForOp) -> Self {
        Self { composer, f }
    }

    fn lower(&self, ctx: &Context) -> Option<AffineMap> {
        AffineMap::of(self.f.lower_bound_map, ctx)
    }

    fn upper(&self, ctx: &Context) -> Option<AffineMap> {
        AffineMap::of(self.f.upper_bound_map, ctx)
    }

    fn single_constant(m: &AffineMap) -> Option<i64> {
        match &m.results[..] {
            [AffineExpr::Const(c)] => Some(*c),
            _ => None,
        }
    }

    /// 上游 `getStaticTripCount`：步长非正时没有；常量界直接算；否则各上界减唯一下界后除以步长（上取整），
    /// 都是常量时取最小。值按上游的 `uint64_t` 处理（负数会变成很大的数）
    pub(crate) fn static_trip_count(&self, ctx: &Context) -> Option<u64> {
        let step = self.f.step_value(ctx);
        if step <= 0 {
            return None;
        }
        let (lb, ub) = (self.lower(ctx)?, self.upper(ctx)?);
        if let (Some(l), Some(u)) = (Self::single_constant(&lb), Self::single_constant(&ub)) {
            return Some(((u - l).max(0) + step - 1).div_euclid(step) as u64);
        }
        let [lb_expr] = &lb.results[..] else { return None };
        let splat = AffineMap { dims: lb.dims, syms: lb.syms, results: alloc::vec![lb_expr.clone(); ub.results.len()] };
        let ub_ops: &[ValueId] = &self.f.upper_bound_operands;
        let lb_ops: &[ValueId] = &self.f.lower_bound_operands;
        let (diff, _) = self.composer.difference(ctx, (&ub, ub_ops), (&splat, lb_ops));
        let mut count: Option<u64> = None;
        for r in diff.results {
            let AffineExpr::Const(c) = r.ceil_div(AffineExpr::Const(step)) else { return None };
            let c = c as u64;
            count = Some(count.map_or(c, |x| x.min(c)));
        }
        count
    }
}
