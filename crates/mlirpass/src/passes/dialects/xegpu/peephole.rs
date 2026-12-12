//! `xegpu-optimize-peephole`（MLIR `XeGPUPeepHoleOptimizer.cpp`），只对 pvc / bmg / cri：
//!
//! 1. 先跑数组长优化（见 [`super::array_length`]）；
//! 2. 转置读（lane 布局 `[n, 1]`、lane 数据 `[1, k]`、元素不到 32 位）：k 个元素拼成一个 `k × 位宽` 位的整数，
//!    描述符改成硬件转置块读支持的最大形状，`load_nd` 拆成若干块读，`insert_strided_slice` 拼起来再
//!    `vector.bitcast` 回原类型；数组长 > 1 的读按块分开，`vector.extract` 直接取对应块；
//! 3. 两维的 `vector.multi_reduction`（结果带子组布局）拆成先 lane 内、再跨 lane 的两个一维归约，末尾接
//!    `xegpu.convert_layout` 把拆后的布局接回原布局；
//!
//! 最后折叠一遍并去掉临时布局属性（值为布局的可丢弃属性，MLIR `removeTemporaryLayoutAttrs`）。

use alloc::format;
use alloc::vec::Vec;

use mlircontext::{ApFloat, ApInt, Attribute, Const, Dim, MemRefType, OpId, Scalar, Type, ValueId};
use mlirformat::dialects::{arith, gpu, memref, vector, xegpu};
use mlirformat::{Def, Exec, SsaCfg};

use super::array_length::{OptimizeCreateNdDesc, OptimizeLoadNd, UpdateExtractStridedSlice};
use super::layout::{Layout, TensorDesc};
use super::{block_io, chip};
use crate::passes::Canonicalize;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

const DYNAMIC: i64 = Dim::DYNAMIC;

/// xegpu 窥孔优化
pub struct XeGPUPeepholeOptimizer {
    array_length: Canonicalize,
    peephole: Canonicalize,
    cleanup: Canonicalize,
}

impl Default for XeGPUPeepholeOptimizer {
    fn default() -> Self {
        Self::new()
    }
}

impl XeGPUPeepholeOptimizer {
    pub fn new() -> Self {
        let mut rules = RuleTable::new();
        rules.add(OptimizeCreateNdDesc).add(OptimizeLoadNd).add(UpdateExtractStridedSlice);
        // 同 `applyPatternsGreedily` 的缺省：后序、从后往前
        let mut array_length = Canonicalize::new().top_down(false);
        *array_length.rules_mut() = rules;
        // 上游是部分转换：先序处理、不折叠
        let mut rules = RuleTable::new();
        rules.add(TransposeLoads).add(SplitReduction2d);
        let mut peephole = Canonicalize::new().fold(false);
        *peephole.rules_mut() = rules;
        let mut cleanup = Canonicalize::new().top_down(false);
        *cleanup.rules_mut() = RuleTable::new();
        Self { array_length, peephole, cleanup }
    }
}

impl Pass for XeGPUPeepholeOptimizer {
    fn name(&self) -> &str {
        "xegpu-optimize-peephole"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let supported = ssa.op(op).preorder().any(|o| ssa.op(o).get::<gpu::Func>().is_some() && block_io(chip(ssa, o).as_deref()));
        if !supported {
            return Ok(());
        }
        self.array_length.run(cx, ssa, op, exec)?;
        self.peephole.run(cx, ssa, op, exec)?;
        self.cleanup.run(cx, ssa, op, exec)?;
        let ops: Vec<OpId> = ssa.op(op).preorder().collect();
        for o in ops {
            ssa.op_mut(o).attrs_mut().retain(|a| a.value.as_ref().is_none_or(|v| Layout::of_attr(v).is_none()));
        }
        Ok(())
    }
}

/// 静态值或 SSA 值（MLIR `OpFoldResult`）
#[derive(Clone, Copy)]
enum Ofr {
    C(i64),
    V(ValueId),
}

/// 静态数组与动态值合成混写的一组（`DYNAMIC` 处依次取动态值）
fn mixed(statics: &[i64], dynamic: &[ValueId]) -> Vec<Ofr> {
    let mut d = dynamic.iter();
    statics.iter().map(|&s| if s == DYNAMIC { d.next().map_or(Ofr::C(s), |&v| Ofr::V(v)) } else { Ofr::C(s) }).collect()
}

