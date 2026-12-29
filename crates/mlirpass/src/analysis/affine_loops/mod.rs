//! 只读的分析：可并行、可向量化、连续访问、归约识别（MLIR `LoopAnalysis` / `AffineAnalysis` 中用到的部分）。

mod deps;

use deps::Deps;

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use mlircontext::{BlockId, OpId, Ty, TypeData, ValueId, Context, AttrTrait};
use mlirformat::{AffineExpr, AffineMap, Shaped};
use mlirformat::dialects::{affine, arith};
use mlircontext::{Def, StaticSingleAssignment};

use crate::behaviors::Combiner as Kind;
use crate::behaviors::MemEffects;
use crate::PassCx;
use mlirformat::AccessKind;

/// 一个归约：迭代参数的序号与种类
#[derive(Debug, Clone, Copy)]
pub(crate) struct Reduction {
    pub(crate) kind: Kind,
}

/// 仿射循环的查询
pub(crate) struct AffineLoops<'r, 's, 'a> {
    pub(crate) cx: PassCx<'r>,
    pub(crate) ssa: &'s StaticSingleAssignment<'a>,
    /// 认组合运算用的行为表
    pub(crate) combine: &'s crate::behaviors::CombineTable,
}

impl<'r, 's, 'a> AffineLoops<'r, 's, 'a> {
    /// 向量元素类型合法（整数、`index`、浮点）
    pub(crate) fn valid_elem(ctx: &Context, ty: Ty) -> bool {
        matches!(ctx.ty_data(ty), TypeData::Integer { .. } | &TypeData::Index | TypeData::Float(_))
    }

    pub(crate) fn ssa(&self) -> &'s StaticSingleAssignment<'_> {
        self.ssa
    }

    /// 循环体（唯一的块）
    pub(crate) fn body(&self, l: OpId) -> BlockId {
        self.ssa.region(self.ssa.op(l).regions()[0]).blocks()[0]
    }

    /// 循环的归纳变量
    pub(crate) fn iv(&self, l: OpId) -> ValueId {
        self.ssa.block(self.body(l)).args()[0]
    }

    /// `v` 是某个 `affine.for` 的归纳变量时给出那个循环
    pub(crate) fn iv_owner(&self, v: ValueId) -> Option<OpId> {
        let Def::Arg(b, 0) = self.ssa.value(v).def() else { return None };
        let o = self.ssa.block(b).parent_op()?;
        self.ssa.op(o).is::<affine::ForOp>().then_some(o)
    }

    /// `a` 是 `b` 的祖先（不含自身）
    fn is_proper_ancestor(&self, a: OpId, b: OpId) -> bool {
        self.ssa.op(b).ancestors().any(|x| x == a)
    }

    /// 值定义在 op `l` 之内
    pub(crate) fn defined_inside(&self, v: ValueId, l: OpId) -> bool {
        let at = match self.ssa.value(v).def() {
            Def::Result(o, _) => o,
            Def::Arg(b, _) => match self.ssa.block(b).parent_op() {
                Some(o) if o == l => return true,
                Some(o) => o,
                None => return false,
            },
            Def::Forward(_) => return false,
        };
        at == l || self.is_proper_ancestor(l, at)
    }

    /// 把下标值经 `affine.apply` 链展开成叶子值上的表达式（叶子记在 `leaves`，表达式里写成 `d<叶子序号>`）
    pub(crate) fn compose(&self, ctx: &Context, v: ValueId, leaves: &mut Vec<ValueId>) -> AffineExpr {
        if let Some(d) = self.ssa.value(v).defining_op() {
            if let Some(c) = self.ssa.op(d).get::<arith::Constant>()
                && c.result == Ty::INDEX
                && let Some(n) = ctx.attr_data(c.value).as_i64()
                && let Ok(n) = i64::try_from(n)
            {
                return AffineExpr::Const(n);
            }
            if let Some(a) = self.ssa.op(d).get::<affine::ApplyOp>()
                && let Some(m) = AffineMap::of(a.map, ctx)
                && m.results.len() == 1
            {
                let nd = m.dims as usize;
                let ops: Vec<AffineExpr> = a.map_operands.iter().map(|&o| self.compose(ctx, o, leaves)).collect();
                if ops.len() == nd + m.syms as usize {
                    return m.results[0].replace(&ops[..nd], &ops[nd..]);
                }
            }
        }
        let i = leaves.iter().position(|&x| x == v).unwrap_or_else(|| {
            leaves.push(v);
            leaves.len() - 1
        });
        AffineExpr::Dim(i as u32)
    }

