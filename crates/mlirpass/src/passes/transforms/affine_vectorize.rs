//! `AffineVectorize`：affine 循环的超向量化（对应 MLIR 的 `-affine-super-vectorize`）。
//!
//! 同上游的做法：
//! - 先找"可并行"的 `affine.for`：没有迭代参数（或开了 `vectorize-reductions` 且迭代参数都是受支持的归约），
//!   体内只有 affine 读写 / 无副作用的 op / 分配，读写之间没有跨这一层的依赖（保守判定，见 [`Deps`]）。
//! - 按向量维数 n 匹配 n 层嵌套的模式 `For(For(..))`：每层要求循环可并行、体可向量化（无 `affine.if`、
//!   元素类型合法、只有 for/if 带 region、无 transfer、读写沿该层下标连续），并与 `test-fastest-varying` 对上。
//! - 匹配按相交分桶，每桶依次尝试（后序：内层先），第一个成功的就停。
//! - 向量化一个嵌套：先序遍历，在原根之后建新的循环嵌套（向量层步长乘向量长度），`affine.load` / `affine.store`
//!   变成 `vector.transfer_read` / `transfer_write`，常量变 splat，循环外的标量广播，其余 op 加宽成向量；
//!   归约循环的结果做 `vector.reduction`；失败时删掉新建的嵌套、原样保留。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AffineExpr, AffineMap, ApFloat, ApInt, Attribute, BlockId, Const, Dim, OpId, Scalar, ShapedKind, Str, Type, ValueId};
use mlirformat::dialects::{affine, arith, ub, vector};
use mlirformat::{At, Def, Exec, Mapping, SsaCfg};

use crate::{Behaviors, EffectKind, Pass, PassCx, PassError, Rewriter};

/// 超向量化
pub struct AffineVectorize {
    sizes: Vec<i64>,
    fastest: Vec<i64>,
    reductions: bool,
    behaviors: Behaviors,
}

impl AffineVectorize {
    /// 虚拟向量长度 `sizes`（每维一个）
    pub fn new(sizes: Vec<i64>) -> Self {
        Self { sizes, fastest: Vec::new(), reductions: false, behaviors: Behaviors::upstream() }
    }

    /// 各向量维要对应的 memref 维（从最内维往外数，0 为最内维；`test-fastest-varying`）
    pub fn fastest_varying(mut self, dims: Vec<i64>) -> Self {
        self.fastest = dims;
        self
    }

    /// 向量化归约循环（`vectorize-reductions`，只支持一维）
    pub fn reductions(mut self, on: bool) -> Self {
        self.reductions = on;
        self
    }
}

impl Pass for AffineVectorize {
    fn name(&self) -> &str {
        "affine-super-vectorize"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        if !self.fastest.is_empty() && self.fastest.len() != self.sizes.len() {
            return Err(PassError::new(self.name(), "Fastest varying pattern specified with different size than the vector size."));
        }
        if self.reductions && self.sizes.len() != 1 {
            return Err(PassError::new(self.name(), "Vectorizing reductions is supported only for 1-D vectors."));
        }
        if self.sizes.iter().any(|&s| s <= 0) {
            return Err(PassError::new(self.name(), "Vectorization factor must be greater than zero."));
        }
        if self.sizes.is_empty() || self.sizes.len() > 3 {
            return Ok(());
        }
        let funcs: Vec<OpId> = ssa.op_ref(root).preorder().filter(|&o| ssa.op_ref(o).name() == "func.func").collect();
        for f in funcs {
            self.vectorize_func(cx, ssa, f);
        }
        Ok(())
    }
}

impl AffineVectorize {
    fn vectorize_func(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, func: OpId) {
        let an = Analysis { cx, ssa, behaviors: &self.behaviors };
        let mut parallel = BTreeSet::new();
        let mut reductions: BTreeMap<OpId, Vec<Reduction>> = BTreeMap::new();
        for l in ssa.op_ref(func).postorder() {
            if !ssa.op_ref(l).is::<affine::ForOp>() {
                continue;
            }
            if let Some(reds) = an.parallel(l, self.reductions) {
                parallel.insert(l);
                if !reds.is_empty() {
                    reductions.insert(l, reds);
                }
            }
        }
        let fastest = |i: usize| self.fastest.get(i).copied().unwrap_or(-1);
        let pattern = Pattern { an: &an, parallel: &parallel, fastest: &fastest, depth: self.sizes.len() };
        let matches = pattern.matches(func, 0, None);
        let buckets = buckets(ssa, matches);
        for bucket in buckets {
            for m in bucket {
                let mut loop_dim = BTreeMap::new();
                m.assign(0, &mut loop_dim);
                let mut v = Vectorizer::new(cx, ssa, &self.behaviors, &self.sizes, &loop_dim, &reductions);
                if v.nest(m.op) {
                    break;
                }
            }
        }
    }
}

// ---- 分析 ----

/// 只读的分析
struct Analysis<'r, 's, 'a> {
    cx: PassCx<'r>,
    ssa: &'s SsaCfg<'a>,
    behaviors: &'r Behaviors,
}

/// 一个归约：迭代参数的序号与种类
#[derive(Debug, Clone, Copy)]
struct Reduction {
    kind: Kind,
}

/// 归约种类（MLIR 的 `AtomicRMWKind` 中可向量化的那些）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    AddF,
    MulF,
    AddI,
    MulI,
    AndI,
    OrI,
    XOrI,
    MinimumF,
    MaximumF,
    MinNumF,
    MaxNumF,
    MinSI,
    MaxSI,
    MinUI,
    MaxUI,
}

impl Kind {
    fn of(name: &str) -> Option<Self> {
        Some(match name {
            "arith.addf" => Kind::AddF,
            "arith.mulf" => Kind::MulF,
            "arith.addi" => Kind::AddI,
            "arith.muli" => Kind::MulI,
            "arith.andi" => Kind::AndI,
            "arith.ori" => Kind::OrI,
            "arith.xori" => Kind::XOrI,
            "arith.minimumf" => Kind::MinimumF,
            "arith.maximumf" => Kind::MaximumF,
            "arith.minnumf" => Kind::MinNumF,
            "arith.maxnumf" => Kind::MaxNumF,
            "arith.minsi" => Kind::MinSI,
            "arith.maxsi" => Kind::MaxSI,
            "arith.minui" => Kind::MinUI,
            "arith.maxui" => Kind::MaxUI,
            _ => return None,
        })
    }