fn split_mixed(xs: &[Ofr]) -> (Vec<ValueId>, Attribute<'static>) {
    let dynamic = xs.iter().filter_map(|x| if let Ofr::V(v) = x { Some(*v) } else { None }).collect();
    let statics: Vec<i64> = xs.iter().map(|x| if let Ofr::C(k) = x { *k } else { DYNAMIC }).collect();
    (dynamic, Attribute::dense_i64(&statics))
}

fn index(rw: &mut Rewriter<'_, '_>, k: i64, before: OpId) -> ValueId {
    rw.create_value(&arith::Constant { value: Attribute::integer(i128::from(k), Type::Index), result: Type::Index, ..Default::default() }, before)
}

fn value_of(rw: &mut Rewriter<'_, '_>, x: Ofr, before: OpId) -> ValueId {
    match x {
        Ofr::C(k) => index(rw, k, before),
        Ofr::V(v) => v,
    }
}

fn addi(rw: &mut Rewriter<'_, '_>, lhs: ValueId, rhs: ValueId, before: OpId) -> ValueId {
    rw.create_value(&arith::AddI { lhs, rhs, result: Type::Index, ..Default::default() }, before)
}

/// 除以常数：2 的幂用逻辑右移
fn divide(rw: &mut Rewriter<'_, '_>, v: ValueId, k: i64, before: OpId) -> ValueId {
    if k > 0 && k & (k - 1) == 0 {
        let s = index(rw, i64::from(k.trailing_zeros()), before);
        return rw.create_value(&arith::ShRUI { lhs: v, rhs: s, result: Type::Index, ..Default::default() }, before);
    }
    let c = index(rw, k, before);
    rw.create_value(&arith::DivUI { lhs: v, rhs: c, result: Type::Index, ..Default::default() }, before)
}

/// 转置窥孔的对象：元素不到 32 位，lane 布局 `[n, 1]`（n ≠ 1），lane 数据 `[1, k]`（k ≠ 1）
fn transpose_candidate(td: &TensorDesc) -> bool {
    let Some(layout) = &td.layout else { return false };
    let (lanes, data) = (layout.lane_layout(), layout.lane_data());
    td.elem_bits().is_some_and(|b| b < 32) && lanes.len() == 2 && data.len() == 2 && lanes[0] != 1 && lanes[1] == 1 && data[0] == 1 && data[1] != 1
}

/// 带转置的 2D 块读支持的（宽, 高）（`Subgroup2DBlockLoadInstruction`；三种芯片相同，块数都只能是 1）
fn transpose_block(bits: u32) -> Option<(&'static [i64], &'static [i64])> {
    Some(match bits {
        4 => (&[64], &[16, 32]),
        8 => (&[32], &[16, 32]),
        16 => (&[16], &[16, 32]),
        32 => (&[8], &[16, 32]),
        _ => return None,
    })
}

/// 候选里整除 `dim` 的最大者（MLIR `getLargestDivisor`）
fn largest_divisor(dim: i64, candidates: &[i64]) -> Option<i64> {
    candidates.iter().copied().filter(|&c| c != 0 && dim % c == 0).max()
}

/// 改写后的描述符（MLIR `tryOptimize`）：k 个元素拼成一个整数，形状取硬件支持且整除所需形状的最大者
fn optimized(td: &TensorDesc) -> Option<TensorDesc> {
    let layout = td.layout.as_ref()?;
    let inner = layout.lane_data()[1];
    let [rows, cols] = td.shape[..] else { return None };
    let bits = td.elem_bits()? * u32::try_from(inner).ok()?;
    let (widths, heights) = transpose_block(bits)?;
    let h = largest_divisor(rows, heights)?;
    let w = largest_divisor(cols * td.array_length() / inner, widths)?;
    let mut new = td.clone().with_int_elem(bits);
    new.shape = alloc::vec![h, w];
    new.set_array_length(1);
    new.layout = Some(Layout::lanes(&layout.lane_layout(), &[1, 1], layout.field("order").map(alloc::string::String::from)));
    Some(new)
}

