//! `LinalgFuseElementwise`：逐元素 `linalg.generic` 的生产者—消费者融合（对应 MLIR 的 `-linalg-fuse-elementwise-ops`）。
//!
//! 同上游，是一组以 `linalg.generic` 为根的改写规则交给贪心驱动（自顶向下）：
//! - [`FuseElementwiseOps`]：输入由另一个全并行、结果 map 为置换的纯张量 generic 产生、且生产者只有这一个使用时，
//!   两个函数体合成一个 generic（`fuseElementwiseOps`）。
//! - [`FoldFillWithGeneric`]：函数体用到的输入由 `linalg.fill` 产生时直接用填充值。
//! - [`FoldScalarOrSplatConstant`]：输入是标量常量或 splat 常量时去掉该输入，函数体里改用标量常量。
//! - [`RemoveOutsDependency`]：函数体不读的输出改用 `tensor.empty`。
//! - [`DeduplicateAndRemoveDead`]、[`RemoveUnusedCycle`]：删掉重复、不用的输入与无人用的结果（`populateEraseUnusedOperandsAndResultsPatterns`）。
//! - [`EraseIdentityGeneric`]：函数体只把输入原样交出时直接用输入（`GenericOp` 的规范化）。
//! - [`FoldConstantTranspose`]：常量的转置 / 复制在编译期算出（`populateConstantFoldLinalgOperations`）。
//!
//! 还没做：reshape 的按展开折叠（`populateFoldReshapeOpsByExpansionPatterns`）、`tensor.expand_shape` 上浮、
//! linalg 方言级的规范化（`EraseDeadLinalgOp`、`FoldTensorCast*`、`InferStaticShapeOfOperands`）。

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AffineExpr, AffineMap, Attribute, BlockId, Const, Dim, MemRefType, Op as _, OpId, RegionId, ShapedType, TensorType, Type, ValueId};
use mlirformat::dialects::{affine, arith, linalg, tensor};
use mlirformat::{At, Exec, Mapping, SsaCfg};

use super::Canonicalize;
use super::linalg_morph::maps_attr;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

pub struct LinalgFuseElementwise {
    driver: Canonicalize,
}

impl Default for LinalgFuseElementwise {
    fn default() -> Self {
        Self::new()
    }
}

impl LinalgFuseElementwise {
    pub fn new() -> Self {
        let mut driver = Canonicalize::new();
        let rules = driver.rules_mut();
        *rules = RuleTable::new();
        rules.add(FuseElementwiseOps);
        rules.add(FoldFillWithGeneric);
        rules.add(FoldScalarOrSplatConstant);
        rules.add(RemoveOutsDependency);
        rules.add(DeduplicateAndRemoveDead);
        rules.add(RemoveUnusedCycle);
        rules.add(EraseIdentityGeneric);
        rules.add(FoldConstantTranspose);
        rules.add(FoldConstantTransposeNamed);
        Self { driver }
    }
}

impl Pass for LinalgFuseElementwise {
    fn name(&self) -> &str {
        "linalg-fuse-elementwise-ops"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        self.driver.run(cx, ssa, root, exec)
    }
}

// ---- 读 generic ----

/// 一个 generic 的部件
struct Gen {
    op: OpId,
    inputs: Vec<ValueId>,
    outputs: Vec<ValueId>,
    maps: Vec<AffineMap>,
    iterators: Attribute<'static>,
    /// 各循环维是否并行
    parallel: Vec<bool>,
    block: BlockId,
    args: Vec<ValueId>,
    /// 函数体的 op（最后一个是 yield）
    body: Vec<OpId>,
}

impl Gen {
    fn of(ssa: &SsaCfg<'_>, op: OpId, g: &linalg::Generic) -> Option<Self> {
        let maps = linalg::NamedParts::maps_of(&g.indexing_maps)?;
        let Attribute::Array(iters) = &g.iterator_types else { return None };
        let parallel = iters.iter().map(|i| matches!(i, Attribute::Extended { ext, .. } if ext.body.as_deref() == Some("<parallel>"))).collect();
        let &[block] = ssa.region_ref(g.region).blocks() else { return None };
        Some(Gen {
            op,
            inputs: g.inputs.clone(),
            outputs: g.outputs.clone(),
            maps,
            iterators: g.iterator_types.clone(),
            parallel,
            block,
            args: ssa.block(block).args().to_vec(),
            body: ssa.block(block).ops().collect(),
        })
    }

    fn loops(&self) -> usize {
        self.parallel.len()
    }

    fn operands(&self) -> Vec<ValueId> {
        self.inputs.iter().chain(&self.outputs).copied().collect()
    }

    fn yield_op(&self) -> Option<OpId> {
        self.body.last().copied()
    }

