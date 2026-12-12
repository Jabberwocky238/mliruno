//! `convert-vector-to-gpu`（MLIR `VectorToGPU.cpp`）：把能装进 warp 级矩阵的 `vector.contract` 一组 op（读、写、常量、
//! 广播、逐元素、`scf.for` 携带值）换成 `gpu.subgroup_mma_*`（[`wmma`]），或 `use-nvgpu` 时换成 `nvgpu.ldmatrix` /
//! `nvgpu.mma.sync` 与逐 lane 的读写（[`mma_sync`]）。
//!
//! 1. 预处理（贪心改写）：把 contract 规整成 `(m,k)(k,n)(m,n)`（nvgpu 为 `(m,k)(n,k)(m,n)`），转置并进 `transfer_read`；
//! 2. 从每个 contract / 逐元素 op 出发取前后向切片（[`slice`]），切片里每个 op 都能转时整片收下；
//! 3. 按程序顺序逐个转换，新值记在映射里；原 op 留给后面的规范化清掉（写与循环直接删）。

mod mma_sync;
mod prepare;
mod slice;
mod wmma;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use mlircontext::{AffineExpr, AffineMap, Attribute, MemRefType, OpId, Type, ValueId};
use mlirformat::dialects::{arith, scf, vector};
use mlirformat::{Exec, SsaCfg};

use crate::passes::Canonicalize;
use crate::passes::affine_apply::{ComposedApply, Ofr};
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter, RuleTable};

/// vector 到 gpu 矩阵 op
pub struct VectorToGpu {
    use_nvgpu: bool,
    prepare: Canonicalize,
    behaviors: Behaviors,
}

impl VectorToGpu {
    pub fn new(use_nvgpu: bool) -> Self {
        let mut rules = RuleTable::new();
        if use_nvgpu {
            rules.add(prepare::MatmulToMmt).add(prepare::FoldTransposeIntoRead);
        } else {
            rules.add(prepare::ContractToMma).add(prepare::FoldTransposeIntoRead);
        }
        let mut prepare = Canonicalize::new().top_down(false);
        *prepare.rules_mut() = rules;
        Self { use_nvgpu, prepare, behaviors: Behaviors::upstream() }
    }
}

impl Pass for VectorToGpu {
    fn name(&self) -> &str {
        "convert-vector-to-gpu"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        self.prepare.run(cx, ssa, op, exec)?;
        let ops = slice::ops_to_convert(cx, ssa, op, self.use_nvgpu);
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        let mut map = Mapping::default();
        for o in ops {
            if !rw.ssa().op(o).exists() {
                continue;
            }
            let r = rw.ssa().op(o);
            let ok = if r.is::<scf::For>() {
                convert_for(&mut rw, &mut map, o)
            } else if r.is::<scf::YieldOp>() {
                convert_yield(&mut rw, &map, o)
            } else if self.use_nvgpu {
                mma_sync::convert(&mut rw, &mut map, o)
            } else {
                wmma::convert(cx, &mut rw, &mut map, o);
                true
            };
            if !ok && self.use_nvgpu {
                return Err(PassError::new("convert-vector-to-gpu", alloc::format!("'{}' op failed to convert op during vector-to-nvgpu conversion", rw.ssa().op(o).name())));
            }
        }
        Ok(())
    }
}

/// 原值 → 转换后的值
#[derive(Default)]
pub(super) struct Mapping(BTreeMap<ValueId, ValueId>);

impl Mapping {
    fn get(&self, v: ValueId) -> Option<ValueId> {
        self.0.get(&v).copied()
    }

    fn set(&mut self, k: ValueId, v: ValueId) {
        self.0.insert(k, v);
    }
}

fn ty_of(rw: &Rewriter<'_, '_>, v: ValueId) -> Type<'static> {
    rw.ssa().value(v).ty().owned()
}

/// 是向量类型
fn is_vec(ty: &Type<'_>) -> bool {
    ty.shaped().is_some_and(|s| s.kind == mlircontext::ShapedKind::Vector)
}

fn fixed_dims(ty: &Type<'_>) -> Option<Vec<i64>> {
    if !is_vec(ty) {
        return None;
    }
    let d = ty.dims()?;
    (!ty.shaped().is_some_and(|s| s.shape.as_ref().is_some_and(|x| x.iter().any(|d| matches!(d, mlircontext::Dim::Scalable(_)))))).then_some(d)
}

fn index(rw: &mut Rewriter<'_, '_>, k: i64, before: OpId) -> ValueId {
    rw.create_value(&arith::Constant { value: Attribute::integer(i128::from(k), Type::Index), result: Type::Index, ..Default::default() }, before)
}

/// `in_bounds` 里有越界的维（MLIR `hasOutOfBoundsDim`）
fn out_of_bounds(map: &AffineMap, in_bounds: &Attribute<'_>) -> bool {
    let b: Vec<bool> = match in_bounds {
        Attribute::Array(xs) => xs.iter().map(|x| matches!(x, Attribute::Bool(true))).collect(),
        _ => Vec::new(),
    };
    map.results.iter().enumerate().any(|(i, e)| !matches!(e, AffineExpr::Const(_)) && !b.get(i).copied().unwrap_or(false))
}

/// 次恒等：结果是最内的几维、按顺序（MLIR `isMinorIdentity`）
fn minor_identity(map: &AffineMap) -> bool {
    let (n, k) = (map.dims as usize, map.results.len());
    k <= n && map.results.iter().enumerate().all(|(i, e)| matches!(e, AffineExpr::Dim(d) if *d as usize == n - k + i))
}

