//! `ElementwiseToLinalg`：作用在有秩张量上的逐元素 op 换成 `linalg.generic`（MLIR 的 `-convert-elementwise-to-linalg`，
//! `ElementwiseToLinalg.cpp`）。
//!
//! - 要换的：有 `Elementwise`、`Scalarizable`、`Vectorizable`、`Tensorizable` 四个 trait（上游
//!   `hasElementwiseMappableTraits`），操作数里至少一个有秩张量，其余都是有秩张量或标量（整数、浮点、index、complex）。
//! - 索引映射：张量操作数与结果用恒等映射，标量操作数用无结果的映射；迭代器全是 `parallel`。
//! - 输出：每个结果取第一个类型相同的操作数；没有就按第一个操作数的形状建 `tensor.empty`（动态维用 `tensor.dim` 取）。
//! - 体：把原 op 克隆一份，操作数换成块参数、结果类型换成元素类型（属性原样带上），再 `linalg.yield`。

use crate::consts::IrBuild;
use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AffineMap, Attribute, Dim, Extended, OpId, ShapedKind, Str, Traits, Ty, Type};
use mlirformat::dialects::{linalg, tensor};
use mlirformat::{At, Exec, Mapping, SsaCfg};

use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// 有秩张量上的逐元素 op 换成 `linalg.generic`
pub struct ElementwiseToLinalg {
    behaviors: Behaviors,
}

impl Default for ElementwiseToLinalg {
    fn default() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl ElementwiseToLinalg {
    pub fn new() -> Self {
        Self::default()
    }
}

fn is_scalar_like(t: &Type<'_>) -> bool {
    matches!(t, Type::Integer { .. } | Type::Float(_) | Type::Index | Type::Complex(_))
}

/// 有秩张量的秩
fn ranked_tensor(t: &Type<'_>) -> Option<usize> {
    let s = t.shaped()?;
    if s.kind != ShapedKind::Tensor {
        return None;
    }
    s.shape.as_ref().map(Vec::len)
}

/// 上游 `isElementwiseMappableOpOnRankedTensors`
fn matches(cx: &PassCx<'_>, ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let op = ssa.op(o);
    let ctx = cx.ctx();
    if ![Traits::ELEMENTWISE, Traits::SCALARIZABLE, Traits::VECTORIZABLE, Traits::TENSORIZABLE].iter().all(|t| ctx.has_trait(op.data(), t)) {
        return false;
    }
    let tys: Vec<&Type<'_>> = op.operands().iter().map(|&v| ssa.value(v).ty()).collect();
    tys.iter().any(|t| ranked_tensor(t).is_some()) && tys.iter().all(|t| ranked_tensor(t).is_some() || is_scalar_like(t))
}

impl Pass for ElementwiseToLinalg {
    fn name(&self) -> &str {
        "convert-elementwise-to-linalg"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let ops: Vec<OpId> = ssa.op(root).preorder().skip(1).filter(|&o| matches(&cx, ssa, o)).collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for o in ops {
            convert(&mut rw, o);
        }
        Ok(())
    }
}

/// 上游 `ConvertAnyElementwiseMappableOpOnRankedTensors::matchAndRewrite`
fn convert(rw: &mut Rewriter<'_, '_>, o: OpId) {
    let operands = rw.ssa().op(o).operands().to_vec();
    let results = rw.ssa().op(o).results().to_vec();
    let res_tys: Vec<Type<'static>> = results.iter().map(|&r| mlircontext::IntoStatic::into_static(rw.ssa().value(r).ty().clone())).collect();
    let Some(rank) = res_tys.first().and_then(ranked_tensor) else { return };
    let rank = rank as u32;
    let id = AffineMap { dims: rank, syms: 0, results: (0..rank).map(mlircontext::AffineExpr::Dim).collect() };
    let scalar = AffineMap { dims: rank, syms: 0, results: Vec::new() };
    let mut maps: Vec<Attribute<'static>> =
        operands.iter().map(|&v| Attribute::from(if is_scalar_like(rw.ssa().value(v).ty()) { &scalar } else { &id })).collect();
    maps.extend(res_tys.iter().map(|_| Attribute::from(&id)));
    let par = Attribute::Extended { ext: Box::new(Extended { name: Str::from("linalg.iterator_type"), body: Some(Str::from("<parallel>")), params: Vec::new() }), ty: None };
    // 输出
    let before = At::Before(o);
    let mut outputs = Vec::with_capacity(res_tys.len());
    for t in &res_tys {
        if let Some(&v) = operands.iter().find(|&&v| rw.ssa().value(v).ty() == t) {
            outputs.push(v);
            continue;
        }
        let first = operands[0];
        let shape = rw.ssa().value(first).ty().shaped().and_then(|s| s.shape.clone()).unwrap_or_default();
        let mut dynamic_sizes = Vec::new();
        for (i, d) in shape.iter().enumerate() {
            if matches!(d, Dim::Dynamic) {
                let c = rw.index_const(i as i64, before);
                let dim = rw.create_at(&tensor::DimOp { source: first, index: c, result: Ty::INDEX, ..Default::default() }, before);
                dynamic_sizes.push(rw.ssa().op(dim).results()[0]);
            }
        }
        let result_ty = rw.ssa().interners().legacy_ty(&t);
        let e = rw.create_at(&tensor::EmptyOp { dynamic_sizes, result: result_ty, ..Default::default() }, before);
        outputs.push(rw.ssa().op(e).results()[0]);
    }
    let result_tensors = res_tys.iter().map(|t| rw.ssa().interners().legacy_ty(t)).collect();
    let g = rw.create_at(
        &linalg::Generic {
            inputs: operands.clone(),
            outputs: outputs.clone(),
            indexing_maps: Attribute::Array(maps),
            iterator_types: Attribute::Array(vec![par; rank as usize]),
            result_tensors,
            ..Default::default()
        },
        before,
    );
    let r = rw.ssa().op(g).regions()[0];
    let b = rw.add_block(r);
    let elem = |t: &Type<'static>| t.shaped().map_or_else(|| t.clone(), |s| (*s.elem).clone());
    let mut map = Mapping::new();
    for &v in &operands {
        let t = mlircontext::IntoStatic::into_static(rw.ssa().value(v).ty().clone());
        let h_ty = rw.ssa().interners().legacy_ty(&elem(&t));
        let a = rw.add_arg(b, h_ty);
        map.map_value(v, a);
    }
    for &v in &outputs {
        let t = mlircontext::IntoStatic::into_static(rw.ssa().value(v).ty().clone());
        let h_ty = rw.ssa().interners().legacy_ty(&elem(&t));
        rw.add_arg(b, h_ty);
    }
    let s = rw.clone(o, &mut map, At::End(b));
    let sres = rw.ssa().op(s).results().to_vec();
    for (&v, t) in sres.iter().zip(&res_tys) {
        let h_ty = rw.ssa().interners().legacy_ty(&elem(t));
        rw.set_result_type(s, v, h_ty);
    }
    rw.create_at(&linalg::Yield { values: sres, ..Default::default() }, At::End(b));
    let gres = rw.ssa().op(g).results().to_vec();
    rw.replace(o, &gres);
}