    /// 函数体用到了第 `i` 个操作数（MLIR 的 `payloadUsesValueFromOperand`）
    fn uses(&self, ssa: &SsaCfg<'_>, i: usize) -> bool {
        self.args.get(i).is_some_and(|&a| ssa.value(a).has_uses())
    }

    /// 纯张量语义：没有 memref 操作数
    fn pure_tensor(&self, ssa: &SsaCfg<'_>) -> bool {
        self.operands().iter().all(|&v| MemRefType::try_from(ssa.value(v).ty()).is_err())
    }
}

fn ranked_tensor(ty: &Type<'_>) -> bool {
    TensorType::try_from(ty).is_ok_and(|t| t.has_rank())
}

// ---- affine map 小工具（同上游） ----

/// `inversePermutation`：每个维取第一个恰为该维的结果；有维没出现就是 `None`
fn inverse_permutation(m: &AffineMap) -> Option<AffineMap> {
    if m.dims == 0 && m.syms == 0 && m.results.is_empty() {
        return Some(m.clone());
    }
    let mut exprs: Vec<Option<AffineExpr>> = vec![None; m.dims as usize];
    for (i, r) in m.results.iter().enumerate() {
        if let AffineExpr::Dim(d) = r {
            let slot = &mut exprs[*d as usize];
            if slot.is_none() {
                *slot = Some(AffineExpr::Dim(i as u32));
            }
        }
    }
    let seen: Vec<AffineExpr> = exprs.into_iter().flatten().collect();
    (seen.len() == (m.dims + m.syms) as usize).then(|| AffineMap { dims: m.results.len() as u32, syms: 0, results: seen })
}

/// `concatAffineMaps`：结果依次拼起来，维数取最大
fn concat(maps: &[AffineMap]) -> AffineMap {
    let dims = maps.iter().map(|m| m.dims).max().unwrap_or(0);
    let syms = maps.iter().map(|m| m.syms).max().unwrap_or(0);
    AffineMap { dims, syms, results: maps.iter().flat_map(|m| m.results.iter().cloned()).collect() }
}

/// `isPermutation`
fn is_permutation(m: &AffineMap) -> bool {
    if m.results.len() != m.dims as usize || m.syms != 0 {
        return false;
    }
    let mut seen = vec![false; m.dims as usize];
    m.results.iter().all(|r| match r {
        AffineExpr::Dim(d) if !seen[*d as usize] => {
            seen[*d as usize] = true;
            true
        }
        _ => false,
    })
}

/// 去掉某些操作数后剩下的 map 仍能算出循环边界（`canOpOperandsBeDropped`）
fn bounds_computable(maps: &[AffineMap], loops_zero: bool) -> bool {
    if maps.is_empty() {
        return loops_zero;
    }
    inverse_permutation(&concat(maps)).is_some()
}

/// 新建 generic（函数体空着）；可丢弃的属性由调用者决定
fn create_generic(rw: &mut Rewriter<'_, '_>, inputs: Vec<ValueId>, outputs: Vec<ValueId>, maps: &[AffineMap], iterators: Attribute<'static>, before: OpId) -> OpId {
    let result_tensors = outputs.iter().map(|&v| rw.ssa().value(v).ty().owned()).filter(|t| TensorType::try_from(t).is_ok()).collect();
    let g = linalg::Generic { inputs, outputs, indexing_maps: maps_attr(maps), iterator_types: iterators, result_tensors, ..Default::default() };
    rw.create(&g, before)
}

fn body_region(rw: &Rewriter<'_, '_>, op: OpId) -> RegionId {
    rw.ssa().op_ref(op).region(0)
}

fn create_yield(rw: &mut Rewriter<'_, '_>, values: Vec<ValueId>, block: BlockId) {
    rw.create_at(&linalg::Yield { values, ..Default::default() }, At::End(block));
}

// ---- 融合 ----

/// 生产者的操作数 map 换到融合后（消费者）的循环坐标（`getIndexingMapOfProducerOperandsInCoordinatesOfFusedOp`）
fn producer_map_in_fused(arg_map: &AffineMap, producer_result_map: &AffineMap, consumer_map: &AffineMap) -> Option<AffineMap> {
    let inv = inverse_permutation(producer_result_map)?;
    Some(arg_map.compose(&inv).compose(consumer_map))
}

