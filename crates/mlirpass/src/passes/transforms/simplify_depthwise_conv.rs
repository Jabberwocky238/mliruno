//! `SimplifyDepthwiseConv`：乘数为 1 的 `depthwise_conv_2d_nhwc_hwcm(_q)` 换成 `depthwise_conv_2d_nhwc_hwc(_q)`
//! （MLIR 的 `--simplify-depthwise-conv`，`SimplifyDepthwiseConv.cpp`）：核的最后两维、init 的最后两维先 collapse，
//! 算完再 expand 回原形状。只管张量语义。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{IntoStatic, OpId, Ty, Type, ValueId};
use mlirformat::dialects::{linalg, tensor};
use mlirformat::{Exec, SsaCfg};

use super::Canonicalize;
use crate::behaviors::groups_attr;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// 简化乘数为 1 的逐通道卷积
pub struct SimplifyDepthwiseConv {
    driver: Canonicalize,
}

impl Default for SimplifyDepthwiseConv {
    fn default() -> Self {
        let mut driver = Canonicalize::new();
        let mut t = RuleTable::new();
        t.add(SimplifyHwcm).add(SimplifyHwcmQ);
        *driver.rules_mut() = t;
        Self { driver }
    }
}

impl Pass for SimplifyDepthwiseConv {
    fn name(&self) -> &str {
        "simplify-depthwise-conv"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

fn is_tensor(t: &Type<'_>) -> bool {
    matches!(t, Type::Shaped(s) if s.kind == mlircontext::ShapedKind::Tensor)
}

/// 核 `[h, w, c, 1]` → `[h, w, c]`、init `[n, h, w, c, 1]` → `[n, h, w, c]`；不合要求为 `None`
fn collapse(rw: &mut Rewriter<'_, '_>, op: OpId, kernel: ValueId, init: ValueId, result: &[Ty]) -> Option<(ValueId, ValueId, Type<'static>)> {
    let &[rt] = result else { return None };
    let rt = rw.ssa().interners().legacy_type(rt);
    let kt = rw.ssa().value(kernel).ty().clone().into_static();
    let it = rw.ssa().value(init).ty().clone().into_static();
    if !is_tensor(&kt) || !is_tensor(&it) || !is_tensor(rt) {
        return None;
    }
    let (kd, id) = (kt.dims()?, it.dims()?);
    if kd.len() != 4 || id.len() != 5 || kd[3] != 1 {
        return None;
    }
    let new_kt = Type::tensor(&kd[..3], kt.element_type().clone());
    let new_it = Type::tensor(&id[..4], it.element_type().clone());
    let result_ty = rw.ssa().interners().legacy_ty(&new_kt);
    let k = rw.create_value(&tensor::CollapseShapeOp { src: kernel, reassociation: groups_attr(&[vec![0], vec![1], vec![2, 3]]), result: result_ty, ..Default::default() }, op);
    let result_ty = rw.ssa().interners().legacy_ty(&new_it);
    let i = rw.create_value(&tensor::CollapseShapeOp { src: init, reassociation: groups_attr(&init_groups()), result: result_ty, ..Default::default() }, op);
    Some((k, i, new_it))
}

fn init_groups() -> Vec<Vec<usize>> {
    vec![vec![0], vec![1], vec![2], vec![3, 4]]
}

/// 新卷积的结果 expand 回原形状，替换 `op`
fn expand_back(rw: &mut Rewriter<'_, '_>, op: OpId, conv: OpId, result: Ty) -> bool {
    let v = rw.ssa().op(conv).result(0);
    let dims = rw.ssa().interners().legacy_type(result).dims().unwrap_or_default();
    // 动态维：前四维与卷积结果一一对应（最后一维是静态的 1），取 `tensor.dim`
    let mut output_shape = Vec::new();
    for (d, &n) in dims.iter().enumerate() {
        if n != i64::MIN {
            continue;
        }
        let src_dim = d.min(3);
        let c = rw.create_value(&mlirformat::dialects::arith::Constant { value: mlircontext::Attribute::from(mlircontext::Const::int(mlircontext::ApInt::new(64, src_dim as i128), Type::Index)), result: Type::Index, ..Default::default() }, op);
        output_shape.push(rw.create_value(&tensor::DimOp { source: v, index: c, result: Ty::INDEX, ..Default::default() }, op));
    }
    let static_output_shape = mlircontext::Attribute::dense_i64(&dims);
    rw.replace_with(op, &tensor::ExpandShapeOp { src: v, output_shape, reassociation: groups_attr(&init_groups()), static_output_shape, result, ..Default::default() })
}

struct SimplifyHwcm;

impl<'a> Rule<'a> for SimplifyHwcm {
    type Root = linalg::DepthwiseConv2dNhwcHwcm;

    fn rewrite(&self, r: &linalg::DepthwiseConv2dNhwcHwcm, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ([input, kernel], [init]) = (&r.inputs[..], &r.outputs[..]) else { return false };
        let Some((k, i, new_ty)) = collapse(rw, op, *kernel, *init, &r.result_tensors) else { return false };
        let conv = rw.create(&linalg::DepthwiseConv2dNhwcHwc { inputs: vec![*input, k], outputs: vec![i], strides: r.strides.clone(), dilations: r.dilations.clone(), result_tensors: vec![rw.ssa().interners().legacy_ty(&new_ty)], attrs: r.attrs.clone(), ..Default::default() }, op);
        expand_back(rw, op, conv, r.result_tensors[0])
    }
}

struct SimplifyHwcmQ;

impl<'a> Rule<'a> for SimplifyHwcmQ {
    type Root = linalg::DepthwiseConv2dNhwcHwcmQ;

    fn rewrite(&self, r: &linalg::DepthwiseConv2dNhwcHwcmQ, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ([input, kernel, izp, kzp], [init]) = (&r.inputs[..], &r.outputs[..]) else { return false };
        let Some((k, i, new_ty)) = collapse(rw, op, *kernel, *init, &r.result_tensors) else { return false };
        let conv = rw.create(&linalg::DepthwiseConv2dNhwcHwcQ { inputs: vec![*input, k, *izp, *kzp], outputs: vec![i], strides: r.strides.clone(), dilations: r.dilations.clone(), result_tensors: vec![rw.ssa().interners().legacy_ty(&new_ty)], attrs: r.attrs.clone(), ..Default::default() }, op);
        expand_back(rw, op, conv, r.result_tensors[0])
    }
}