/// 描述符的形状与步长（MLIR `getMixedSizes` / `getMixedStrides`）
fn mixed_sizes(rw: &Rewriter<'_, '_>, c: &xegpu::CreateNdDescOp) -> Option<(Vec<Ofr>, Vec<Ofr>)> {
    if let (Some(shape), Some(strides)) = (&c.const_shape, &c.const_strides) {
        return Some((mixed(&shape.dense_values()?, &c.shape), mixed(&strides.dense_values()?, &c.strides)));
    }
    let ty = rw.ssa().value(c.source).ty();
    let (strides, _) = MemRefType::try_from(ty).ok()?.strides_and_offset()?;
    Some((ty.dims()?.into_iter().map(Ofr::C).collect(), strides.into_iter().map(Ofr::C).collect()))
}

fn zeros(rw: &mut Rewriter<'_, '_>, ty: &Type<'static>, before: OpId) -> Option<ValueId> {
    let value = Attribute::from(Const::splat(Scalar::zero(ty.element_type())?, ty.clone()));
    Some(rw.create_value(&arith::Constant { value, result: ty.clone(), ..Default::default() }, before))
}

/// 按硬件块形状逐块读，拼进 `data`（MLIR `generateLoads`）
fn generate_loads(rw: &mut Rewriter<'_, '_>, mut data: ValueId, offsets: &[Ofr], desc: ValueId, new: &TensorDesc, l: &xegpu::LoadNdOp, before: OpId) -> Option<ValueId> {
    let n = offsets.len();
    let x0 = value_of(rw, offsets[n - 2], before);
    let y0 = value_of(rw, offsets[n - 1], before);
    let data_ty = rw.ssa().value(data).ty().owned();
    let shape = data_ty.dims()?;
    let block = &new.shape;
    let block_ty = Type::vector(block, &[], data_ty.element_type().clone());
    let layout = new.layout.as_ref().map(Layout::attr);
    for h in 0..shape[0] / block[0] {
        for w in 0..shape[1] / block[1] {
            let (dx, dy) = (h * block[0], w * block[1]);
            let k = index(rw, dx, before);
            let x = addi(rw, x0, k, before);
            let k = index(rw, dy, before);
            let y = addi(rw, y0, k, before);
            let load = xegpu::LoadNdOp {
                tensor_desc: desc,
                offsets: alloc::vec![x, y],
                const_offsets: Attribute::dense_i64(&[DYNAMIC, DYNAMIC]),
                layout: layout.clone(),
                value: block_ty.clone(),
                ..l.clone()
            };
            let part = rw.create_value(&load, before);
            let insert = vector::InsertStridedSliceOp {
                value_to_store: part,
                dest: data,
                offsets: Attribute::int_array(&[dx, dy]),
                strides: Attribute::int_array(&[1, 1]),
                result: data_ty.clone(),
                ..Default::default()
            };
            data = rw.create_value(&insert, before);
        }
    }
    Some(data)
}

/// 数组长 > 1 的读：各使用者都是常数下标的 `vector.extract`
fn extract_users(rw: &Rewriter<'_, '_>, load: OpId) -> Option<Vec<(OpId, usize)>> {
    let v = rw.ssa().op(load).result(0);
    rw.ssa()
        .value(v)
        .uses()
        .iter()
        .map(|u| {
            let e = rw.ssa().op(u.op).get::<vector::ExtractOp>()?;
            let pos = e.static_position.dense_values()?;
            match pos[..] {
                [p] if p != DYNAMIC && e.dynamic_position.is_empty() => Some((u.op, usize::try_from(p).ok()?)),
                _ => None,
            }
        })
        .collect()
}