/// 消费者第 `i` 个操作数能与它的生产者融合（`areElementwiseOpsFusable`）；能时返回生产者与它产生这个值的结果序号
fn fusable(ssa: &SsaCfg<'_>, consumer: &Gen, i: usize) -> Option<(Gen, usize)> {
    if i >= consumer.inputs.len() {
        return None;
    }
    let v = consumer.inputs[i];
    let pop = ssa.value(v).defining_op()?;
    let pg = ssa.op_ref(pop).get::<linalg::Generic>()?;
    let producer = Gen::of(ssa, pop, &pg)?;
    if !producer.pure_tensor(ssa) || !ranked_tensor(ssa.value(v).ty()) {
        return None;
    }
    if !producer.parallel.iter().all(|&p| p) {
        return None;
    }
    let consumer_map = &consumer.maps[i];
    if consumer_map.results.len() != producer.loops() {
        return None;
    }
    let r = ssa.op_ref(pop).results().iter().position(|&x| x == v)?;
    let result_map = &producer.maps[producer.inputs.len() + r];
    if !is_permutation(result_map) {
        return None;
    }
    // 消费者有归约维：融合后每个循环维仍要有输入定义它的大小
    if !consumer.parallel.iter().all(|&p| p) {
        let mut covered = vec![false; consumer.loops()];
        let mut cover = |m: &AffineMap| {
            for r in &m.results {
                if let AffineExpr::Dim(d) = r {
                    if let Some(c) = covered.get_mut(*d as usize) {
                        *c = true;
                    }
                }
            }
        };
        for (&o, m) in consumer.operands().iter().zip(&consumer.maps) {
            if o != v {
                cover(m);
            }
        }
        for m in &producer.maps[..producer.inputs.len()] {
            cover(&producer_map_in_fused(m, result_map, consumer_map)?);
        }
        if !covered.iter().all(|&c| c) {
            return None;
        }
    }
    Some((producer, r))
}

/// 生产者融合后还要保留的结果（`getPreservedProducerResults`）
fn preserved_results(ssa: &SsaCfg<'_>, producer: &Gen, consumer: &Gen, fused: usize) -> Vec<bool> {
    let np = producer.inputs.len();
    // 忽略的操作数：(是否生产者, 序号)
    let mut ignore: Vec<(bool, usize)> = vec![(false, fused)];
    let mut keep = vec![false; producer.outputs.len()];
    for (r, k) in keep.iter_mut().enumerate() {
        ignore.push((true, np + r));
        let maps: Vec<AffineMap> = producer
            .maps
            .iter()
            .enumerate()
            .filter(|(i, _)| !ignore.contains(&(true, *i)))
            .chain(consumer.maps.iter().enumerate().filter(|(i, _)| !ignore.contains(&(false, *i))))
            .map(|(_, m)| m.clone())
            .collect();
        let droppable = bounds_computable(&maps, producer.loops() == 0 && consumer.loops() == 0);
        let other_users = ssa.value(ssa.op_ref(producer.op).results()[r]).uses().iter().any(|u| u.op != consumer.op);
        if producer.uses(ssa, np + r) || !droppable || other_users {
            *k = true;
            ignore.pop();
        }
    }
    keep
}