    /// `vector.reduction` 的 `#vector.kind`
    fn vector_kind(self) -> &'static str {
        match self {
            Kind::AddF | Kind::AddI => "add",
            Kind::MulF | Kind::MulI => "mul",
            Kind::AndI => "and",
            Kind::OrI => "or",
            Kind::XOrI => "xor",
            Kind::MinimumF => "minimumf",
            Kind::MaximumF => "maximumf",
            Kind::MinNumF => "minnumf",
            Kind::MaxNumF => "maxnumf",
            Kind::MinSI => "minsi",
            Kind::MaxSI => "maxsi",
            Kind::MinUI => "minui",
            Kind::MaxUI => "maxui",
        }
    }

    /// 单位元（MLIR `getIdentityValueAttr`）
    fn identity(self, ty: &Type<'_>) -> Option<Scalar> {
        if let Type::Float(k) = ty {
            let f = |x: f64| ApFloat::from_f64(*k, x).map(Scalar::Float);
            return match self {
                Kind::AddF => Scalar::zero(ty),
                Kind::MulF => f(1.0),
                Kind::MaximumF => f(f64::NEG_INFINITY),
                Kind::MinimumF => f(f64::INFINITY),
                Kind::MaxNumF => f(-f64::NAN),
                Kind::MinNumF => f(f64::NAN),
                _ => None,
            };
        }
        let (w, _) = ty.int_width()?;
        let i = |v: ApInt| Some(Scalar::Int(v));
        match self {
            Kind::AddI | Kind::MaxUI | Kind::OrI | Kind::XOrI => i(ApInt::zero(w)),
            Kind::AndI | Kind::MinUI => i(ApInt::all_ones(w)),
            Kind::MaxSI => i(ApInt::signed_min(w)),
            Kind::MinSI => i(ApInt::signed_max(w)),
            Kind::MulI => i(ApInt::new(w, 1)),
            _ => None,
        }
    }
}

/// 向量元素类型合法（整数、`index`、浮点）
fn valid_elem(ty: &Type<'_>) -> bool {
    matches!(ty, Type::Integer { .. } | Type::Index | Type::Float(_))
}

fn shaped_kind(ty: &Type<'_>) -> Option<ShapedKind> {
    ty.shaped().map(|s| s.kind)
}

impl<'r, 's, 'a> Analysis<'r, 's, 'a> {
    fn ssa(&self) -> &'s SsaCfg<'a> {
        self.ssa
    }

    /// 循环体（唯一的块）
    fn body(&self, l: OpId) -> BlockId {
        self.ssa.region_ref(self.ssa.op_ref(l).region(0)).blocks()[0]
    }

    /// 循环的归纳变量
    fn iv(&self, l: OpId) -> ValueId {
        self.ssa.block(self.body(l)).args()[0]
    }

    /// `v` 是某个 `affine.for` 的归纳变量时给出那个循环
    fn iv_owner(&self, v: ValueId) -> Option<OpId> {
        let Def::Arg(b, 0) = self.ssa.value(v).def() else { return None };
        let o = self.ssa.block(b).parent_op()?;
        self.ssa.op_ref(o).is::<affine::ForOp>().then_some(o)
    }

    /// `a` 是 `b` 的祖先（不含自身）
    fn is_proper_ancestor(&self, a: OpId, b: OpId) -> bool {
        self.ssa.op_ref(b).ancestors().any(|x| x == a)
    }

    /// 值定义在 op `l` 之内
    fn defined_inside(&self, v: ValueId, l: OpId) -> bool {
        let at = match self.ssa.value(v).def() {
            Def::Result(o, _) => o,
            Def::Arg(b, _) => match self.ssa.block(b).parent_op() {
                Some(o) if o == l => return true,
                Some(o) => o,
                None => return false,
            },
            Def::Forward => return false,
        };
        at == l || self.is_proper_ancestor(l, at)
    }