/// memref 的各维步长（静态布局）
fn strides(ty: &Type<'_>) -> Option<Vec<i64>> {
    MemRefType::try_from(ty).ok()?.strides_and_offset().map(|(s, _)| s)
}

/// 读写的下标加上按 `offset_map` 算出的偏移：置换图里每个维结果对应的下标换成 `d_n + offset_map 的第 i 个结果`，
/// 操作数为 `dims` 加原下标（MLIR `getXferIndices`，用 `makeComposedAffineApply`）
fn xfer_indices(rw: &mut Rewriter<'_, '_>, perm: &AffineMap, indices: &[ValueId], offset_map: &AffineMap, dims: &[ValueId], before: OpId) -> Vec<ValueId> {
    let mut out = indices.to_vec();
    let mut k = 0;
    for e in &perm.results {
        let AffineExpr::Dim(d) = e else { continue };
        let d = *d as usize;
        let prev = out[d];
        let mut ops: Vec<Ofr> = dims.iter().map(|&v| Ofr::V(v)).collect();
        ops.push(Ofr::V(prev));
        let expr = AffineExpr::Dim(offset_map.dims).add(offset_map.results[k].clone());
        k += 1;
        let map = AffineMap { dims: offset_map.dims + 1, syms: 0, results: alloc::vec![expr] };
        out[d] = ComposedApply::new(rw, before).apply_op(&map, &ops);
    }
    out
}

/// 置换图（读写 op 的 `permutation_map`）
fn perm_map(a: &Attribute<'_>) -> Option<AffineMap> {
    AffineMap::try_from(a).ok()
}

/// 新循环：初值末尾追加转换后的值，循环体搬过去，旧结果换成新结果的前几个（MLIR `replaceForOpWithNewSignature` + `convertForOp`）
fn convert_for(rw: &mut Rewriter<'_, '_>, map: &mut Mapping, op: OpId) -> bool {
    let Some(f) = rw.ssa().op(op).get::<scf::For>() else { return false };
    let n0 = f.init_args.len();
    let mut extra = Vec::new();
    let mut pairs = Vec::new();
    for (i, &v) in f.init_args.iter().enumerate() {
        if let Some(m) = map.get(v) {
            pairs.push((i, n0 + extra.len()));
            extra.push(m);
        }
    }
    let mut inits = f.init_args.clone();
    inits.extend(&extra);
    let mut results = f.results.clone();
    results.extend(extra.iter().map(|&v| ty_of(rw, v)));
    let n = rw.create(&scf::For { init_args: inits, results, ..f.clone() }, op);
    let (a, b) = (rw.ssa().op(op).region(0), rw.ssa().op(n).region(0));
    rw.swap_regions(a, b);
    let Some(&body) = rw.ssa().region(b).blocks().first() else { return false };
    for &v in &extra {
        let t = ty_of(rw, v);
        rw.add_arg(body, t);
    }
    let (olds, news) = (rw.ssa().op(op).results().to_vec(), rw.ssa().op(n).results().to_vec());
    for (i, &r) in olds.iter().enumerate() {
        rw.replace_all_uses(r, news[i]);
    }
    rw.erase(op);
    let args = rw.ssa().block(body).args().to_vec();
    for (i, j) in pairs {
        map.set(news[i], news[j]);
        map.set(args[i + 1], args[j + 1]);
    }
    true
}

/// `scf.yield`：转换过的操作数原位换成循环初值，转换后的值追加在后（MLIR `convertYieldOp`）
fn convert_yield(rw: &mut Rewriter<'_, '_>, map: &Mapping, op: OpId) -> bool {
    let Some(y) = rw.ssa().op(op).get::<scf::YieldOp>() else { return false };
    let Some(f) = rw.ssa().op(op).parent_op().and_then(|p| rw.ssa().op(p).get::<scf::For>()) else { return false };
    let mut vs = y.results.clone();
    for (i, &v) in y.results.iter().enumerate() {
        if let Some(m) = map.get(v) {
            vs[i] = f.init_args[i];
            vs.push(m);
        }
    }
    rw.create(&scf::YieldOp { results: vs, ..Default::default() }, op);
    rw.erase(op);
    true
}

/// 迭代器类型（`parallel` / `reduction`）
fn iterators<'x>(a: &'x Attribute<'_>) -> Vec<&'x str> {
    match a {
        Attribute::Array(xs) => xs.iter().map(|x| x.case_of("vector.iterator_type").unwrap_or("")).collect(),
        _ => Vec::new(),
    }
}

/// contract 的三个下标图
fn maps(c: &vector::ContractionOp) -> Option<Vec<AffineMap>> {
    match &c.indexing_maps {
        Attribute::Array(xs) => xs.iter().map(|x| AffineMap::try_from(x).ok()).collect(),
        _ => None,
    }
}

/// `(d0, d1, d2) -> (结果..)`，`m n k` 分别是 d0 d1 d2（MLIR `inferFromExprList`）
fn mnk(results: &[[u32; 2]; 3]) -> Vec<AffineMap> {
    results.iter().map(|r| AffineMap { dims: 3, syms: 0, results: r.iter().map(|&d| AffineExpr::Dim(d)).collect() }).collect()
}

/// gemm 形式：前两维并行、第三维归约
fn is_gemm(c: &vector::ContractionOp) -> bool {
    matches!(iterators(&c.iterator_types)[..], ["parallel", "parallel", "reduction"])
}

const M: u32 = 0;
const N: u32 = 1;
const K: u32 = 2;
