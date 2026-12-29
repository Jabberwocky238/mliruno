//! `ArmSveLegalizeVectorStorage`：SVE 放不下的向量存取改成合法形式（MLIR 的 `-arm-sve-legalize-vector-storage`，
//! `LegalizeVectorStorage.cpp`），在贪心驱动里跑。
//!
//! 目前只移植了 `vector.transfer_read` 一条（MLIR `LegalizeTransferRead`）：读出 `vector<..x[N]x d1 x .. x dk x T>`
//! （唯一的可伸缩维后面还有定长维）时，把 memref 最内的 k+1 维 `memref.collapse_shape` 成一维，读一维可伸缩向量
//! `vector<..x[N*d1*..*dk]xT>`，再 `vector.shape_cast` 回原形状。要求：不带掩码（也不在 `vector.mask` 里）、置换是次恒等、memref 是恒等布局
//! （于是最内几维连续、一定能折叠）、memref 最内 k 维与向量的定长维相同、这几维都在界内。
//! 上游另几条（SVE 掩码 `vector<[N]xi1>` 的 alloca / alloc / load / store 换成 `svbool`、放宽可伸缩向量 alloca 的对齐）
//! 尚未移植。

use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Dim, OpId, Ty, TypeData, Context, AttrTrait};
use mlirformat::{AffineExpr, AffineMap, Shaped};
use mlirformat::dialects::{memref, vector};
use mlircontext::StaticSingleAssignment;

use crate::{Canonicalize, Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// arm-sve-legalize-vector-storage
pub struct ArmSveLegalizeVectorStorage {
    driver: Canonicalize,
}

impl Default for ArmSveLegalizeVectorStorage {
    fn default() -> Self {
        let mut rules = RuleTable::new();
        rules.add(LegalizeTransferRead);
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl ArmSveLegalizeVectorStorage {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for ArmSveLegalizeVectorStorage {
    fn name(&self) -> &str {
        "arm-sve-legalize-vector-storage"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

/// 次恒等：结果是最内的几维、按顺序
fn minor_identity(map: &AffineMap) -> bool {
    let (n, k) = (map.dims as usize, map.results.len());
    k <= n && map.results.iter().enumerate().all(|(i, e)| matches!(e, AffineExpr::Dim(d) if *d as usize == n - k + i))
}

/// 维分组属性 `[[0], [1], [2, 3]]`（整数不带类型，同读入的写法）
fn groups_attr(ctx: &Context, gs: &[Vec<usize>]) -> Attr {
    let int = |i: usize| ctx.attr(AttrData::Int { value: i as i64, ty: None });
    ctx.attr(AttrData::Array(gs.iter().map(|g| AttrData::Array(g.iter().map(|&i| int(i)).collect())).map(|a| ctx.attr(a)).collect()))
}

/// 与 `ty` 同类型、只换形状
fn with_shape(ctx: &Context, ty: Ty, shape: Vec<Dim>) -> Ty {
    let mut t = ty.clone();
    if let Some(s) = Shaped::of(mut t, ctx) {
        s.shape = Some(shape);
    }
    t
}

/// 折叠 `transfer_read` 的可伸缩维与它后面的定长维（MLIR `LegalizeTransferRead`）
struct LegalizeTransferRead;

impl<'a> Rule<'a> for LegalizeTransferRead {
    type Root = vector::TransferReadOp;

    fn rewrite(&self, r: &vector::TransferReadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        // 带掩码，或包在 `vector.mask` 里（MLIR `isMasked`）的不动
        let in_mask = rw.ssa().op(op).parent_op().is_some_and(|p| rw.ssa().op(p).is::<mlirformat::dialects::vector::MaskOp>());
        if !r.mask.is_empty() || in_mask {
            return false;
        }
        let Some(map) = AffineMap::of(r.permutation_map, ctx) else { return false };
        if !minor_identity(&map) {
            return false;
        }
        let Some(vshape) = Shaped::of(r.vector, ctx).and_then(|s| s.shape).map(<[Dim]>::to_vec) else { return false };
        let scalable: Vec<usize> = vshape.iter().enumerate().filter(|(_, d)| matches!(d, Dim::Scalable(_))).map(|(i, _)| i).collect();
        let vrank = vshape.len();
        let [sd] = scalable[..] else { return false };
        if vrank < 2 {
            return false;
        }
        // 可伸缩维连同其后的定长维一起折叠
        let k = vrank - sd;
        if k < 2 {
            return false;
        }
        let mem_ty = rw.ssa().value(r.base).ty();
        let Some(m) = Shaped::memref(mem_ty, ctx) else { return false };
        if m.layout().is_some_and(|l| !AffineMap::of(l, ctx).is_some_and(|a| a.is_identity())) {
            return false;
        }
        let Some(mshape) = Shaped::of(mem_ty, ctx).and_then(|s| s.shape).map(<[Dim]>::to_vec) else { return false };
        let mrank = mshape.len();
        if mrank < k || mshape[mrank - (k - 1)..] != vshape[vrank - (k - 1)..] {
            return false;
        }
        let in_bounds: Vec<bool> = match ctx.attr_data(r.in_bounds) {
            AttrData::Array(xs) => xs.iter().map(|x| matches!(ctx.attr_data(*x), AttrData::Bool(true))).collect(),
            _ => vec![false; vrank],
        };
        if in_bounds.len() != vrank || !in_bounds[vrank - (k - 1)..].iter().all(|&b| b) {
            return false;
        }
        // memref：前 mrank-k 维各自一组，最内 k 维一组
        let keep = mrank - k;
        let mut groups: Vec<Vec<usize>> = (0..=keep).map(|i| vec![i]).collect();
        groups[keep].extend(keep + 1..mrank);
        let inner = mshape[keep..].iter().try_fold(1i64, |acc, d| if let Dim::Static(n) = d { Some(acc * n) } else { None });
        let mut cshape = mshape[..keep].to_vec();
        cshape.push(inner.map_or(Dim::Dynamic, Dim::Static));
        let collapsed_ty = with_shape(ctx, mem_ty, cshape);
        let result_ty = collapsed_ty;
        let src = rw.create_value(&memref::CollapseShapeOp { src: r.base, reassociation: groups_attr(ctx, &groups), result: result_ty, ..Default::default() }, op);
        // 向量：可伸缩维乘上后面的定长维
        let Dim::Scalable(n) = vshape[sd] else { return false };
        let fixed: i64 = vshape[sd + 1..].iter().map(|d| if let Dim::Static(x) = d { x } else { &1 }).product();
        let mut nshape = vshape[..sd].to_vec();
        nshape.push(Dim::Scalable(n * fixed));
        let new_vec = with_shape(ctx, r.vector, nshape);
        let indices = r.indices[..r.indices.len() - (k - 1)].to_vec();
        let new_map = AffineMap { dims: (mrank - (k - 1)) as u32, syms: 0, results: (0..=sd).map(|i| AffineExpr::Dim((mrank - k + 1 - (sd + 1) + i) as u32)).collect() };
        let bounds = AttrData::Array(in_bounds[..vrank - (k - 1)].iter().map(|&b| AttrData::Bool(b)).map(|a| ctx.attr(a)).collect());
        let vector_ty = new_vec;
        let read = rw.create_value(&vector::TransferReadOp { base: src, indices, padding: r.padding, mask: Vec::new(), permutation_map: new_map.attr(ctx), in_bounds: ctx.attr(bounds), vector: vector_ty, ..Default::default() }, op);
        let result_ty = r.vector;
        let v = rw.create_value(&vector::ShapeCastOp { source: read, result: result_ty, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}