    /// 把下标值经 `affine.apply` 链展开成叶子值上的表达式（叶子记在 `leaves`，表达式里写成 `d<叶子序号>`）
    fn compose(&self, v: ValueId, leaves: &mut Vec<ValueId>) -> AffineExpr {
        if let Some(d) = self.ssa.value(v).defining_op() {
            if let Some(c) = self.ssa.op_ref(d).get::<arith::Constant>()
                && matches!(c.result, Type::Index)
                && let Ok(n) = c.value.int()
                && let Ok(n) = i64::try_from(n)
            {
                return AffineExpr::Const(n);
            }
            if let Some(a) = self.ssa.op_ref(d).get::<affine::ApplyOp>()
                && let Ok(m) = AffineMap::try_from(&a.map)
                && m.results.len() == 1
            {
                let nd = m.dims as usize;
                let ops: Vec<AffineExpr> = a.map_operands.iter().map(|&o| self.compose(o, leaves)).collect();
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
    fn invariant(&self, iv: ValueId, index: ValueId) -> bool {
        let mut leaves = Vec::new();
        let e = self.compose(index, &mut leaves);
        let Some(p) = leaves.iter().position(|&x| x == iv) else { return true };
        !e.simplify(leaves.len() as u32, 0).is_function_of_dim(p as u32)
    }

    /// 读写的（memref, map, map 操作数）
    fn access(&self, o: OpId) -> Option<(ValueId, AffineMap, Vec<ValueId>, bool)> {
        if let Some(l) = self.ssa.op_ref(o).get::<affine::LoadOp>() {
            return Some((l.memref, AffineMap::try_from(&l.map).ok()?, l.indices, false));
        }
        if let Some(s) = self.ssa.op_ref(o).get::<affine::StoreOp>() {
            return Some((s.memref, AffineMap::try_from(&s.map).ok()?, s.indices, true));
        }
        None
    }

    /// 读写沿 `iv` 连续：至多一个 memref 维随 `iv` 变。给出那一维（从最内维往外数），都不变时 `-1`
    /// （MLIR `isContiguousAccess`）
    fn contiguous(&self, iv: ValueId, o: OpId) -> Option<i64> {
        let (memref, map, operands, _) = self.access(o)?;
        let ty = self.ssa.value(memref).ty();
        let s = ty.shaped()?;
        if s.layout().is_some_and(|l| !l.is_identity_map()) {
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
                if !self.invariant(iv, v) {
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
    fn vectorizable(&self, l: OpId, mut dim: Option<&mut i64>) -> bool {
        let ssa = self.ssa;
        let iv = self.iv(l);
        for o in ssa.op_ref(l).preorder() {
            let name = ssa.op_ref(o).name();
            if name == "affine.if" {
                return false;
            }
            let bad_operand = ssa.op_ref(o).operands().iter().any(|&v| {
                let t = ssa.value(v).ty();
                match shaped_kind(t) {
                    Some(ShapedKind::MemRef) => !valid_elem(t.element_type()),
                    _ => !valid_elem(t),
                }
            });
            if bad_operand || ssa.op_ref(o).results().iter().any(|&v| !valid_elem(ssa.value(v).ty())) {
                return false;
            }
            if !ssa.op_ref(o).regions().is_empty() && name != "affine.for" {
                return false;
            }
            if name == "vector.transfer_read" || name == "vector.transfer_write" {
                return false;
            }
            if name == "affine.load" || name == "affine.store" {
                let Some((memref, ..)) = self.access(o) else { return false };
                if shaped_kind(ssa.value(memref).ty().element_type()) == Some(ShapedKind::Vector) {
                    return false;
                }
                if let Some(d) = dim.as_deref_mut() {
                    let Some(this) = self.contiguous(iv, o) else { return false };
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
    fn reduction(&self, l: OpId, pos: usize) -> Option<(ValueId, OpId, Kind)> {
        let ssa = self.ssa;
        let body = self.body(l);
        let args = &ssa.block(body).args()[1..];
        let carried = *args.get(pos)?;
        let [u] = ssa.value(carried).uses() else { return None };
        let comb = u.op;
        let ops = ssa.op_ref(comb).operands();
        if ops.len() != 2 {
            return None;
        }
        let reduced = if ops[0] == carried { ops[1] } else { ops[0] };
        if self.depends_on(reduced, args, l, &mut BTreeSet::new()) {
            return None;
        }
        if ssa.op_ref(comb).parent_op() != Some(l) || ssa.op_ref(comb).results().len() != 1 || !self.behaviors.effects().is_free(self.cx.ctx(), ssa, comb) {
            return None;
        }
        let r = ssa.op_ref(comb).result(0);
        let [next] = ssa.value(r).uses() else { return None };
        if ssa.op_ref(next.op).name() != "affine.yield" || next.index as usize != pos {
            return None;
        }
        Some((reduced, comb, Kind::of(ssa.op_ref(comb).name())?))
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
        let mut operands: Vec<ValueId> = self.ssa.op_ref(d).operands().to_vec();
        for o in self.ssa.op_ref(d).preorder().skip(1) {
            operands.extend_from_slice(self.ssa.op_ref(o).operands());
        }
        operands.into_iter().any(|x| self.depends_on(x, args, l, seen))
    }

    /// 循环可并行时给出各迭代参数的归约（MLIR `isLoopParallel`）
    fn parallel(&self, l: OpId, reductions: bool) -> Option<Vec<Reduction>> {
        let f = self.ssa.op_ref(l).get::<affine::ForOp>()?;
        let n = f.inits.len();
        if n > 0 && !reductions {
            return None;
        }
        let mut reds = Vec::with_capacity(n);
        for i in 0..n {
            reds.push(Reduction { kind: self.reduction(l, i)?.2 });
        }
        self.memory_parallel(l).then_some(reds)
    }

    /// `v` 是在 `l` 之内分配的 memref
    fn locally_allocated(&self, v: ValueId, l: OpId) -> bool {
        let Some(d) = self.ssa.value(v).defining_op() else { return false };
        self.single_alloc(d, Some(v)) && self.is_proper_ancestor(l, d)
    }

    /// op 的副作用只有一项分配（`on` 给出时还要是分配那个值）
    fn single_alloc(&self, o: OpId, on: Option<ValueId>) -> bool {
        match self.behaviors.effects().of(self.cx.ctx(), self.ssa, o).as_deref() {
            Some([e]) => e.kind == EffectKind::Alloc && on.is_none_or(|v| e.on == Some(v)),
            _ => false,
        }
    }

    /// 循环各次迭代的读写互不依赖（MLIR `isLoopMemoryParallel`）
    fn memory_parallel(&self, l: OpId) -> bool {
        let ssa = self.ssa;
        let mut accesses = Vec::new();
        for o in ssa.op_ref(l).preorder() {
            match ssa.op_ref(o).name() {
                "affine.load" | "affine.store" => {
                    let Some(a) = self.access(o) else { return false };
                    if !self.locally_allocated(a.0, l) {
                        accesses.push(o);
                    }
                }
                "affine.for" | "affine.yield" | "affine.if" => {}
                _ => {
                    if !self.single_alloc(o, None) && !self.behaviors.effects().is_free(self.cx.ctx(), ssa, o) {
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

/// 两次读写之间跨循环 `l` 的依赖（保守：判不了就当有）
///
/// 下标展开成叶子值上的仿射式。定义在 `l` 之外的叶子两边共用；`l` 及其内层的归纳变量等两边各一份。
/// 某一维的差恒为非零常数、或 GCD 判定无整数解时无依赖；某一维的差恰为 `c·(iv_src − iv_dst)` 时依赖不跨 `l` 的迭代。
struct Deps<'q, 'r, 's, 'a> {
    an: &'q Analysis<'r, 's, 'a>,
    l: OpId,
}

impl Deps<'_, '_, '_, '_> {
    fn may_depend(&self, a: OpId, b: OpId) -> bool {
        let an = self.an;
        let (Some((ma, map_a, ops_a, wa)), Some((mb, map_b, ops_b, wb))) = (an.access(a), an.access(b)) else { return true };
        if ma != mb || (!wa && !wb) {
            return false;
        }
        let mut leaves = Vec::new();
        let ea = self.exprs(&map_a, &ops_a, &mut leaves);
        let eb = self.exprs(&map_b, &ops_b, &mut leaves);
        if ea.len() != eb.len() {
            return true;
        }
        let n = leaves.len();
        // 变量：叶子 i 在 src 中为 i，在 dst 中若是私有的则为 n + i
        let private: Vec<bool> = leaves.iter().map(|&v| an.defined_inside(v, self.l)).collect();
        let iv = an.iv(self.l);
        let ivp = leaves.iter().position(|&v| v == iv);
        let mut not_carried = false;
        for (x, y) in ea.iter().zip(&eb) {
            let (Some((fx, lx)), Some((fy, ly))) = (x.flatten(n as u32, 0), y.flatten(n as u32, 0)) else { continue };
            if lx != 0 || ly != 0 {
                continue;
            }
            let mut coef = vec![0i64; 2 * n];
            for i in 0..n {
                coef[i] += fx[i];
                let j = if private[i] { n + i } else { i };
                coef[j] -= fy[i];
            }
            let c = fx[n] - fy[n];
            let g = coef.iter().fold(0u64, |g, &k| AffineExpr::gcd(g, k.unsigned_abs()));
            if g == 0 {
                if c != 0 {
                    return false;
                }
                continue;
            }
            if c % (g as i64) != 0 {
                return false;
            }
            if let Some(p) = ivp
                && c == 0
                && coef.iter().enumerate().all(|(k, &v)| v == 0 || k == p || k == n + p)
                && coef[p] != 0
                && coef[p] == -coef[n + p]
            {
                not_carried = true;
            }
        }
        !not_carried
    }

    fn exprs(&self, m: &AffineMap, ops: &[ValueId], leaves: &mut Vec<ValueId>) -> Vec<AffineExpr> {
        let nd = m.dims as usize;
        let es: Vec<AffineExpr> = ops.iter().map(|&o| self.an.compose(o, leaves)).collect();
        if es.len() < nd {
            return Vec::new();
        }
        m.results.iter().map(|r| r.replace(&es[..nd], &es[nd..])).collect()
    }
}

// ---- 模式匹配 ----

/// `For(filter, For(filter, ..))`
struct Pattern<'p, 'r, 's, 'a> {
    an: &'p Analysis<'r, 's, 'a>,
    parallel: &'p BTreeSet<OpId>,
    fastest: &'p dyn Fn(usize) -> i64,
    depth: usize,
}

/// 一个匹配：循环与它匹配上的内层
struct Match {
    op: OpId,
    children: Vec<Match>,
}

impl Match {
    /// 向量维分配：第 `d` 层的循环对应向量第 `d` 维（MLIR `analyzeProfitability` 的简单策略）
    fn assign(&self, d: usize, out: &mut BTreeMap<OpId, usize>) {
        for c in &self.children {
            c.assign(d + 1, out);
        }
        out.insert(self.op, d);
    }
}

impl Pattern<'_, '_, '_, '_> {
    fn filter(&self, l: OpId, level: usize) -> bool {
        if !self.parallel.contains(&l) {
            return false;
        }
        let mut dim = -1;
        if !self.an.vectorizable(l, Some(&mut dim)) {
            return false;
        }
        let f = (self.fastest)(level);
        dim == -1 || f == -1 || dim == f
    }

    /// 在 `scope` 里（后序，跳过 `skip` 自身）匹配第 `level` 层起的模式
    fn matches(&self, scope: OpId, level: usize, skip: Option<OpId>) -> Vec<Match> {
        let ssa = self.an.ssa();
        let mut out = Vec::new();
        for o in ssa.op_ref(scope).postorder() {
            if Some(o) == skip || !ssa.op_ref(o).is::<affine::ForOp>() || !self.filter(o, level) {
                continue;
            }
            if level + 1 == self.depth {
                out.push(Match { op: o, children: Vec::new() });
                continue;
            }
            let children = self.matches(o, level + 1, Some(o));
            if !children.is_empty() {
                out.push(Match { op: o, children });
            }
        }
        out
    }
}

/// 匹配按根相交分桶（MLIR `computeIntersectionBuckets`）
fn buckets(ssa: &SsaCfg<'_>, matches: Vec<Match>) -> Vec<Vec<Match>> {
    let mut roots: Vec<OpId> = Vec::new();
    let mut out: Vec<Vec<Match>> = Vec::new();
    let anc = |a: OpId, b: OpId| a == b || ssa.op_ref(b).ancestors().any(|x| x == a);
    for m in matches {
        let hit = (0..out.len()).find(|&i| anc(roots[i], m.op) || anc(m.op, roots[i]));
        match hit {
            Some(i) => {
                if anc(m.op, roots[i]) {
                    roots[i] = m.op;
                }
                out[i].push(m);
            }
            None => {
                roots.push(m.op);
                out.push(vec![m]);
            }
        }
    }
    out
}

// ---- 向量化 ----

/// 插入点：某 op 之前，或块末尾
#[derive(Debug, Clone, Copy)]
enum Cursor {
    Before(OpId),
    End(BlockId),
}

impl Cursor {
    fn at(self) -> At {
        match self {
            Cursor::Before(o) => At::Before(o),
            Cursor::End(b) => At::End(b),
        }
    }

    fn block(self, ssa: &SsaCfg<'_>) -> Option<BlockId> {
        match self {
            Cursor::Before(o) => ssa.op_ref(o).parent_block(),
            Cursor::End(b) => Some(b),
        }
    }

    /// 块首
    fn start(ssa: &SsaCfg<'_>, b: BlockId) -> Self {
        ssa.block(b).first_op().map_or(Cursor::End(b), Cursor::Before)
    }

    /// 紧跟 `o` 之后
    fn after(ssa: &SsaCfg<'_>, o: OpId) -> Self {
        match ssa.op_ref(o).next() {
            Some(n) => Cursor::Before(n),
            None => Cursor::End(ssa.op_ref(o).parent_block().expect("op 在块里")),
        }
    }
}

struct Vectorizer<'v, 's, 'a> {
    rw: Rewriter<'s, 'a>,
    cx: PassCx<'v>,
    behaviors: &'v Behaviors,
    sizes: &'v [i64],
    loop_dim: &'v BTreeMap<OpId, usize>,
    reductions: &'v BTreeMap<OpId, Vec<Reduction>>,
    /// 新建的向量循环 → 向量维
    vec_loop_dim: BTreeMap<OpId, usize>,
    op_vec: BTreeMap<OpId, OpId>,
    val_vec: BTreeMap<ValueId, ValueId>,
    val_scalar: BTreeMap<ValueId, ValueId>,
    loop_results: Vec<(ValueId, ValueId)>,
    masks: BTreeMap<OpId, ValueId>,
    /// 建在新嵌套之外、用到新循环结果的 op（失败时一并删掉）
    outside: Vec<OpId>,
    at: Cursor,
}

impl<'v, 's, 'a> Vectorizer<'v, 's, 'a> {
    fn new(cx: PassCx<'v>, ssa: &'s mut SsaCfg<'a>, behaviors: &'v Behaviors, sizes: &'v [i64], loop_dim: &'v BTreeMap<OpId, usize>, reductions: &'v BTreeMap<OpId, Vec<Reduction>>) -> Self
    where
        'v: 's,
    {
        let top = ssa.top();
        Self {
            rw: Rewriter::new(ssa, cx.ctx(), cx.dialects(), behaviors),
            cx,
            behaviors,
            sizes,
            loop_dim,
            reductions,
            vec_loop_dim: BTreeMap::new(),
            op_vec: BTreeMap::new(),
            val_vec: BTreeMap::new(),
            val_scalar: BTreeMap::new(),
            loop_results: Vec::new(),
            masks: BTreeMap::new(),
            outside: Vec::new(),
            at: Cursor::End(top),
        }
    }

    fn ssa(&self) -> &SsaCfg<'a> {
        self.rw.ssa()
    }

    fn an(&self) -> Analysis<'v, '_, 'a> {
        Analysis { cx: self.cx, ssa: self.rw.ssa(), behaviors: self.behaviors }
    }

    fn vec_type(&self, elem: &Type<'_>) -> Type<'static> {
        Type::vector(self.sizes, &[], elem.owned())
    }

    fn scalar(&self, v: ValueId) -> ValueId {
        self.val_scalar.get(&v).copied().unwrap_or(v)
    }

    /// 在插入点建 op，返回它
    fn put<T: mlircontext::Op<'a>>(&mut self, t: &T) -> OpId {
        self.rw.create_at(t, self.at.at())
    }

    fn put_value<T: mlircontext::Op<'a>>(&mut self, t: &T) -> ValueId {
        let o = self.put(t);
        self.rw.ssa().op_ref(o).result(0)
    }

    fn register_op(&mut self, old: OpId, new: OpId) {
        self.op_vec.insert(old, new);
        let (a, b) = (self.ssa().op_ref(old).results().to_vec(), self.ssa().op_ref(new).results().to_vec());
        for (x, y) in a.into_iter().zip(b) {
            self.val_vec.insert(x, y);
        }
    }

    /// 向量化以 `root` 为根的嵌套；成功时删掉原嵌套（MLIR `vectorizeLoopNest`）
    fn nest(&mut self, root: OpId) -> bool {
        if !self.an().vectorizable(root, None) {
            return false;
        }
        self.at = Cursor::after(self.ssa(), root);
        let ops: Vec<OpId> = self.ssa().op_ref(root).preorder().collect();
        let ok = ops.into_iter().all(|o| self.one(o));
        if !ok {
            for o in self.outside.clone().into_iter().rev() {
                self.rw.erase(o);
            }
            if let Some(&n) = self.op_vec.get(&root) {
                self.rw.erase(n);
            }
            return false;
        }
        for (old, new) in core::mem::take(&mut self.loop_results) {
            self.rw.replace_all_uses(old, new);
        }
        self.rw.erase(root);
        true
    }

    fn one(&mut self, o: OpId) -> bool {
        let name = String::from(self.ssa().op_ref(o).name());
        match name.as_str() {
            "affine.load" => self.load(o),
            "affine.store" => self.store(o),
            "affine.for" => self.for_(o),
            "affine.yield" => self.yield_(o),
            "arith.constant" => self.constant(o).is_some(),
            "affine.apply" => self.apply(o),
            _ if !self.ssa().op_ref(o).regions().is_empty() => false,
            _ => self.widen(o).is_some(),
        }
    }

    /// 标量常量 → splat 向量常量，建在最内层的向量循环开头（MLIR `vectorizeConstant`）
    fn constant(&mut self, o: OpId) -> Option<ValueId> {
        let c = self.ssa().op_ref(o).get::<arith::Constant>()?;
        if !valid_elem(&c.result) {
            return None;
        }
        let vty = self.vec_type(&c.result);
        let k = Const::try_from(&c.value).ok()?;
        let splat = Const { ty: vty.clone(), values: k.values.clone(), elements: true };
        let ssa = self.ssa();
        let mut b = self.at.block(ssa)?;
        let l = loop {
            let p = ssa.block(b).parent_op()?;
            if self.vec_loop_dim.contains_key(&p) {
                break p;
            }
            b = ssa.op_ref(p).parent_block()?;
        };
        let body = ssa.region_ref(ssa.op_ref(l).region(0)).blocks()[0];
        let saved = self.at;
        self.at = Cursor::start(ssa, body);
        let n = self.put(&arith::Constant { value: Attribute::from(splat), result: vty, ..Default::default() });
        self.register_op(o, n);
        if matches!(c.result, Type::Index) {
            let s = self.put_value(&arith::Constant { value: c.value.clone(), result: Type::Index, ..Default::default() });
            self.val_scalar.insert(self.ssa().op_ref(o).result(0), s);
        }
        self.at = saved;
        Some(self.ssa().op_ref(n).result(0))
    }

    /// `affine.apply` 不向量化，只换成标量替身（MLIR `vectorizeAffineApplyOp`）
    fn apply(&mut self, o: OpId) -> bool {
        let Some(a) = self.ssa().op_ref(o).get::<affine::ApplyOp>() else { return false };
        if a.map_operands.iter().any(|v| self.val_vec.contains_key(v)) {
            return false;
        }
        let map_operands = a.map_operands.iter().map(|&v| self.scalar(v)).collect();
        let n = self.put_value(&affine::ApplyOp { map: a.map.clone(), map_operands, result: Type::Index, ..Default::default() });
        self.val_scalar.insert(self.ssa().op_ref(o).result(0), n);
        true
    }

    /// 操作数的向量替身：已有的、常量 splat、或循环外标量的广播（MLIR `vectorizeOperand`）
    fn operand(&mut self, v: ValueId) -> Option<ValueId> {
        if let Some(&x) = self.val_vec.get(&v) {
            return Some(x);
        }
        let ssa = self.ssa();
        if shaped_kind(ssa.value(v).ty()) == Some(ShapedKind::Vector) {
            return None;
        }
        if let Some(d) = ssa.value(v).defining_op()
            && ssa.op_ref(d).is::<arith::Constant>()
        {
            return self.constant(d);
        }
        if !self.uniform(v) {
            return None;
        }
        let s = self.scalar(v);
        let ssa = self.ssa();
        let at = match ssa.value(s).def() {
            Def::Result(d, _) => Cursor::after(ssa, d),
            Def::Arg(b, _) => Cursor::start(ssa, b),
            Def::Forward => return None,
        };
        let vty = self.vec_type(ssa.value(v).ty());
        let saved = self.at;
        self.at = at;
        let x = self.put_value(&vector::BroadcastOp { source: s, vector: vty, ..Default::default() });
        self.at = saved;
        self.val_vec.insert(v, x);
        Some(x)
    }

    /// 对所有向量化的循环都不变的标量（MLIR `isUniformDefinition`）
    fn uniform(&self, v: ValueId) -> bool {
        let an = self.an();
        if let Some(l) = an.iv_owner(v)
            && !self.loop_dim.contains_key(&l)
        {
            return true;
        }
        if self.loop_dim.keys().any(|&l| self.ssa().op_ref(l).exists() && an.defined_inside(v, l)) {
            return false;
        }
        let t = self.ssa().value(v).ty();
        matches!(t, Type::Integer { .. } | Type::Index | Type::Float(_))
    }

    /// 加宽：同名 op，操作数换成向量、结果类型换成向量（MLIR `widenOp`）
    fn widen(&mut self, o: OpId) -> Option<OpId> {
        let ops = self.ssa().op_ref(o).operands().to_vec();
        let mut map = Mapping::new();
        for v in ops {
            let x = self.operand(v)?;
            map.map_value(v, x);
        }
        let n = self.rw.clone(o, &mut map, self.at.at());
        let results = self.ssa().op_ref(n).results().to_vec();
        for r in results {
            let ty = self.vec_type(self.ssa().value(r).ty());
            self.rw.set_result_type(n, r, ty);
        }
        self.register_op(o, n);
        Some(n)
    }

    /// 读写的下标：map 非恒等时每个结果一个 `affine.apply`（MLIR `computeMemoryOpIndices`）
    fn indices(&mut self, map: &Attribute<'static>, operands: &[ValueId], rank: usize, is_load: bool) -> Option<Vec<ValueId>> {
        let m = AffineMap::try_from(map).ok()?;
        let ops: Vec<ValueId> = operands.iter().map(|&v| self.scalar(v)).collect();
        if m == AffineMap::identity(rank as u32) {
            return Some(ops);
        }
        if is_load && ops.iter().any(|&v| self.ssa().value(v).defining_op().is_some_and(|d| self.ssa().op_ref(d).is::<affine::ApplyOp>())) {
            return None;
        }
        let mut out = Vec::with_capacity(m.results.len());
        for r in &m.results {
            let single = AffineMap { dims: m.dims, syms: m.syms, results: vec![r.clone()] };
            out.push(self.put_value(&affine::ApplyOp { map: Attribute::from(&single), map_operands: ops.clone(), result: Type::Index, ..Default::default() }));
        }
        Some(out)
    }

    /// 某个向量循环的归纳变量驱动了不止一个下标（MLIR `isIVMappedToMultipleIndices`）
    fn iv_drives_many(&self, indices: &[ValueId]) -> bool {
        let an = self.an();
        self.vec_loop_dim.keys().any(|&l| {
            let iv = an.iv(l);
            indices.iter().filter(|&&i| !an.invariant(iv, i)).count() > 1
        })
    }

    /// 置换映射：包住插入点的各向量循环 → 它驱动的下标（MLIR `makePermutationMap`）
    fn permutation(&self, indices: &[ValueId]) -> Option<AffineMap> {
        let ssa = self.ssa();
        let an = self.an();
        let b = self.at.block(ssa)?;
        let enclosing: Vec<(OpId, usize)> = ssa.block(b).parent_op().into_iter().flat_map(|p| core::iter::once(p).chain(ssa.op_ref(p).ancestors())).filter_map(|o| self.vec_loop_dim.get(&o).map(|&d| (o, d))).collect();
        if enclosing.is_empty() {
            return None;
        }
        let mut perm = vec![AffineExpr::Const(0); enclosing.len()];
        for &(l, d) in &enclosing {
            let iv = an.iv(l);
            for (i, &x) in indices.iter().enumerate() {
                if !an.invariant(iv, x) {
                    *perm.get_mut(d)? = AffineExpr::Dim(i as u32);
                }
            }
        }
        Some(AffineMap { dims: indices.len() as u32, syms: 0, results: perm })
    }

    /// `in_bounds`：恒为广播、或 memref 该维静态且是向量长度的倍数（MLIR `computeInBoundsFromPermutationMap`）
    fn in_bounds(&self, perm: &AffineMap, memref: &Type<'_>) -> Attribute<'static> {
        let shape = memref.shape().unwrap_or(&[]);
        let v = perm
            .results
            .iter()
            .zip(self.sizes)
            .map(|(e, &n)| {
                Attribute::Bool(match e {
                    AffineExpr::Dim(d) => matches!(shape.get(*d as usize), Some(Dim::Static(k)) if k % n == 0),
                    AffineExpr::Const(_) => true,
                    _ => false,
                })
            })
            .collect();
        Attribute::Array(v)
    }

    fn load(&mut self, o: OpId) -> bool {
        let Some(l) = self.ssa().op_ref(o).get::<affine::LoadOp>() else { return false };
        let mty = self.ssa().value(l.memref).ty().owned();
        let rank = mty.shape().map_or(0, |s| s.len());
        let Some(indices) = self.indices(&l.map, &l.indices, rank, true) else { return false };
        if self.iv_drives_many(&indices) {
            return false;
        }
        let Some(perm) = self.permutation(&indices) else { return false };
        let elem = mty.element_type().owned();
        let vty = self.vec_type(&elem);
        let in_bounds = self.in_bounds(&perm, &mty);
        let padding = self.put_value(&ub::PoisonOp { result: elem, ..Default::default() });
        let n = self.put(&vector::TransferReadOp { base: l.memref, indices, padding, permutation_map: Attribute::from(&perm), in_bounds, vector: vty, ..Default::default() });
        self.register_op(o, n);
        true
    }

    fn store(&mut self, o: OpId) -> bool {
        let Some(s) = self.ssa().op_ref(o).get::<affine::StoreOp>() else { return false };
        let Some(value) = self.operand(s.value) else { return false };
        let mty = self.ssa().value(s.memref).ty().owned();
        let rank = mty.shape().map_or(0, |s| s.len());
        let Some(indices) = self.indices(&s.map, &s.indices, rank, false) else { return false };
        if self.iv_drives_many(&indices) {
            return false;
        }
        let Some(perm) = self.permutation(&indices) else { return false };
        if perm.results.iter().any(|e| matches!(e, AffineExpr::Const(_))) {
            return false;
        }
        let in_bounds = self.in_bounds(&perm, &mty);
        let n = self.put(&vector::TransferWriteOp { value_to_store: value, base: s.memref, indices, permutation_map: Attribute::from(&perm), in_bounds, ..Default::default() });
        self.op_vec.insert(o, n);
        true
    }

    /// 归约种类 `k` 在类型 `ty` 上的单位元常量
    fn identity_const(k: Kind, ty: &Type<'_>, splat: Option<&Type<'static>>) -> Option<Attribute<'static>> {
        let s = k.identity(ty)?;
        let c = match splat {
            Some(v) => Const { ty: v.clone(), values: vec![s], elements: true },
            None => Const { ty: ty.owned(), values: vec![s], elements: false },
        };
        Some(Attribute::from(c))
    }

    /// `v` 是种类 `k` 的单位元常量（MLIR `isNeutralElementConst`）
    fn is_neutral(&self, k: Kind, v: ValueId) -> bool {
        let ssa = self.ssa();
        let Some(c) = ssa.value(v).defining_op().and_then(|d| ssa.op_ref(d).get::<arith::Constant>()) else { return false };
        let Some(id) = Self::identity_const(k, &c.result, None) else { return false };
        match (Const::try_from(&c.value), Const::try_from(&id)) {
            (Ok(a), Ok(b)) => a.values == b.values,
            _ => false,
        }
    }

    /// `lhs ⊕ rhs`（MLIR `arith::getReductionOp`）
    fn combine(&mut self, k: Kind, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ssa().value(lhs).ty().owned();
        match k {
            Kind::AddF => self.put_value(&arith::AddF { lhs, rhs, result, ..Default::default() }),
            Kind::MulF => self.put_value(&arith::MulF { lhs, rhs, result, ..Default::default() }),
            Kind::AddI => self.put_value(&arith::AddI { lhs, rhs, result, ..Default::default() }),
            Kind::MulI => self.put_value(&arith::MulI { lhs, rhs, result, ..Default::default() }),
            Kind::AndI => self.put_value(&arith::AndI { lhs, rhs, result, ..Default::default() }),
            Kind::OrI => self.put_value(&arith::OrI { lhs, rhs, result, ..Default::default() }),
            Kind::XOrI => self.put_value(&arith::XOrI { lhs, rhs, result, ..Default::default() }),
            Kind::MinimumF => self.put_value(&arith::MinimumF { lhs, rhs, result, ..Default::default() }),
            Kind::MaximumF => self.put_value(&arith::MaximumF { lhs, rhs, result, ..Default::default() }),
            Kind::MinNumF => self.put_value(&arith::MinNumF { lhs, rhs, result, ..Default::default() }),
            Kind::MaxNumF => self.put_value(&arith::MaxNumF { lhs, rhs, result, ..Default::default() }),
            Kind::MinSI => self.put_value(&arith::MinSI { lhs, rhs, result, ..Default::default() }),
            Kind::MaxSI => self.put_value(&arith::MaxSI { lhs, rhs, result, ..Default::default() }),
            Kind::MinUI => self.put_value(&arith::MinUI { lhs, rhs, result, ..Default::default() }),
            Kind::MaxUI => self.put_value(&arith::MaxUI { lhs, rhs, result, ..Default::default() }),
        }
    }

    /// MLIR `vectorizeAffineForOp`
    fn for_(&mut self, o: OpId) -> bool {
        let Some(f) = self.ssa().op_ref(o).get::<affine::ForOp>() else { return false };
        let dim = self.loop_dim.get(&o).copied();
        let step = f.step_value();
        if dim.is_some() && !f.inits.is_empty() && step != 1 {
            return false;
        }
        let new_step = dim.map_or(step, |d| step * self.sizes[d]);
        let reds: Vec<Reduction> = match dim {
            Some(_) if !f.inits.is_empty() => match self.reductions.get(&o) {
                Some(r) if r.len() == f.inits.len() => r.clone(),
                _ => return false,
            },
            _ => Vec::new(),
        };
        let mut inits = Vec::with_capacity(f.inits.len());
        if dim.is_none() {
            for &v in &f.inits {
                let Some(x) = self.operand(v) else { return false };
                inits.push(x);
            }
        } else {
            for (r, &v) in reds.iter().zip(&f.inits) {
                let ty = self.ssa().value(v).ty().owned();
                if !valid_elem(&ty) {
                    return false;
                }
                let vty = self.vec_type(&ty);
                let Some(value) = Self::identity_const(r.kind, &ty, Some(&vty)) else { return false };
                inits.push(self.put_value(&arith::Constant { value, result: vty, ..Default::default() }));
            }
        }
        let types: Vec<Type<'static>> = inits.iter().map(|&v| self.ssa().value(v).ty().owned()).collect();
        let lower_bound_operands = f.lower_bound_operands.iter().map(|&v| self.scalar(v)).collect();
        let upper_bound_operands = f.upper_bound_operands.iter().map(|&v| self.scalar(v)).collect();
        let n = self.put(&affine::ForOp {
            lower_bound_operands,
            upper_bound_operands,
            inits: inits.clone(),
            lower_bound_map: f.lower_bound_map.clone(),
            upper_bound_map: f.upper_bound_map.clone(),
            step: Attribute::Int { lit: Str::from(alloc::format!("{new_step}")), ty: Some(Type::Index) },
            results: types.clone(),
            ..Default::default()
        });
        let r = self.ssa().op_ref(n).region(0);
        let body = self.rw.add_block(r);
        let iv = self.rw.add_arg(body, Type::Index);
        let args: Vec<ValueId> = types.iter().map(|t| self.rw.add_arg(body, t.clone())).collect();
        self.register_op(o, n);
        let old_body = self.an().body(o);
        let old_args = self.ssa().block(old_body).args().to_vec();
        self.val_scalar.insert(old_args[0], iv);
        for (a, b) in old_args[1..].iter().zip(&args) {
            self.val_vec.insert(*a, *b);
        }
        if let Some(d) = dim {
            self.at = Cursor::after(self.ssa(), n);
            for (i, r) in reds.iter().enumerate() {
                let vres = self.ssa().op_ref(n).result(i);
                let scalar_ty = self.ssa().value(f.inits[i]).ty().owned();
                let red = self.put(&vector::ReductionOp { vector: vres, kind: Attribute::dialect_with("vector.kind", r.kind.vector_kind()), dest: scalar_ty, ..Default::default() });
                self.outside.push(red);
                let mut fin = self.ssa().op_ref(red).result(0);
                if !self.is_neutral(r.kind, f.inits[i]) {
                    fin = self.combine(r.kind, fin, f.inits[i]);
                    let c = self.ssa().value(fin).defining_op().expect("刚建的 op");
                    self.outside.push(c);
                }
                let old = self.ssa().op_ref(o).result(i);
                self.loop_results.push((old, fin));
            }
            self.vec_loop_dim.insert(n, d);
        }
        self.at = Cursor::End(body);
        if dim.is_some() && !f.inits.is_empty() {
            self.mask(n, &f);
        }
        true
    }

    /// 迭代次数不能整除向量长度时的遮罩（MLIR `createMask`）
    fn mask(&mut self, n: OpId, f: &affine::ForOp) {
        let (Ok(lb), Ok(ub)) = (AffineMap::try_from(&f.lower_bound_map), AffineMap::try_from(&f.upper_bound_map)) else { return };
        if let (Some(l), Some(u)) = (lb.single_constant(), ub.single_constant())
            && f.lower_bound_operands.is_empty()
            && f.upper_bound_operands.is_empty()
            && (u - l) % (f.step_value() * self.sizes[0]) == 0
        {
            return;
        }
        let ub_ops: Vec<ValueId> = f.upper_bound_operands.iter().map(|&v| self.scalar(v)).collect();
        let iv = self.an().iv(n);
        // 同 makeComposedAffineApply：上界只有一个结果时并进 `d0 - d1`，否则先取 affine.min
        let (map, operands) = if ub.results.len() == 1 {
            let nd = ub.dims;
            let e = ub.results[0].clone().sub(AffineExpr::Dim(nd));
            let mut ops = ub_ops.clone();
            ops.insert(nd as usize, iv);
            (AffineMap { dims: nd + 1, syms: ub.syms, results: vec![e.simplify(nd + 1, ub.syms)] }, ops)
        } else {
            let top = ub_ops.iter().all(|&v| self.top_level(v));
            let m = self.put_value(&affine::MinOp { map: f.upper_bound_map.clone(), operands: ub_ops, result: Type::Index, ..Default::default() });
            // 同上游 canonicalize：`affine.min` 的操作数都是合法符号时它的结果也是，提为符号
            if top {
                (AffineMap { dims: 1, syms: 1, results: vec![AffineExpr::Sym(0).sub(AffineExpr::Dim(0)).simplify(1, 1)] }, vec![iv, m])
            } else {
                (AffineMap { dims: 2, syms: 0, results: vec![AffineExpr::Dim(0).sub(AffineExpr::Dim(1))] }, vec![m, iv])
            }
        };
        let left = self.put_value(&affine::ApplyOp { map: Attribute::from(&map), map_operands: operands, result: Type::Index, ..Default::default() });
        let mty = Type::vector(self.sizes, &[], Type::I1);
        let mask = self.put_value(&vector::CreateMaskOp { mask_dim_sizes: vec![left], result: mty, ..Default::default() });
        self.masks.insert(n, mask);
    }

    /// `v` 定义在任何 affine 循环之外（可作 affine 符号）
    fn top_level(&self, v: ValueId) -> bool {
        let ssa = self.ssa();
        let start = match ssa.value(v).def() {
            Def::Result(o, _) => ssa.op_ref(o).parent_op(),
            Def::Arg(b, _) => ssa.block(b).parent_op(),
            Def::Forward => return false,
        };
        let Some(start) = start else { return true };
        core::iter::once(start).chain(ssa.op_ref(start).ancestors()).take_while(|&o| ssa.op_ref(o).name() != "func.func").all(|o| !matches!(ssa.op_ref(o).name(), "affine.for" | "affine.parallel"))
    }

    /// MLIR `vectorizeAffineYieldOp`
    fn yield_(&mut self, o: OpId) -> bool {
        let Some(y) = self.widen(o) else { return false };
        let ssa = self.ssa();
        let Some(parent) = ssa.op_ref(y).parent_op() else { return false };
        if let Some(&mask) = self.masks.get(&parent) {
            let n = ssa.op_ref(y).operands().len();
            for i in 0..n {
                let Some((reduced, comb, _)) = self.an().reduction(parent, i) else { return false };
                let neutral = self.ssa().op_ref(parent).operand(self.ssa().op_ref(parent).operands().len() - n + i);
                let saved = self.at;
                self.at = Cursor::Before(comb);
                let ty = self.ssa().value(reduced).ty().owned();
                let sel = self.put_value(&arith::Select { condition: mask, true_value: reduced, false_value: neutral, result: ty, ..Default::default() });
                self.at = saved;
                let k = self.ssa().op_ref(comb).operands().iter().position(|&v| v == reduced).expect("合并 op 用到归约值");
                self.rw.set_operand(comb, k, sel);
            }
        }
        self.at = Cursor::after(self.ssa(), parent);
        true
    }
}
