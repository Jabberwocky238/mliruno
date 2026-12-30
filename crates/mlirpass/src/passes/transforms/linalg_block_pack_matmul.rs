//! `LinalgBlockPackMatmul`：把矩阵乘（`linalg.matmul`、`linalg.batch_matmul`、矩阵乘形状的 `linalg.generic`）
//! 分块打包成高维的 `linalg.generic`（MLIR `BlockPackMatmul.cpp`、`Transforms.cpp` 的 `pack` / `packTranspose` /
//! `packMatmulGreedily`）：
//!
//! 1. 命名 op 先看成 generic，把 m、n、k 三个循环换到最内（`interchangeGenericOp`）；
//! 2. 三个维按块大小切开（各操作数一个 `linalg.pack`，结果一个 `linalg.unpack`；不整除或形状动态时带零填充）；
//! 3. 左右两个操作数的外层块、块内两维按选项转置（`packTranspose`）。
//!
//! 上游每一步都建一个中间 op 再替换；这里直接算出最终的 map 与各 pack，只建一次（中间 op 本就会被删掉）。

use crate::consts::CtxBuild;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId, AttrTrait, Context};
use mlirformat::{AffineExpr, AffineMap, ApFloat, ApInt, Const, Scalar, Shaped};
use mlirformat::dialects::{arith, linalg, tensor};
use mlircontext::StaticSingleAssignment;

use super::linalg_generalize::{GeneralizeTable, maps_of};
use super::Canonicalize;
use crate::passes::{ComposedApply, Ofr};
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// `-linalg-block-pack-matmul` 的选项
#[derive(Clone, Debug)]
pub struct BlockPackOptions {
    /// (mb, nb, kb)
    pub block_factors: Vec<i64>,
    pub allow_padding: bool,
    /// m、n、k 补齐到的倍数（空表示不补）
    pub mnk_padded_multiples: Vec<i64>,
    /// m、n、k 三维的次序
    pub mnk_order: Vec<i64>,
    pub lhs_transpose_outer_blocks: bool,
    pub lhs_transpose_inner_blocks: bool,
    pub rhs_transpose_outer_blocks: bool,
    pub rhs_transpose_inner_blocks: bool,
}

impl Default for BlockPackOptions {
    fn default() -> Self {
        Self {
            block_factors: Vec::new(),
            allow_padding: true,
            mnk_padded_multiples: Vec::new(),
            mnk_order: vec![0, 1, 2],
            lhs_transpose_outer_blocks: false,
            lhs_transpose_inner_blocks: false,
            rhs_transpose_outer_blocks: true,
            rhs_transpose_inner_blocks: true,
        }
    }
}

/// 矩阵乘分块打包
pub struct LinalgBlockPackMatmul {
    driver: Canonicalize,
}

impl LinalgBlockPackMatmul {
    pub fn new(o: BlockPackOptions) -> Self {
        let mut t = RuleTable::new();
        t.add(PackMatmul(Packer { o: o.clone(), table: GeneralizeTable::upstream() }));
        t.add(PackBatchMatmul(Packer { o: o.clone(), table: GeneralizeTable::upstream() }));
        t.add(PackGeneric(Packer { o, table: GeneralizeTable::upstream() }));
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = t;
        Self { driver }
    }
}