    /// 下标 `index` 不随归纳变量 `iv` 变（MLIR `isAccessIndexInvariant`）
    pub(crate) fn invariant(&self, ctx: &Context, iv: ValueId, index: ValueId) -> bool {
        let mut leaves = Vec::new();
        let e = self.compose(ctx, index, &mut leaves);
        let Some(p) = leaves.iter().position(|&x| x == iv) else { return true };
        !e.simplify(leaves.len() as u32, 0).is_function_of_dim(p as u32)
    }

    /// 读写的（memref, map, map 操作数）
    pub(crate) fn access(&self, ctx: &Context, o: OpId) -> Option<(ValueId, AffineMap, Vec<ValueId>, bool)> {
        if let Some(l) = self.ssa.op(o).get::<affine::LoadOp>() {
            return Some((l.memref, AffineMap::of(l.map, ctx)?, l.indices, false));
        }
        if let Some(s) = self.ssa.op(o).get::<affine::StoreOp>() {
            return Some((s.memref, AffineMap::of(s.map, ctx)?, s.indices, true));
        }
        None
    }

    /// 读写沿 `iv` 连续：至多一个 memref 维随 `iv` 变。给出那一维（从最内维往外数），都不变时 `-1`
    /// （MLIR `isContiguousAccess`）
    fn contiguous(&self, ctx: &Context, iv: ValueId, o: OpId) -> Option<i64> {
        let (memref, map, operands, _) = self.access(ctx, o)?;
        let ty = self.ssa.value(memref).ty();
        let s = Shaped::of(ty, ctx)?;
        if s.layout(ctx).is_some_and(|l| !AffineMap::of(l, ctx).is_some_and(|m| m.is_identity())) {
            return None;
        }
        let rank = s.shape.as_ref()?.len();
        let nd = map.dims as usize;
        let mut unique: Option<usize> = None;
        for (i, r) in map.results.iter().enumerate().take(rank) {
            let mut used = Vec::new();
            r.walk(&mut |e| match e {
                AffineExpr::Dim(d) => used.push(operands[*d as usize]),
                AffineExpr::Sym(q) => used.push(operands[nd + *q as usize]),
                _ => {}
            });
            for v in used {
                if !self.invariant(ctx, iv, v) {
                    if unique.is_some() {
                        return None;
                    }
                    unique = Some(i);
                }
            }
        }
        Some(unique.map_or(-1, |u| (rank - (u + 1)) as i64))
    }

    /// 循环体可向量化（MLIR `isVectorizableLoopBody`）；`dim` 给出时还要求读写连续，并记下随循环变的 memref 维
    pub(crate) fn vectorizable(&self, ctx: &Context, l: OpId, mut dim: Option<&mut i64>) -> bool {
        let ssa = self.ssa;
        let iv = self.iv(l);
        for o in ssa.op(l).preorder() {
            let name = ssa.op(o).name();
            if name == "affine.if" {
                return false;
            }
            let bad_operand = ssa.op(o).operands().iter().any(|&v| {
                let t = ssa.value(v).ty();
                match Shaped::memref(t, ctx) {
                    Some(m) => !AffineLoops::valid_elem(ctx, m.elem()),
                    None => !AffineLoops::valid_elem(ctx, t),
                }
            });
            if bad_operand || ssa.op(o).results().iter().any(|&v| !AffineLoops::valid_elem(ctx, ssa.value(v).ty())) {
                return false;
            }
            if !ssa.op(o).regions().is_empty() && name != "affine.for" {
                return false;
            }
            if name == "vector.transfer_read" || name == "vector.transfer_write" {
                return false;
            }
            if name == "affine.load" || name == "affine.store" {
                let Some((memref, ..)) = self.access(ctx, o) else { return false };
                if Shaped::vector(ctx.elem(ssa.value(memref).ty()), ctx).is_some() {
                    return false;
                }
                if let Some(d) = dim.as_deref_mut() {
                    let Some(this) = self.contiguous(ctx, iv, o) else { return false };
                    if this != -1 {
                        if *d != -1 && *d != this {
                            return false;
                        }
                        *d = this;
                    }
                }
            }
        }
        true
    }

