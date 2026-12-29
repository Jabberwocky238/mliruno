//! `TensorToLinalg`：`tensor.pad` 拆成 `tensor.empty` + `linalg.fill`（填充值不是常量时 `tensor.generate`）+
//! `tensor.insert_slice`（MLIR 的 `-convert-tensor-to-linalg`，`DecomposePadOpPattern`）。
//!
//! 同上游的 partial conversion：改写前先折叠 `tensor.pad`，常量的上下填充量挪进静态属性；结果的动态维是
//! 源维长加上下填充量（`arith.addi` 建出就折叠：加 0 消去、常量换到右边）。

use crate::consts::CtxBuild;
use functable::MultiThreadExecutor;
use crate::consts::ConstQuery;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Traits, Ty, TypeData, ValueId};
use mlirformat::{ApInt, Const, Shaped};
use mlirformat::dialects::{arith, linalg, tensor};
use mlircontext::{At, Mapping, StaticSingleAssignment};

use crate::passes::Ofr;
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// tensor → linalg
pub struct TensorToLinalg {
    behaviors: Behaviors,
}

impl TensorToLinalg {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Default for TensorToLinalg {
    fn default() -> Self {
        Self::new()
    }
}

impl Pass for TensorToLinalg {
    fn name(&self) -> &str {
        "convert-tensor-to-linalg"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let pads: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<tensor::PadOp>()).collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for p in pads {
            let Some(x) = rw.ssa().op(p).get::<tensor::PadOp>() else { continue };
            decompose(&mut rw, p, &x);
        }
        Ok(())
    }
}

/// 混合的填充量；常量的值当静态的（上游 conversion 先折叠 `tensor.pad`）
fn mixed(rw: &Rewriter<'_, '_>, statics: Attr, dynamic: &[ValueId]) -> Vec<Ofr> {
    let ctx = rw.ctx();
    Ofr::mixed_attr(ctx, statics, dynamic).into_iter().map(|x| match x {
        Ofr::V(v) => rw.ssa().const_index(v).map_or(Ofr::V(v), Ofr::C),
        c => c,
    }).collect()
}

fn index(rw: &mut Rewriter<'_, '_>, k: i64, at: At) -> ValueId {
    let ctx = rw.ctx();
    let value = Const::int(ApInt::new(64, i128::from(k)), Ty::INDEX).into_attr(ctx);
    let c = rw.create_at(&arith::Constant { value, result: Ty::INDEX, ..Default::default() }, at);
    rw.ssa().op(c).results()[0]
}

fn value(rw: &mut Rewriter<'_, '_>, x: Ofr, at: At) -> ValueId {
    match x {
        Ofr::V(v) => v,
        Ofr::C(k) => index(rw, k, at),
    }
}

/// `arith.addi` 建出就折叠（上游 `createOrFold`）：加 0 消去，两边常量算出来，常量换到右边
fn add(rw: &mut Rewriter<'_, '_>, a: ValueId, b: ValueId, at: At) -> ValueId {
    match (rw.ssa().const_index(a), rw.ssa().const_index(b)) {
        (Some(x), Some(y)) => index(rw, x.wrapping_add(y), at),
        (_, Some(0)) => a,
        (Some(0), _) => b,
        (Some(_), None) => add(rw, b, a, at),
        _ => {
            let o = rw.create_at(&arith::AddI { lhs: a, rhs: b, result: Ty::INDEX, ..Default::default() }, at);
            rw.ssa().op(o).results()[0]
        }
    }
}

/// 源的第 `d` 维长度（静态为常量；上游 `tensor::getMixedSize`）
fn source_size(rw: &mut Rewriter<'_, '_>, src: ValueId, d: usize, at: At) -> Ofr {
    let ctx = rw.ctx();
    let shape = Shaped::dims_of(rw.ssa().value(src).ty(), ctx).unwrap_or_default();
    if shape[d] != i64::MIN {
        return Ofr::C(shape[d]);
    }
    let c = index(rw, d as i64, at);
    let o = rw.create_at(&tensor::DimOp { source: src, index: c, result: Ty::INDEX, ..Default::default() }, at);
    Ofr::V(rw.ssa().op(o).results()[0])
}

/// 区域里 yield 的填充值是常量（区域外定义的值，或区域里的常量 op）时给出它（上游 `getConstantPaddingValue`）
fn constant_padding(rw: &Rewriter<'_, '_>, x: &tensor::PadOp) -> Option<ValueId> {
    let ssa = rw.ssa();
    let &b = ssa.region(x.region).blocks().first()?;
    let y = ssa.op(ssa.block(b).last_op()?).get::<tensor::YieldOp>()?;
    let v = y.value;
    match ssa.value(v).block() {
        Some(vb) if vb == b => {
            let d = ssa.value(v).defining_op()?;
            rw.ctx().has_trait(ssa.op(d).data(), Traits::CONSTANT_LIKE).then_some(v)
        }
        Some(vb) if ssa.block(vb).parent() == Some(x.region) => None,
        _ => Some(v),
    }
}

fn decompose(rw: &mut Rewriter<'_, '_>, p: OpId, x: &tensor::PadOp) {
    let ctx = rw.ctx();
    let at = At::Before(p);
    let low = mixed(rw, x.static_low, &x.low);
    let high = mixed(rw, x.static_high, &x.high);
    let Some(shape) = Shaped::dims_of(x.result, ctx) else { return };
    let mut dyn_sizes = Vec::new();
    for d in 0..shape.len() {
        if shape[d] != i64::MIN {
            continue;
        }
        let s = source_size(rw, x.source, d, at);
        let s = value(rw, s, at);
        let l = value(rw, low[d], at);
        let plus_low = add(rw, s, l, at);
        let h = value(rw, high[d], at);
        dyn_sizes.push(add(rw, plus_low, h, at));
    }
    let result_ty = x.result;
    let empty = rw.create_at(&tensor::EmptyOp { dynamic_sizes: dyn_sizes.clone(), result: result_ty, ..Default::default() }, at);
    let empty = rw.ssa().op(empty).results()[0];
    let filled = match constant_padding(rw, x) {
        Some(v) => {
            if let Some(d) = rw.ssa().value(v).defining_op()
                && rw.ssa().op(d).parent_op() == Some(p)
            {
                rw.move_before(d, p);
            }
            let f = rw.create_at(&linalg::Fill { inputs: vec![v], outputs: vec![empty], result_tensors: vec![x.result], ..Default::default() }, at);
            rw.ssa().op(f).results()[0]
        }
        None => {
            let result_ty = x.result;
            let g = rw.create_at(&tensor::GenerateOp { dynamic_extents: dyn_sizes, result: result_ty, ..Default::default() }, at);
            let dst = rw.ssa().op(g).regions()[0];
            let mut map = Mapping::new();
            rw.clone_region(x.region, dst, &mut map);
            rw.ssa().op(g).results()[0]
        }
    };
    let rank = Shaped::dims_of(rw.ssa().value(x.source).ty(), ctx).map_or(0, |d| d.len());
    let sizes: Vec<Ofr> = (0..rank).map(|d| source_size(rw, x.source, d, at)).collect();
    let (offsets, static_offsets) = Ofr::split(ctx, &low);
    let (sizes, static_sizes) = Ofr::split(ctx, &sizes);
    let ins = tensor::InsertSliceOp {
        source: x.source,
        dest: filled,
        offsets,
        sizes,
        strides: Vec::new(),
        static_offsets,
        static_sizes,
        static_strides: ctx.dense_i64(&vec![1; rank]),
        result: x.result.clone(),
        ..Default::default()
    };
    rw.replace_with(p, &ins);
}