impl Pass for LinalgBlockPackMatmul {
    fn name(&self) -> &str {
        "linalg-block-pack-matmul"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

// ---------------------------------------------------------------- 规则

struct PackMatmul(Packer);

impl<'a> Rule<'a> for PackMatmul {
    type Root = linalg::Matmul;

    fn rewrite(&self, _: &linalg::Matmul, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        self.0.named(rw, op)
    }
}

struct PackBatchMatmul(Packer);

impl<'a> Rule<'a> for PackBatchMatmul {
    type Root = linalg::BatchMatmul;

    fn rewrite(&self, _: &linalg::BatchMatmul, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        // 只管缺省 map（上游：extended semantics 的不支持）
        let default = ["(d0, d1, d2, d3) -> (d0, d1, d3)", "(d0, d1, d2, d3) -> (d0, d3, d2)", "(d0, d1, d2, d3) -> (d0, d1, d2)"];
        let Some(p) = self.0.table.parts(rw.ssa(), op) else { return false };
        let maps = maps_of(rw.ssa(), &p);
        if maps.iter().zip(default).any(|(m, d)| AffineMap::parse(d).as_ref() != Some(m)) {
            return false;
        }
        self.0.named(rw, op)
    }
}

struct PackGeneric(Packer);

impl<'a> Rule<'a> for PackGeneric {
    type Root = linalg::Generic;

    fn rewrite(&self, r: &linalg::Generic, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(maps) = linalg::NamedParts::maps_of(ctx, r.indexing_maps) else { return false };
        if r.inputs.len() != 2 || r.outputs.len() != 1 || !contraction_body(rw.ssa(), r.region) {
            return false;
        }
        // 只有三种矩阵乘形状：(i,k)(k,j)(i,j)、(k,i)(k,j)(i,j)、(i,k)(j,k)(i,j)
        let forms = [["(d0, d1, d2) -> (d0, d2)", "(d0, d1, d2) -> (d2, d1)"], ["(d0, d1, d2) -> (d2, d0)", "(d0, d1, d2) -> (d2, d1)"], ["(d0, d1, d2) -> (d0, d2)", "(d0, d1, d2) -> (d1, d2)"]];
        let out = AffineMap::parse("(d0, d1, d2) -> (d0, d1)");
        let fits = forms.iter().any(|[a, b]| maps.len() == 3 && Some(&maps[0]) == AffineMap::parse(a).as_ref() && Some(&maps[1]) == AffineMap::parse(b).as_ref() && Some(&maps[2]) == out.as_ref());
        if !fits {
            return false;
        }
        let iters = iterator_kinds(ctx, r.iterator_types);
        let m = Matmul { inputs: r.inputs.clone(), init: r.outputs[0], maps, iters, region: r.region, result: r.result_tensors.clone() };
        self.0.pack(rw, op, m)
    }
}

/// 函数体是乘加：`yield(add(out, mul(in0, in1)))`（加法两边可交换；上游 `isContractionBody`）
fn contraction_body(ssa: &StaticSingleAssignment<'_>, r: mlircontext::RegionId) -> bool {
    let [b] = ssa.region(r).blocks() else { return false };
    let args = ssa.block(*b).args().to_vec();
    let ops: Vec<OpId> = ssa.block(*b).ops().collect();
    let [mul, add, y] = ops[..] else { return false };
    let (mn, an) = (ssa.op(mul).name(), ssa.op(add).name());
    if !matches!(mn, "arith.mulf" | "arith.muli") || !matches!(an, "arith.addf" | "arith.addi") || !ssa.op(y).is::<mlirformat::dialects::linalg::Yield>() {
        return false;
    }
    let mo = ssa.op(mul).operands();
    let ao = ssa.op(add).operands();
    let mr = ssa.op(mul).results()[0];
    let ar = ssa.op(add).results()[0];
    args.len() == 3
        && (mo == [args[0], args[1]] || mo == [args[1], args[0]])
        && (ao == [args[2], mr] || ao == [mr, args[2]])
        && ssa.op(y).operands() == [ar]
}

fn iterator_kinds(ctx: &Context, a: Attr) -> Vec<bool> {
    match ctx.attr_data(a) {
        AttrData::Array(xs) => xs.iter().map(|x| linalg::IteratorType::of(*x, ctx) == Some(linalg::IteratorType::parallel)).collect(),
        _ => Vec::new(),
    }
}

// ---------------------------------------------------------------- 打包

/// 打包前的矩阵乘（看成 generic）：迭代器 `true` 为 parallel
struct Matmul {
    inputs: Vec<ValueId>,
    init: ValueId,
    maps: Vec<AffineMap>,
    iters: Vec<bool>,
    region: mlircontext::RegionId,
    result: Vec<Ty>,
}

struct Packer {
    o: BlockPackOptions,
    table: GeneralizeTable,
}

/// 收缩维（上游 `inferContractionDims`）：（batch, m, n, k），各自升序
fn contraction_dims(maps: &[AffineMap], iters: &[bool]) -> Option<[Vec<u32>; 4]> {
    if maps.len() != 3 {
        return None;
    }
    let find = |m: &AffineMap, par: bool| -> Vec<u32> {
        let mut out: Vec<u32> = m
            .results
            .iter()
            .filter_map(|e| match e {
                AffineExpr::Dim(d) if iters.get(*d as usize) == Some(&par) && m.results.iter().filter(|x| x.is_function_of_dim(*d)).count() == 1 => Some(*d),
                _ => None,
            })
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    };
    let (a, b, c) = (find(&maps[0], true), find(&maps[1], true), find(&maps[2], true));
    let m: Vec<u32> = a.iter().copied().filter(|d| c.contains(d) && !b.contains(d)).collect();
    let n: Vec<u32> = b.iter().copied().filter(|d| c.contains(d) && !a.contains(d)).collect();
    let batch: Vec<u32> = a.iter().copied().filter(|d| b.contains(d) && c.contains(d)).collect();
    let (ra, rb) = (find(&maps[0], false), find(&maps[1], false));
    let k: Vec<u32> = ra.into_iter().filter(|d| rb.contains(d)).collect();
    Some([batch, m, n, k])
}

/// 各循环维的大小：第一个直接以它为下标的操作数维（静态的为常量，动态的建 `tensor.dim`）（上游 `createLoopRanges`）
fn loop_size(rw: &mut Rewriter<'_, '_>, operands: &[ValueId], maps: &[AffineMap], d: u32, before: OpId) -> Option<Ofr> {
    for (&v, m) in operands.iter().zip(maps) {
        if let Some(i) = m.results.iter().position(|e| *e == AffineExpr::Dim(d)) {
            return dim_of(rw, v, i, before);
        }
    }
    None
}

fn dim_of(rw: &mut Rewriter<'_, '_>, v: ValueId, i: usize, before: OpId) -> Option<Ofr> {
    let ctx = rw.ctx();
    let k = *Shaped::dims_of(rw.ssa().value(v).ty(), ctx)?.get(i)?;
    if k != i64::MIN {
        return Some(Ofr::C(k));
    }
    let c = index_constant(rw, i as i64, before);
    Some(Ofr::V(rw.create_value(&tensor::DimOp { source: v, index: c, result: Ty::INDEX, ..Default::default() }, before)))
}

fn index_constant(rw: &mut Rewriter<'_, '_>, k: i64, before: OpId) -> ValueId {
    let ctx = rw.ctx();
    let value = Const::int(ApInt::new(64, i128::from(k)), Ty::INDEX).into_attr(ctx);
    rw.create_value(&arith::Constant { value, result: Ty::INDEX, ..Default::default() }, before)
}

/// `out[i] = v[perm[i]]`（上游 `applyPermutationToVector`）
fn permute<T: Clone>(v: &[T], perm: &[i64]) -> Vec<T> {
    perm.iter().map(|&p| v[p as usize].clone()).collect()
}

/// 把 `positions` 依次放到 `desired`，其余按序补空位（上游 `computePermutationVector`）
fn permutation_vector(n: usize, positions: &[i64], desired: &[i64]) -> Vec<i64> {
    let mut res = vec![-1i64; n];
    for (&p, &d) in positions.iter().zip(desired) {
        res[d as usize] = p;
    }
    let mut next = 0;
    for e in res.iter_mut() {
        if *e != -1 {
            continue;
        }
        while positions.contains(&next) {
            next += 1;
        }
        *e = next;
        next += 1;
    }
    res
}

/// 一个操作数的打包：分块的维、块大小、外层排列
struct PackSpec {
    inner_pos: Vec<i64>,
    tiles: Vec<Ofr>,
    outer_perm: Option<Vec<i64>>,
}

impl Packer {
    fn named(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        let Some(p) = self.table.parts(rw.ssa(), op) else { return false };
        if p.inputs.len() != 2 || p.outputs.len() != 1 {
            return false;
        }
        let maps = maps_of(rw.ssa(), &p);
        let dims = maps.first().map_or(0, |m| m.dims);
        let iters = (0..dims).map(|d| maps[2].uses_dim(d)).collect();
        let m = Matmul { inputs: p.inputs.clone(), init: p.outputs[0], maps, iters, region: p.region, result: p.result_tensors.clone() };
        self.pack(rw, op, m)
    }

    fn pack(&self, rw: &mut Rewriter<'_, '_>, op: OpId, mm: Matmul) -> bool {
        let ctx = rw.ctx();
        let o = &self.o;
        let operands: Vec<ValueId> = mm.inputs.iter().copied().chain([mm.init]).collect();
        let tensors = operands.iter().all(|&v| Shaped::tensor(rw.ssa().value(v).ty(), ctx).is_some());
        if !tensors || o.block_factors.len() != 3 || o.mnk_order.len() != 3 || mm.result.len() != 1 {
            return false;
        }
        // 函数体里用到 linalg.index 时换维要改写它，这里不做
        let has_index = rw.ssa().region(mm.region).blocks().iter().any(|&b| rw.ssa().block(b).ops().any(|x| rw.ssa().op(x).is::<mlirformat::dialects::linalg::IndexOp>()));
        if has_index {
            return false;
        }
        let Some([batch, mdims, ndims, kdims]) = contraction_dims(&mm.maps, &mm.iters) else { return false };
        let num_loops = mm.iters.len();
        if !o.allow_padding {
            // 只打包整块（上游 `validateFullTilesOnDims`）
            let sizes = static_loop_sizes(rw.ssa(), &operands, &mm.maps);
            for (i, &d) in o.mnk_order.iter().enumerate() {
                let d = d as usize + batch.len();
                let Some(Some(n)) = sizes.get(d) else { return false };
                if o.block_factors[i] == 0 || n % o.block_factors[i] != 0 {
                    return false;
                }
            }
        }
        if num_loops <= 2 {
            return false;
        }
        let (Some(&mpos), Some(&npos), Some(&kpos)) = (mdims.last(), ndims.last(), kdims.last()) else { return false };
        // m、n、k 换到最内三维
        let mmnnkk: Vec<i64> = o.mnk_order.iter().map(|&x| (num_loops - 3) as i64 + x).collect();
        let mut packed_sizes = [0i64; 3];
        let mut multiples = [0i64; 3];
        for i in 0..3 {
            packed_sizes[o.mnk_order[i] as usize] = o.block_factors[i];
            multiples[o.mnk_order[i] as usize] = o.mnk_padded_multiples.get(i).copied().unwrap_or(0);
        }
        let perm = permutation_vector(num_loops, &[i64::from(mpos), i64::from(npos), i64::from(kpos)], &mmnnkk);
        // 换维：原第 perm[j] 维成为新第 j 维
        let mut pos_of = vec![0u32; num_loops];
        for (j, &p) in perm.iter().enumerate() {
            pos_of[p as usize] = j as u32;
        }
        let dims_after: Vec<AffineExpr> = pos_of.iter().map(|&j| AffineExpr::Dim(j)).collect();
        let mut maps: Vec<AffineMap> = mm.maps.iter().map(|m| AffineMap { dims: m.dims, syms: 0, results: m.results.iter().map(|e| e.replace(&dims_after, &[])).collect() }).collect();
        let mut iters: Vec<bool> = permute(&mm.iters, &perm);
        // 各循环的块大小：前面的维不切，最内三维按块（要补齐的话块大小是补齐后的长度）
        let mut sizes: Vec<Ofr> = vec![Ofr::C(0); num_loops - 3];
        for (i, &s) in packed_sizes.iter().enumerate() {
            if multiples[i] == 0 {
                sizes.push(Ofr::C(s));
                continue;
            }
            let d = (num_loops - 3 + i) as u32;
            let Some(range) = loop_size(rw, &operands, &maps, d, op) else { return false };
            let map = AffineMap { dims: 1, syms: 1, results: vec![AffineExpr::Dim(0).ceil_div(AffineExpr::Sym(0)).mul(AffineExpr::Sym(0))] };
            sizes.push(ComposedApply::new(rw, op).apply(ctx, &map, &[range, Ofr::C(multiples[i])]));
        }
        // 逐维切开（上游 `packLinalgMetadataOnce`）：每个操作数记下（被切的操作数维, 块大小）
        let mut specs: Vec<Vec<(i64, Ofr)>> = vec![Vec::new(); maps.len()];
        for (i, &s) in sizes.iter().enumerate() {
            if s == Ofr::C(0) {
                continue;
            }
            let new_dim = iters.len() as u32;
            iters.push(iters[i]);
            for (k, m) in maps.iter_mut().enumerate() {
                m.dims += 1;
                let Some(r) = m.results.iter().position(|e| e.is_function_of_dim(i as u32)) else { continue };
                if !matches!(m.results[r], AffineExpr::Dim(_)) {
                    return false;
                }
                m.results.push(AffineExpr::Dim(new_dim));
                specs[k].push((r as i64, s));
            }
        }
        if specs.iter().any(|d| d.is_empty()) {
            return false;
        }
        // 左右操作数按选项转置块（上游 `transposePackedMatmul`）
        let Some([_, pm, _, pk]) = contraction_dims(&maps, &iters) else { return false };
        let mut packs: Vec<PackSpec> = specs.into_iter().map(|s| PackSpec { inner_pos: s.iter().map(|x| x.0).collect(), tiles: s.iter().map(|x| x.1).collect(), outer_perm: None }).collect();
        let transposes = [(0usize, &pm, o.lhs_transpose_outer_blocks, o.lhs_transpose_inner_blocks), (1, &pk, o.rhs_transpose_outer_blocks, o.rhs_transpose_inner_blocks)];
        for (k, blocks, t_outer, t_inner) in transposes {
            let map = &maps[k];
            let n = map.results.len();
            if n < 4 || blocks.len() < 2 || packs[k].inner_pos.len() != 2 {
                return false;
            }
            let (outer_at, inner_at) = (n - 4, n - 2);
            let dim_at = |i: usize| if let AffineExpr::Dim(d) = map.results[i] { Some(d) } else { None };
            let outer_transposed = dim_at(outer_at) != Some(blocks[blocks.len() - 2]);
            let inner_transposed = dim_at(inner_at) != blocks.last().copied();
            let inner_perm: Vec<i64> = if inner_transposed != t_inner { vec![1, 0] } else { vec![0, 1] };
            let outer_swap: Vec<i64> = if outer_transposed != t_outer { vec![1, 0] } else { vec![0, 1] };
            let outer_perm: Vec<i64> = (0..outer_at as i64).chain(outer_swap.iter().map(|p| p + outer_at as i64)).collect();
            // 新的 pack：块内两维、外层各维按排列（`createTransposedClone`）
            let src_rank = n - 2;
            let spec = &mut packs[k];
            spec.inner_pos = permute(&spec.inner_pos, &inner_perm);
            spec.tiles = permute(&spec.tiles, &inner_perm);
            let base: Vec<i64> = spec.outer_perm.clone().unwrap_or_else(|| (0..src_rank as i64).collect());
            spec.outer_perm = Some(permute(&base, &outer_perm));
            // 操作数的 map 跟着转置（`transposeOneLinalgOperandAndReplace`）
            let full: Vec<i64> = outer_perm.iter().copied().chain(inner_perm.iter().map(|p| p + src_rank as i64)).collect();
            maps[k].results = permute(&maps[k].results, &full);
        }
        // 建 pack
        let mut packed = Vec::new();
        for (k, &v) in operands.iter().enumerate() {
            let Some(p) = make_pack(rw, op, v, &packs[k]) else { return false };
            packed.push(p);
        }
        let init_ty = rw.ssa().value(packed[2]).ty();
        let g = linalg::Generic {
            inputs: packed[..2].to_vec(),
            outputs: vec![packed[2]],
            indexing_maps: ctx.attr(AttrData::Array(maps.iter().map(|m| m.attr(ctx)).collect())),
            iterator_types: ctx.attr(AttrData::Array(iters.iter().map(|&p| if p { linalg::IteratorType::parallel } else { linalg::IteratorType::reduction }.attr(ctx)).collect())),
            result_tensors: vec![init_ty],
            ..Default::default()
        };
        let new = rw.create(&g, op);
        let body = rw.ssa().op(new).regions()[0];
        rw.inline_region(mm.region, body);
        let res = rw.ssa().op(new).results()[0];
        let (inner_tiles, static_inner_tiles) = Ofr::split(ctx, &packs[2].tiles);
        let un = linalg::UnPackOp {
            source: res,
            dest: mm.init,
            inner_tiles,
            static_inner_tiles,
            inner_dims_pos: ctx.dense_i64(&packs[2].inner_pos),
            outer_dims_perm: None,
            result: mm.result.clone(),
            ..Default::default()
        };
        let v = rw.create_value(&un, op);
        rw.replace(op, &[v]);
        true
    }
}

/// 各循环维的静态大小（取第一个直接以它为下标的操作数维）
fn static_loop_sizes(ssa: &StaticSingleAssignment<'_>, operands: &[ValueId], maps: &[AffineMap]) -> Vec<Option<i64>> {
    let ctx = ssa.ctx();
    let n = maps.first().map_or(0, |m| m.dims as usize);
    (0..n)
        .map(|d| {
            operands.iter().zip(maps).find_map(|(&v, m)| {
                let i = m.results.iter().position(|e| *e == AffineExpr::Dim(d as u32))?;
                let k = *Shaped::dims_of(ssa.value(v).ty(), ctx)?.get(i)?;
                Some((k != i64::MIN).then_some(k))
            })?
        })
        .collect()
}

/// 建 `v` 的 pack：dest 是各维按块数（`ceildiv`）、外层排列后接块大小的 `tensor.empty`（上游 `createDestinationTensor`）；
/// 块大小全是常量、形状静态且整除时不带填充，否则用零填充
fn make_pack(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId, spec: &PackSpec) -> Option<ValueId> {
    let ctx = rw.ctx();
    let ty = rw.ty_of(v);
    let shape = Shaped::dims_of(ty, ctx)?;
    let elem = ctx.elem(ty).clone();
    let mut sizes = Vec::new();
    for i in 0..shape.len() {
        sizes.push(dim_of(rw, v, i, op)?);
    }
    let ceil = AffineMap { dims: 2, syms: 0, results: vec![AffineExpr::Dim(0).ceil_div(AffineExpr::Dim(1))] };
    for (&p, &t) in spec.inner_pos.iter().zip(&spec.tiles) {
        let s = sizes[p as usize];
        sizes[p as usize] = ComposedApply::new(rw, op).apply(ctx, &ceil, &[s, t]);
    }
    if let Some(perm) = &spec.outer_perm {
        sizes = permute(&sizes, perm);
    }
    sizes.extend(spec.tiles.iter().copied());
    let dims: Vec<i64> = sizes.iter().map(|x| if let Ofr::C(k) = x { *k } else { i64::MIN }).collect();
    let dynamic_sizes: Vec<ValueId> = sizes.iter().filter_map(|x| if let Ofr::V(d) = x { Some(*d) } else { None }).collect();
    let dest_ty = ctx.tensor(&dims, elem.clone());
    let result_ty = dest_ty;
    let dest = rw.create_value(&tensor::EmptyOp { dynamic_sizes, result: result_ty, ..Default::default() }, op);
    // 要不要填充（上游 `requirePaddingValue`；块大小非常量或形状动态时一律填充）
    let const_tiles: Option<Vec<i64>> = spec.tiles.iter().map(|t| if let Ofr::C(k) = t { Some(*k) } else { None }).collect();
    let needs_pad = match const_tiles {
        Some(ts) if !shape.contains(&i64::MIN) => spec.inner_pos.iter().zip(&ts).any(|(&p, &t)| t == 0 || shape[p as usize] % t != 0),
        _ => true,
    };
    let padding_value = if needs_pad {
        let zero = match ctx.ty_data(elem) {
            TypeData::Float(k) => Scalar::Float(ApFloat::from_f64(*k, 0.0)?),
            _ => Scalar::Int(ApInt::new(Shaped::int_width_of(elem, ctx).map_or(64, |(w, _)| w), 0)),
        };
        vec![rw.create_value(&arith::Constant { value: Const::scalar(zero, elem.clone()).into_attr(ctx), result: elem, ..Default::default() }, op)]
    } else {
        Vec::new()
    };
    let (inner_tiles, static_inner_tiles) = Ofr::split(ctx, &spec.tiles);
    let pack = linalg::PackOp {
        source: v,
        dest,
        padding_value,
        inner_tiles,
        static_inner_tiles,
        inner_dims_pos: ctx.dense_i64(&spec.inner_pos),
        outer_dims_perm: spec.outer_perm.as_ref().map(|p| ctx.dense_i64(p)),
        result: vec![dest_ty],
        ..Default::default()
    };
    Some(rw.create_value(&pack, op))
}