    /// 迭代参数 `pos` 是受支持的归约时给出（归约值, 合并 op, 种类）（MLIR `matchReduction` + `getSupportedReduction`）
    pub(crate) fn reduction(&self, l: OpId, pos: usize) -> Option<(ValueId, OpId, Kind)> {
        let ssa = self.ssa;
        let body = self.body(l);
        let args = &ssa.block(body).args()[1..];
        let carried = *args.get(pos)?;
        let [u] = ssa.value(carried).uses() else { return None };
        let comb = u.op;
        let ops = ssa.op(comb).operands();
        if ops.len() != 2 {
            return None;
        }
        let reduced = if ops[0] == carried { ops[1] } else { ops[0] };
        if self.depends_on(reduced, args, l, &mut BTreeSet::new()) {
            return None;
        }
        if ssa.op(comb).parent_op() != Some(l) || ssa.op(comb).results().len() != 1 || !self.cx.dialects().is_free(self.cx.ctx(), ssa, comb) {
            return None;
        }
        let r = ssa.op(comb).results()[0];
        let [next] = ssa.value(r).uses() else { return None };
        if !ssa.op(next.op).is::<mlirformat::dialects::affine::YieldOp>() || next.index as usize != pos {
            return None;
        }
        Some((reduced, comb, self.combine.of(ssa, comb)?))
    }

    /// `v` 在 `l` 里的后向切片含迭代参数 `args`
    fn depends_on(&self, v: ValueId, args: &[ValueId], l: OpId, seen: &mut BTreeSet<ValueId>) -> bool {
        if args.contains(&v) {
            return true;
        }
        if !seen.insert(v) {
            return false;
        }
        let Some(d) = self.ssa.value(v).defining_op() else { return false };
        if !self.defined_inside(v, l) {
            return false;
        }
        let mut operands: Vec<ValueId> = self.ssa.op(d).operands().to_vec();
        for o in self.ssa.op(d).preorder().skip(1) {
            operands.extend_from_slice(self.ssa.op(o).operands());
        }
        operands.into_iter().any(|x| self.depends_on(x, args, l, seen))
    }

    /// 循环可并行时给出各迭代参数的归约（MLIR `isLoopParallel`）
    pub(crate) fn parallel(&self, ctx: &Context, l: OpId, reductions: bool) -> Option<Vec<Reduction>> {
        let f = self.ssa.op(l).get::<affine::ForOp>()?;
        let n = f.inits.len();
        if n > 0 && !reductions {
            return None;
        }
        let mut reds = Vec::with_capacity(n);
        for i in 0..n {
            reds.push(Reduction { kind: self.reduction(l, i)?.2 });
        }
        self.memory_parallel(ctx, l).then_some(reds)
    }

    /// `v` 是在 `l` 之内分配的 memref
    fn locally_allocated(&self, v: ValueId, l: OpId) -> bool {
        let Some(d) = self.ssa.value(v).defining_op() else { return false };
        self.single_alloc(d, Some(v)) && self.is_proper_ancestor(l, d)
    }

    /// op 的副作用只有一项分配（`on` 给出时还要是分配那个值）
    fn single_alloc(&self, o: OpId, on: Option<ValueId>) -> bool {
        match self.cx.dialects().effects(self.cx.ctx(), self.ssa, o).as_deref() {
            Some([e]) => e.kind == AccessKind::Alloc && on.is_none_or(|v| e.addr == Some(v)),
            _ => false,
        }
    }

    /// 循环各次迭代的读写互不依赖（MLIR `isLoopMemoryParallel`）
    fn memory_parallel(&self, ctx: &Context, l: OpId) -> bool {
        let ssa = self.ssa;
        let mut accesses = Vec::new();
        for o in ssa.op(l).preorder() {
            match ssa.op(o).name() {
                "affine.load" | "affine.store" => {
                    let Some(a) = self.access(ctx, o) else { return false };
                    if !self.locally_allocated(a.0, l) {
                        accesses.push(o);
                    }
                }
                "affine.for" | "affine.yield" | "affine.if" => {}
                _ => {
                    if !self.single_alloc(o, None) && !self.cx.dialects().is_free(self.cx.ctx(), ssa, o) {
                        return false;
                    }
                }
            }
        }
        let deps = Deps { an: self, l };
        for (i, &a) in accesses.iter().enumerate() {
            for &b in &accesses[i..] {
                if deps.may_depend(a, b) {
                    return false;
                }
            }
        }
        true
    }
}