/// 把输入 `i` 的生产者融进消费者（`fuseElementwiseOps`）
fn fuse(rw: &mut Rewriter<'_, '_>, consumer: &Gen, i: usize, producer: &Gen, r: usize) -> bool {
    let ssa = rw.ssa();
    let keep = preserved_results(ssa, producer, consumer, i);
    let np = producer.inputs.len();
    let result_map = producer.maps[np + r].clone();
    let consumer_map = consumer.maps[i].clone();
    let (mut inputs, mut outputs, mut maps) = (Vec::new(), Vec::new(), Vec::new());
    // 3. 消费者在 i 之前的输入；4. 生产者的输入；5. 消费者其余输入
    for k in 0..i {
        inputs.push(consumer.inputs[k]);
        maps.push(consumer.maps[k].clone());
    }
    for k in 0..np {
        inputs.push(producer.inputs[k]);
        let Some(m) = producer_map_in_fused(&producer.maps[k], &result_map, &consumer_map) else { return false };
        maps.push(m);
    }
    for k in i + 1..consumer.inputs.len() {
        inputs.push(consumer.inputs[k]);
        maps.push(consumer.maps[k].clone());
    }
    // 6. 保留的生产者输出；7. 消费者的输出
    for (k, &o) in producer.outputs.iter().enumerate() {
        if keep[k] {
            outputs.push(o);
            let Some(m) = producer_map_in_fused(&producer.maps[np + k], &result_map, &consumer_map) else { return false };
            maps.push(m);
        }
    }
    let nc = consumer.inputs.len();
    for (k, &o) in consumer.outputs.iter().enumerate() {
        outputs.push(o);
        maps.push(consumer.maps[nc + k].clone());
    }
    // 融合后的 maps 要能算出循环边界（`getShapesToLoopsMap`）
    if inverse_permutation(&concat(&maps)).is_none() {
        return false;
    }
    let Some(inv) = inverse_permutation(&result_map) else { return false };
    let consumer_to_producer = inv.compose(&consumer_map);
    let (pblock_ops, cblock_ops) = (producer.body.clone(), consumer.body.clone());
    let has_index = pblock_ops.iter().any(|&o| rw.ssa().op_ref(o).get::<linalg::IndexOp>().is_some());

    let fused = create_generic(rw, inputs, outputs, &maps, consumer.iterators.clone(), consumer.op);
    let region = body_region(rw, fused);
    let block = rw.add_block(region);
    let mut map = Mapping::new();
    // 2. 生产者用到 linalg.index 时：融合后每个循环维一个 index，生产者的 index 换成 affine.apply
    if has_index {
        let mut indices = Vec::new();
        for d in 0..consumer.loops() {
            let ix = rw.create_at(&linalg::IndexOp { dim: Attribute::i64(d as i64), result: Type::Index, ..Default::default() }, At::End(block));
            indices.push(rw.ssa().op_ref(ix).result(0));
        }
        for &o in &pblock_ops {
            let Some(ix) = rw.ssa().op_ref(o).get::<linalg::IndexOp>() else { continue };
            let Ok(d) = ix.dim.int() else { return false };
            let sub = AffineMap { dims: consumer_to_producer.dims, syms: consumer_to_producer.syms, results: vec![consumer_to_producer.results[d as usize].clone()] };
            let ap = rw.create_at(&affine::ApplyOp { map: Attribute::from(&sub), map_operands: indices.clone(), result: Type::Index, ..Default::default() }, At::End(block));
            let (from, to) = (rw.ssa().op_ref(o).result(0), rw.ssa().op_ref(ap).result(0));
            map.map_value(from, to);
        }
    }
    let arg = |rw: &mut Rewriter<'_, '_>, map: &mut Mapping, old: ValueId| {
        let ty = rw.ssa().value(old).ty().clone();
        let new = rw.add_arg(block, ty);
        map.map_value(old, new);
    };
    for k in 0..i {
        arg(rw, &mut map, consumer.args[k]);
    }
    for k in 0..np {
        arg(rw, &mut map, producer.args[k]);
    }
    for k in i + 1..nc {
        arg(rw, &mut map, consumer.args[k]);
    }
    for (k, &a) in producer.args[np..].iter().enumerate() {
        if keep[k] {
            arg(rw, &mut map, a);
        }
    }
    for &a in &consumer.args[nc..] {
        arg(rw, &mut map, a);
    }
    // 8. 克隆生产者函数体（不含 yield 与 index）
    let Some((&pyield, pbody)) = pblock_ops.split_last() else { return false };
    for &o in pbody {
        if rw.ssa().op_ref(o).get::<linalg::IndexOp>().is_none() {
            rw.clone(o, &mut map, At::End(block));
        }
    }
    // 9. 消费者的这个块参数换成生产者交出的值
    let pyields = rw.ssa().op_ref(pyield).operands().to_vec();
    map.map_value(consumer.args[i], map.value(pyields[r]));
    // 10. 克隆消费者函数体
    let Some((&cyield, cbody)) = cblock_ops.split_last() else { return false };
    for &o in cbody {
        rw.clone(o, &mut map, At::End(block));
    }
    // 11. yield
    let mut values: Vec<ValueId> = pyields.iter().enumerate().filter(|(k, _)| keep[*k]).map(|(_, &v)| map.value(v)).collect();
    values.extend(rw.ssa().op_ref(cyield).operands().iter().map(|&v| map.value(v)));
    create_yield(rw, values, block);
    // 只替换消费者的结果（同上游：生产者保留下来的结果的使用不动）
    let kept = keep.iter().filter(|&&k| k).count();
    let new_results = rw.ssa().op_ref(fused).results()[kept..].to_vec();
    rw.replace(consumer.op, &new_results);
    true
}

struct FuseElementwiseOps;

impl<'a> Rule<'a> for FuseElementwiseOps {
    type Root = linalg::Generic;

    fn rewrite(&self, g: &linalg::Generic, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(consumer) = Gen::of(rw.ssa(), op, g) else { return false };
        for i in 0..consumer.inputs.len() + consumer.outputs.len() {
            let Some((producer, r)) = fusable(rw.ssa(), &consumer, i) else { continue };
            // 控制：生产者只有这一处使用（上游 pass 的 `defaultControlFn`：`producer->hasOneUse()`）
            let uses: usize = rw.ssa().op_ref(producer.op).results().iter().map(|&v| rw.ssa().value(v).uses().len()).sum();
            if uses != 1 {
                continue;
            }
            return fuse(rw, &consumer, i, &producer, r);
        }
        false
    }
}

// ---- 其余规则 ----

struct FoldFillWithGeneric;

impl<'a> Rule<'a> for FoldFillWithGeneric {
    type Root = linalg::Generic;