/// 改写一个 `load_nd`（MLIR `XeGPULoadNdDescOpPattern`）
fn rewrite_load(rw: &mut Rewriter<'_, '_>, op: OpId, td: &TensorDesc, new: &TensorDesc, desc: ValueId, inner: i64) -> Option<()> {
    let l = rw.ssa().op(op).get::<xegpu::LoadNdOp>()?.clone();
    let mut offsets = mixed(&l.const_offsets.dense_values()?, &l.offsets);
    let n = offsets.len();
    let last = value_of(rw, offsets[n - 1], op);
    offsets[n - 1] = Ofr::V(divide(rw, last, inner, op));
    let mut shape = td.shape.clone();
    *shape.last_mut()? /= inner;
    let data_ty = Type::vector(&shape, &[], Type::int(new.elem_bits()?));
    let arrays = td.array_length();
    if arrays <= 1 {
        let zero = zeros(rw, &data_ty, op)?;
        let data = generate_loads(rw, zero, &offsets, desc, new, &l, op)?;
        let cast = rw.create_value(&vector::BitCastOp { source: data, result: l.value.clone(), ..Default::default() }, op);
        rw.replace(op, &[cast]);
        return Some(());
    }
    let users = extract_users(rw, op)?;
    let slice_ty = Type::vector(&td.shape, &[], l.value.element_type().clone());
    let mut slices = Vec::new();
    for i in 0..arrays {
        let zero = zeros(rw, &data_ty, op)?;
        // 每块的 Y 偏移依次加上块宽
        let y = value_of(rw, offsets[n - 1], op);
        let k = index(rw, i * shape[1], op);
        offsets[n - 1] = Ofr::V(addi(rw, y, k, op));
        let data = generate_loads(rw, zero, &offsets, desc, new, &l, op)?;
        slices.push(rw.create_value(&vector::BitCastOp { source: data, result: slice_ty.clone(), ..Default::default() }, op));
    }
    for (e, p) in users {
        rw.replace(e, &[*slices.get(p)?]);
    }
    rw.erase(op);
    Some(())
}

/// 转置读的描述符与其各 `load_nd`（MLIR `XeGPUCreateNdDescOpPattern` + `XeGPULoadNdDescOpPattern`）
struct TransposeLoads;

impl<'a> Rule<'a> for TransposeLoads {
    type Root = xegpu::CreateNdDescOp;

    fn rewrite(&self, c: &xegpu::CreateNdDescOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(td) = TensorDesc::parse(&c.tensor_desc) else { return false };
        if !transpose_candidate(&td) || !block_io(chip(rw.ssa(), op).as_deref()) {
            return false;
        }
        let Some(new) = optimized(&td) else { return false };
        let Some((mut sizes, mut strides)) = mixed_sizes(rw, c) else { return false };
        // 只做行主序
        if strides.len() < 2 || !matches!(strides.last(), Some(Ofr::C(1))) {
            return false;
        }
        // 使用者都得是带偏移的 `load_nd`；数组长 > 1 时其使用者都得是常数下标的 `vector.extract`
        let desc = rw.ssa().op(op).result(0);
        let loads: Vec<OpId> = rw.ssa().value(desc).uses().iter().map(|u| u.op).collect();
        for &u in &loads {
            let Some(l) = rw.ssa().op(u).get::<xegpu::LoadNdOp>() else { return false };
            if l.const_offsets.dense_values().is_none_or(|o| o.len() < 2) || (td.array_length() > 1 && extract_users(rw, u).is_none()) {
                return false;
            }
        }
        let inner = td.layout.as_ref().map_or(1, |l| l.lane_data()[1]);
        let last = sizes.len() - 1;
        let v = value_of(rw, sizes[last], op);
        sizes[last] = Ofr::V(divide(rw, v, inner, op));
        let k = strides.len() - 2;
        let v = value_of(rw, strides[k], op);
        strides[k] = Ofr::V(divide(rw, v, inner, op));
        // 静态形状的 memref 取基址
        let mut source = c.source;
        let src_ty = rw.ssa().value(source).ty().owned();
        if MemRefType::try_from(&src_ty).is_ok() && src_ty.dims().is_some_and(|d| !d.contains(&DYNAMIC)) {
            let p = rw.create_value(&memref::ExtractAlignedPointerAsIndexOp { source, aligned_pointer: Type::Index, ..Default::default() }, op);
            source = rw.create_value(&arith::IndexCast { input: p, out: Type::int(64), ..Default::default() }, op);
        }
        let (shape, const_shape) = split_mixed(&sizes);
        let (strides, const_strides) = split_mixed(&strides);
        let d = xegpu::CreateNdDescOp { source, shape, strides, const_shape: Some(const_shape), const_strides: Some(const_strides), tensor_desc: new.ty(), ..Default::default() };
        let d = rw.create_value(&d, op);
        for l in loads {
            if rewrite_load(rw, l, &td, &new, d, inner).is_none() {
                return true;
            }
        }
        rw.erase(op);
        true
    }
}