    fn rewrite(&self, g: &linalg::Generic, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(ge) = Gen::of(rw.ssa(), op, g) else { return false };
        if !ge.pure_tensor(rw.ssa()) {
            return false;
        }
        let mut found = false;
        for (i, &v) in ge.inputs.iter().enumerate() {
            if !ge.uses(rw.ssa(), i) {
                continue;
            }
            let Some(fill) = rw.ssa().value(v).defining::<linalg::Fill>() else { continue };
            let value = fill.inputs[0];
            let elem = rw.ssa().value(v).ty().element_type().clone();
            // `convertScalarToDtype`：类型相同时原样；其余转换还没做
            if *rw.ssa().value(value).ty() != elem {
                continue;
            }
            found = true;
            rw.replace_all_uses(ge.args[i], value);
        }
        found
    }
}

struct FoldScalarOrSplatConstant;

impl<'a> Rule<'a> for FoldScalarOrSplatConstant {
    type Root = linalg::Generic;

    fn rewrite(&self, g: &linalg::Generic, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(ge) = Gen::of(rw.ssa(), op, g) else { return false };
        if !ge.pure_tensor(rw.ssa()) {
            return false;
        }
        for (i, &v) in ge.inputs.iter().enumerate() {
            let Some(attr) = rw.behaviors().fold().constant_attr(rw.ctx(), rw.ssa(), v) else { continue };
            let Some(scalar) = scalar_of(&attr) else { continue };
            let n = ge.inputs.len();
            let maps: Vec<AffineMap> = (0..ge.maps.len()).filter(|&k| k != i).map(|k| ge.maps[k].clone()).collect();
            if inverse_permutation(&concat(&maps)).is_none() {
                return false;
            }
            let ty = scalar.ty.clone();
            let c = rw.create(&arith::Constant { value: scalar.into(), result: ty.owned(), ..Default::default() }, op);
            let cv = rw.ssa().op_ref(c).result(0);
            let inputs: Vec<ValueId> = (0..n).filter(|&k| k != i).map(|k| ge.inputs[k]).collect();
            let new = create_generic(rw, inputs, ge.outputs.clone(), &maps, ge.iterators.clone(), op);
            let mut map = Mapping::new();
            map.map_value(ge.args[i], cv);
            let (src, dst) = (rw.ssa().op_ref(op).region(0), body_region(rw, new));
            rw.clone_region(src, dst, &mut map);
            let results = rw.ssa().op_ref(new).results().to_vec();
            rw.replace(op, &results);
            return true;
        }
        false
    }
}