/// 值的布局（MLIR `getDistributeLayoutAttr`）：`load_nd` 取其 `layout`，其余取临时属性 `layout_result_<i>`
fn layout_of(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<Layout> {
    let Def::Result(op, i) = rw.ssa().value(v).def() else { return None };
    if let Some(l) = rw.ssa().op(op).get::<xegpu::LoadNdOp>() {
        return l.layout.as_ref().and_then(Layout::of_attr);
    }
    let name = format!("layout_result_{i}");
    rw.ssa().op(op).attrs().iter().find(|a| *a.name == *name).and_then(|a| a.value.as_ref()).and_then(Layout::of_attr)
}

/// 归约的中性值（MLIR `createReductionNeutralValue`）
fn neutral(kind: &str, ty: &Type<'static>) -> Option<Attribute<'static>> {
    let elem = ty.element_type();
    let int = |v: i128| elem.int_width().map(|(w, _)| Scalar::Int(ApInt::new(w, v)));
    let float = |x: f64| match elem {
        Type::Float(k) => ApFloat::from_f64(*k, x).map(Scalar::Float),
        _ => None,
    };
    let s = match kind {
        "add" | "xor" | "or" | "maxui" => Scalar::zero(elem)?,
        "mul" | "and" => int(1).or_else(|| float(1.0))?,
        "minsi" => elem.int_width().map(|(w, _)| Scalar::Int(ApInt::signed_max(w)))?,
        "minui" => int(-1)?,
        "maxsi" => elem.int_width().map(|(w, _)| Scalar::Int(ApInt::signed_min(w)))?,
        "minnumf" | "minimumf" => float(f64::INFINITY)?,
        "maxnumf" | "maximumf" => float(f64::NEG_INFINITY)?,
        _ => return None,
    };
    Some(Attribute::from(Const::splat(s, ty.clone())))
}

/// 两维归约拆成 lane 内、跨 lane 两步（MLIR `MultiRed2dOpPattern`）
struct SplitReduction2d;

impl<'a> Rule<'a> for SplitReduction2d {
    type Root = vector::MultiDimReductionOp;

    fn rewrite(&self, m: &vector::MultiDimReductionOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(dims) = m.reduction_dims.dense_values().filter(|d| d.len() == 2) else { return false };
        let Some(res) = layout_of(rw, rw.ssa().op(op).result(0)).filter(Layout::for_subgroup) else { return false };
        // 先归约不跨 lane 的维（lane 布局为 1）
        let lanes = res.root().lane_layout();
        let (mut intra, mut cross) = (None, None);
        for &d in &dims {
            if usize::try_from(d).ok().and_then(|i| lanes.get(i)) == Some(&1) {
                intra = Some(d);
            } else {
                cross = Some(d);
            }
        }
        let (intra, cross) = match (intra, cross) {
            (Some(i), Some(c)) => (i, c),
            _ => (dims[0], dims[1]),
        };
        let cross = if cross > intra { cross - 1 } else { cross };
        // 拆后的自然布局：slice<slice<源, [intra]>, [cross]>
        let src_layout = match &res {
            Layout::Slice(parent, _) => Some((**parent).clone()),
            Layout::Plain(_) => layout_of(rw, m.source),
        };
        let post = src_layout.map(|s| s.slice(&[intra]).slice(&[cross]));
        let src_ty = rw.ssa().value(m.source).ty().owned();
        let Some(mut shape) = src_ty.dims() else { return false };
        shape.remove(intra as usize);
        let acc_ty = Type::vector(&shape, &[], src_ty.element_type().clone());
        let kind = match &m.kind {
            Attribute::Extended { ext, .. } => ext.body.as_deref().unwrap_or("").trim().trim_start_matches('<').trim_end_matches('>').trim(),
            _ => return false,
        };
        let Some(init) = neutral(kind, &acc_ty) else { return false };
        let init = rw.create_value(&arith::Constant { value: init, result: acc_ty.clone(), ..Default::default() }, op);
        let first = vector::MultiDimReductionOp { source: m.source, acc: init, reduction_dims: Attribute::dense_i64(&[intra]), dest: acc_ty, ..m.clone() };
        let first = rw.create_value(&first, op);
        let second = vector::MultiDimReductionOp { source: first, reduction_dims: Attribute::dense_i64(&[cross]), ..m.clone() };
        let mut out = rw.create_value(&second, op);
        if let Some(post) = post {
            let bridge = xegpu::ConvertLayoutOp { source: out, input_layout: post.attr(), target_layout: res.attr(), result: m.dest.clone(), ..Default::default() };
            out = rw.create_value(&bridge, op);
        }
        rw.replace(op, &[out]);
        true
    }
}