/// 标量常量，或元素为整数 / 浮点的 splat 常量的元素
fn scalar_of(a: &Attribute<'_>) -> Option<Const<'static>> {
    let c = Const::try_from(&a.owned()).ok()?;
    if c.elements {
        let elem = c.ty.element_type().clone();
        if !matches!(elem, Type::Integer { .. } | Type::Index | Type::Float(_)) {
            return None;
        }
        return c.splat_value().map(|v| Const::scalar(v, elem));
    }
    matches!(c.ty, Type::Integer { .. } | Type::Index | Type::Float(_)).then_some(c)
}

struct RemoveOutsDependency;

impl<'a> Rule<'a> for RemoveOutsDependency {
    type Root = linalg::Generic;

    fn rewrite(&self, g: &linalg::Generic, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(ge) = Gen::of(rw.ssa(), op, g) else { return false };
        let n = ge.inputs.len();
        let mut changed = false;
        for (k, &v) in ge.outputs.iter().enumerate() {
            if ge.uses(rw.ssa(), n + k) {
                continue;
            }
            let ty = rw.ssa().value(v).ty().owned();
            let Some(s) = TensorType::try_from(&ty).ok().filter(|t| t.has_rank()).map(|t| t.shaped()) else { continue };
            // 稀疏张量留给稀疏化
            if !s.extras.is_empty() {
                continue;
            }
            if rw.ssa().value(v).defining::<tensor::EmptyOp>().is_some() {
                continue;
            }
            let shape = s.shape.clone().unwrap_or_default();
            let mut dynamic = Vec::new();
            for (d, dim) in shape.iter().enumerate() {
                if matches!(dim, Dim::Dynamic) {
                    let c = rw.create(&arith::Constant { value: Attribute::of_int(d as i128, Type::Index), result: Type::Index, ..Default::default() }, op);
                    let cv = rw.ssa().op_ref(c).result(0);
                    let dm = rw.create(&tensor::DimOp { source: v, index: cv, result: Type::Index, ..Default::default() }, op);
                    dynamic.push(rw.ssa().op_ref(dm).result(0));
                }
            }
            let e = rw.create(&tensor::EmptyOp { dynamic_sizes: dynamic, result: ty, ..Default::default() }, op);
            let ev = rw.ssa().op_ref(e).result(0);
            rw.set_operand(op, n + k, ev);
            changed = true;
        }
        changed
    }
}

/// 结果没人用、且输出参数要么函数体不读、要么只流进同位置的 yield（`isResultValueDead`）
fn result_dead(ssa: &SsaCfg<'_>, ge: &Gen, k: usize) -> bool {
    if ssa.value(ssa.op_ref(ge.op).results()[k]).has_uses() {
        return false;
    }
    let n = ge.inputs.len();
    if !ge.uses(ssa, n + k) {
        return true;
    }
    let arg = ge.args[n + k];
    let [u] = ssa.value(arg).uses() else { return false };
    let user = u.op;
    if ssa.op_ref(user).results().iter().any(|&r| ssa.value(r).has_uses()) {
        return false;
    }
    if ssa.op_ref(user).get::<linalg::Yield>().is_none() {
        return false;
    }
    ssa.op_ref(user).operands().get(k) == Some(&arg)
}

struct DeduplicateAndRemoveDead;

impl<'a> Rule<'a> for DeduplicateAndRemoveDead {
    type Root = linalg::Generic;

    fn rewrite(&self, g: &linalg::Generic, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some(ge) = Gen::of(ssa, op, g) else { return false };
        let n = ge.inputs.len();
        let all = ge.operands();
        let loops_zero = ge.loops() == 0;
        // 已丢掉的操作数（全部操作数里的序号）
        let mut dropped: Vec<usize> = Vec::new();
        let can_drop = |dropped: &[usize]| {
            let maps: Vec<AffineMap> = ge.maps.iter().enumerate().filter(|(i, _)| !dropped.contains(i)).map(|(_, m)| m.clone()).collect();
            bounds_computable(&maps, loops_zero)
        };
        // 输入：原序号 → 新序号
        let mut ins_pos: Vec<Option<usize>> = vec![None; n];
        let (mut new_inputs, mut new_maps): (Vec<ValueId>, Vec<AffineMap>) = (Vec::new(), Vec::new());
        let mut seen: Vec<(ValueId, AffineMap, usize)> = Vec::new();
        for i in 0..n {
            if !ge.uses(ssa, i) {
                dropped.push(i);
                if can_drop(&dropped) {
                    continue;
                }
                dropped.pop();
            }
            if let Some((_, _, p)) = seen.iter().find(|(v, m, _)| *v == all[i] && *m == ge.maps[i]) {
                ins_pos[i] = Some(*p);
                dropped.push(i);
                continue;
            }
            ins_pos[i] = Some(new_inputs.len());
            seen.push((all[i], ge.maps[i].clone(), new_inputs.len()));
            new_inputs.push(all[i]);
            new_maps.push(ge.maps[i].clone());
        }
        // 输出
        let m = ge.outputs.len();
        let mut outs_pos: Vec<Option<usize>> = vec![None; m];
        let mut new_outputs: Vec<ValueId> = Vec::new();
        let Some(y) = ge.yield_op() else { return false };
        let yields = ssa.op_ref(y).operands().to_vec();
        let mut seen_out: Vec<(ValueId, AffineMap, ValueId, usize)> = Vec::new();
        let pure = ge.pure_tensor(ssa);
        for k in 0..m {
            let idx = n + k;
            if !pure {
                outs_pos[k] = Some(new_outputs.len());
                new_outputs.push(all[idx]);
                new_maps.push(ge.maps[idx].clone());
                continue;
            }
            let Some(&yv) = yields.get(k) else { return false };
            if result_dead(ssa, &ge, k) {
                dropped.push(idx);
                if can_drop(&dropped) {
                    continue;
                }
                dropped.pop();
            }
            if !ge.uses(ssa, idx) {
                if let Some((_, _, _, p)) = seen_out.iter().find(|(v, mm, yy, _)| *v == all[idx] && *mm == ge.maps[idx] && *yy == yv) {
                    outs_pos[k] = Some(*p);
                    dropped.push(idx);
                    continue;
                }
            }
            outs_pos[k] = Some(new_outputs.len());
            seen_out.push((all[idx], ge.maps[idx].clone(), yv, new_outputs.len()));
            new_outputs.push(all[idx]);
            new_maps.push(ge.maps[idx].clone());
        }
        if new_inputs.len() + new_outputs.len() == all.len() {
            return false;
        }
        let attrs = ssa.op_ref(op).attrs().to_vec();
        let lib = g.library_call.clone();
        let doc = g.doc.clone();
        let result_tensors: Vec<Type<'static>> = new_outputs.iter().map(|&v| ssa.value(v).ty().owned()).filter(|t| TensorType::try_from(t).is_ok()).collect();
        let (nin, nout) = (new_inputs.len(), new_outputs.len());
        let ng = linalg::Generic { inputs: new_inputs, outputs: new_outputs, indexing_maps: maps_attr(&new_maps), iterator_types: ge.iterators.clone(), doc, library_call: lib, result_tensors, ..Default::default() };
        let mut st = ng.state();
        st.attrs = attrs;
        st.loc = rw.ssa().op_ref(op).loc().cloned();
        let new = rw.create_state(String::from("linalg.generic"), st, At::Before(op));
        let region = body_region(rw, new);
        let block = rw.add_block(region);
        // 新块参数：按新序号建，类型取第一个落到该序号的原参数的
        let mut in_args: Vec<ValueId> = Vec::new();
        for p in 0..nin {
            let Some(i) = ins_pos.iter().position(|q| *q == Some(p)) else { return false };
            let ty = rw.ssa().value(ge.args[i]).ty().clone();
            in_args.push(rw.add_arg(block, ty));
        }
        let mut out_args: Vec<ValueId> = Vec::new();
        for p in 0..nout {
            let Some(k) = outs_pos.iter().position(|q| *q == Some(p)) else { return false };
            let ty = rw.ssa().value(ge.args[n + k]).ty().clone();
            out_args.push(rw.add_arg(block, ty));
        }
        // 原块参数 → 新块参数（丢掉的参数已没有使用，随便给自己）
        let mut repl: Vec<ValueId> = ge.args.clone();
        for (i, p) in ins_pos.iter().enumerate() {
            if let Some(p) = p {
                repl[i] = in_args[*p];
            }
        }
        for (k, p) in outs_pos.iter().enumerate() {
            if let Some(p) = p {
                repl[n + k] = out_args[*p];
            }
        }
        // 输出变了：yield 只交留下的
        if out_args.len() != m {
            let mut vals: Vec<Option<ValueId>> = vec![None; out_args.len()];
            for (k, p) in outs_pos.iter().enumerate() {
                if let Some(p) = p {
                    vals[*p] = Some(yields[k]);
                }
            }
            let vals: Vec<ValueId> = vals.into_iter().flatten().collect();
            rw.create(&linalg::Yield { values: vals, ..Default::default() }, y);
            rw.erase(y);
        }
        rw.merge_blocks(ge.block, block, &repl);
        let old = rw.ssa().op_ref(op).results().to_vec();
        let made = rw.ssa().op_ref(new).results().to_vec();
        for (k, p) in outs_pos.iter().enumerate() {
            if let Some(p) = p {
                rw.replace_all_uses(old[k], made[*p]);
            }
        }
        rw.erase(op);
        true
    }
}

struct RemoveUnusedCycle;

impl<'a> Rule<'a> for RemoveUnusedCycle {
    type Root = linalg::Generic;

    fn rewrite(&self, g: &linalg::Generic, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(ge) = Gen::of(rw.ssa(), op, g) else { return false };
        if !ge.pure_tensor(rw.ssa()) {
            return false;
        }
        let n = ge.inputs.len();
        let mut changed = false;
        for k in 0..ge.outputs.len() {
            let ssa = rw.ssa();
            if ssa.value(ssa.op_ref(op).results()[k]).has_uses() {
                continue;
            }
            let arg = ge.args[n + k];
            let [u] = ssa.value(arg).uses() else { continue };
            let cycle = u.op;
            let [r] = ssa.op_ref(cycle).results() else { continue };
            let [cu] = ssa.value(*r).uses() else { continue };
            if ssa.op_ref(cu.op).get::<linalg::Yield>().is_none() || ssa.op_ref(cu.op).operands().get(k) != Some(r) {
                continue;
            }
            rw.replace(cycle, &[arg]);
            changed = true;
        }
        changed
    }
}

/// 函数体只把块参数原样交出、各 map 相同（`EraseIdentityLinalgOp<GenericOp>`，纯张量语义）
struct EraseIdentityGeneric;

impl<'a> Rule<'a> for EraseIdentityGeneric {
    type Root = linalg::Generic;

    fn rewrite(&self, g: &linalg::Generic, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(ge) = Gen::of(rw.ssa(), op, g) else { return false };
        if ge.maps.windows(2).any(|w| w[0] != w[1]) || ge.body.len() != 1 || !ge.pure_tensor(rw.ssa()) {
            return false;
        }
        let ops = ge.operands();
        let yields = rw.ssa().op_ref(ge.body[0]).operands().to_vec();
        let mut out = Vec::new();
        for (k, y) in yields.iter().enumerate() {
            let Some(a) = ge.args.iter().position(|x| x == y) else { return false };
            let v = ops[a];
            let rty = rw.ssa().value(rw.ssa().op_ref(op).results()[k]).ty().owned();
            if *rw.ssa().value(v).ty() != rty {
                // 动态维变静态：tensor.cast（稀疏转换还没做）
                if rw.ssa().value(v).ty().shaped().is_some_and(|s| !s.extras.is_empty()) || rty.shaped().is_some_and(|s| !s.extras.is_empty()) {
                    return false;
                }
                let c = rw.create(&tensor::CastOp { source: v, dest: rty, ..Default::default() }, op);
                out.push(rw.ssa().op_ref(c).result(0));
            } else {
                out.push(v);
            }
        }
        rw.replace(op, &out);
        true
    }
}

/// 常量的转置（或复制）在编译期算出（`FoldConstantTranspose`）：一进一出、maps 是置换、函数体只交出输入参数
fn fold_constant_transpose(rw: &mut Rewriter<'_, '_>, op: OpId, input: ValueId, output: ValueId, maps: &[AffineMap], body: &[OpId], args: &[ValueId]) -> bool {
    let ssa = rw.ssa();
    let out_ty = ssa.value(output).ty().owned();
    let in_ty = ssa.value(input).ty().owned();
    let (Some(out_dims), Some(in_dims)) = (out_ty.dims(), in_ty.dims()) else { return false };
    if out_dims.iter().chain(&in_dims).any(|&d| d < 0) || TensorType::try_from(&out_ty).is_err() {
        return false;
    }
    if out_ty.element_type() != in_ty.element_type() || !matches!(out_ty.element_type(), Type::Integer { .. } | Type::Index | Type::Float(_)) {
        return false;
    }
    if maps.len() != 2 || !maps.iter().all(is_permutation) {
        return false;
    }
    // 输出参数不能被读；函数体只有 yield 交出第 0 个参数
    if args.len() != 2 || ssa.value(args[1]).has_uses() && !(body.len() == 1 && ssa.op_ref(body[0]).operands().iter().all(|&v| v == args[0])) {
        return false;
    }
    if body.len() != 1 || !ssa.op_ref(body[0]).operands().iter().all(|&v| v == args[0]) {
        return false;
    }
    let Some(attr) = rw.behaviors().fold().constant_attr(rw.ctx(), rw.ssa(), input) else { return false };
    let Ok(c) = Const::try_from(&attr) else { return false };
    if !c.elements {
        return false;
    }
    // 控制：常量只有这一处使用
    let Some(def) = rw.ssa().value(input).defining_op() else { return false };
    let uses: usize = rw.ssa().op_ref(def).results().iter().map(|&v| rw.ssa().value(v).uses().len()).sum();
    if uses != 1 {
        return false;
    }
    let total: usize = out_dims.iter().map(|&d| d as usize).product();
    let values: Vec<_> = if c.values.len() == 1 { vec![c.values[0]; in_dims.iter().map(|&d| d as usize).product()] } else { c.values.clone() };
    let pos = |m: &AffineMap| -> Vec<usize> { m.results.iter().map(|r| if let AffineExpr::Dim(d) = r { *d as usize } else { 0 }).collect() };
    let (ip, op_) = (pos(&maps[0]), pos(&maps[1]));
    // 循环边界：输出各维的大小按输出 map 落到循环维
    let loops = maps[1].dims as usize;
    let mut bounds = vec![1usize; loops];
    for (k, &d) in op_.iter().enumerate() {
        bounds[d] = out_dims[k] as usize;
    }
    let mut out = vec![values[0]; total];
    let mut idx = vec![0usize; loops];
    for lin in 0..total {
        let mut t = lin;
        for d in (0..loops).rev() {
            idx[d] = t % bounds[d];
            t /= bounds[d];
        }
        let (mut dst, mut src) = (0usize, 0usize);
        for k in 0..out_dims.len() {
            dst = dst * out_dims[k] as usize + idx[op_[k]];
            src = src * in_dims[k] as usize + idx[ip[k]];
        }
        out[dst] = values[src];
    }
    let folded = Const { ty: out_ty.clone(), values: out, elements: true };
    let k = rw.create(&arith::Constant { value: folded.into(), result: out_ty, ..Default::default() }, op);
    let v = rw.ssa().op_ref(k).result(0);
    rw.replace(op, &[v]);
    true
}

struct FoldConstantTranspose;

impl<'a> Rule<'a> for FoldConstantTranspose {
    type Root = linalg::Generic;

    fn rewrite(&self, g: &linalg::Generic, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(ge) = Gen::of(rw.ssa(), op, g) else { return false };
        if ge.inputs.len() != 1 || ge.outputs.len() != 1 {
            return false;
        }
        fold_constant_transpose(rw, op, ge.inputs[0], ge.outputs[0], &ge.maps, &ge.body, &ge.args)
    }
}

struct FoldConstantTransposeNamed;

impl<'a> Rule<'a> for FoldConstantTransposeNamed {
    type Root = linalg::Transpose;

    fn rewrite(&self, t: &linalg::Transpose, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        use linalg::NamedStructured;
        let p = t.parts(rw.ssa());
        let (Some(maps), [input], [output]) = (p.maps.clone(), p.inputs, p.outputs) else { return false };
        let (input, output) = (*input, *output);
        let Some(&block) = rw.ssa().region_ref(p.region).blocks().first() else { return false };
        let body: Vec<OpId> = rw.ssa().block(block).ops().collect();
        let args = rw.ssa().block(block).args().to_vec();
        fold_constant_transpose(rw, op, input, output, &maps, &body, &args)
    }
}
