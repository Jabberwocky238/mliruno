//! `tosa-to-linalg-named` (upstream `TosaToLinalgNamed.cpp`): TOSA's convolutions, depthwise
//! convolution, matmul, pooling and transpose as linalg's named ops (bodies by OpDSL, through
//! `_linalg.rs`), padding and bias broadcasting as `tensor.pad` and `linalg.generic`
//!
//! Option `prefer-conv2d-kernel-layout-hwcf` picks between the two conv2d patterns by name.

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{AffineExpr, AffineMap, ApFloat, Attribute, Const, Contains, Dim, FloatKind, Mapping, OpId, Scalar, Shaped, ShapedKind, Signedness, Type, ValueId, SSA};
use mlirformat::{arith, linalg, math, tosa, Ofr};
use moremath::Executor;

use super::_linalg::{i64_elements, LinalgBuildRegistry, Named, RegionLocs, L};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, IsOp, Pattern, Rewriter, Selection};

/// The ops the patterns look at or make
pub(crate) trait TosaLinalgNamedRegistry<'a>:
    LinalgBuildRegistry<'a>
    + Contains<tosa::Conv2DOp<'a>> + Contains<tosa::Conv3DOp<'a>> + Contains<tosa::DepthwiseConv2DOp<'a>> + Contains<tosa::MatMulOp<'a>> + Contains<tosa::MaxPool2dOp<'a>> + Contains<tosa::AvgPool2dOp<'a>> + Contains<tosa::TransposeOp<'a>> + Contains<tosa::CastOp<'a>> + Contains<tosa::ConstOp<'a>> + Contains<tosa::ApplyScaleOp<'a>>
    + Contains<linalg::Conv2dNhwcFhwc<'a>> + Contains<linalg::Conv2dNhwcHwcf<'a>> + Contains<linalg::Conv3dNdhwcDhwcf<'a>> + Contains<linalg::Conv2dNhwcFhwcQ<'a>> + Contains<linalg::Conv2dNhwcHwcfQ<'a>> + Contains<linalg::Conv3dNdhwcDhwcfQ<'a>> + Contains<linalg::DepthwiseConv2dNhwcHwcm<'a>> + Contains<linalg::DepthwiseConv2dNhwcHwcmQ<'a>> + Contains<linalg::BatchMatmul<'a>> + Contains<linalg::QuantizedBatchMatmul<'a>> + Contains<linalg::PoolingNhwcMax<'a>> + Contains<linalg::PoolingNhwcMaxUnsigned<'a>> + Contains<linalg::PoolingNhwcSum<'a>> + Contains<linalg::Transpose<'a>>
    + Contains<arith::DivUI<'a>> + Contains<arith::DivF<'a>> + Contains<arith::MinSI<'a>> + Contains<arith::ShLI<'a>> + Contains<arith::CmpF<'a>> + Contains<arith::Select<'a>> + Contains<math::CountLeadingZerosOp<'a>>
{
}

impl<'a, O> TosaLinalgNamedRegistry<'a> for O where
    O: LinalgBuildRegistry<'a>
        + Contains<tosa::Conv2DOp<'a>> + Contains<tosa::Conv3DOp<'a>> + Contains<tosa::DepthwiseConv2DOp<'a>> + Contains<tosa::MatMulOp<'a>> + Contains<tosa::MaxPool2dOp<'a>> + Contains<tosa::AvgPool2dOp<'a>> + Contains<tosa::TransposeOp<'a>> + Contains<tosa::CastOp<'a>> + Contains<tosa::ConstOp<'a>> + Contains<tosa::ApplyScaleOp<'a>>
        + Contains<linalg::Conv2dNhwcFhwc<'a>> + Contains<linalg::Conv2dNhwcHwcf<'a>> + Contains<linalg::Conv3dNdhwcDhwcf<'a>> + Contains<linalg::Conv2dNhwcFhwcQ<'a>> + Contains<linalg::Conv2dNhwcHwcfQ<'a>> + Contains<linalg::Conv3dNdhwcDhwcfQ<'a>> + Contains<linalg::DepthwiseConv2dNhwcHwcm<'a>> + Contains<linalg::DepthwiseConv2dNhwcHwcmQ<'a>> + Contains<linalg::BatchMatmul<'a>> + Contains<linalg::QuantizedBatchMatmul<'a>> + Contains<linalg::PoolingNhwcMax<'a>> + Contains<linalg::PoolingNhwcMaxUnsigned<'a>> + Contains<linalg::PoolingNhwcSum<'a>> + Contains<linalg::Transpose<'a>>
        + Contains<arith::DivUI<'a>> + Contains<arith::DivF<'a>> + Contains<arith::MinSI<'a>> + Contains<arith::ShLI<'a>> + Contains<arith::CmpF<'a>> + Contains<arith::Select<'a>> + Contains<math::CountLeadingZerosOp<'a>>
{
}

/// The indexing a convolution or pooling op made here has, for its memoized maps
#[derive(Clone, Copy, PartialEq, Eq)]
enum Layout {
    ConvFhwc,
    ConvHwcf,
    Conv3d,
    Depthwise,
    QBatchMatmul,
    Pooling,
}

/// The windowed named op `$ty` (strides and dilations its only properties) of `$inputs` into
/// `$output`, made with an empty region: its id (a concrete struct per use, no generic
/// constructor)
macro_rules! windowed {
    ($l:expr, $anchor:expr, $ty:ident, $parts:ident, $inputs:expr, $output:expr, $rt:expr, $stride:expr, $dil:expr, $vector:expr) => {{
        let inputs: Vec<ValueId> = $inputs.to_vec();
        let region = $l.region($anchor);
        let inputs_ty = inputs.iter().map(|v| $l.ty(*v)).collect();
        let outputs_ty = vec![$l.ty($output)];
        let parts = $parts { inputs, outputs: vec![$output], region, inputs_ty, outputs_ty, result_tensors: vec![($rt).clone()] };
        $l.rw.create(linalg::$ty { strides: Some(i64_elements($stride, $vector)), dilations: Some(i64_elements($dil, $vector)) }, linalg::$ty::state(parts, Vec::new(), None))
    }};
}

fn elem<'a>(t: &Type<'a>) -> Type<'a> {
    t.element_type().clone()
}

fn zero<'a>(t: &Type<'a>) -> Attribute<'a> {
    match t {
        Type::Float(k) => ApFloat::from_f64(*k, 0.0).map_or(Attribute::integer(0, t.clone()), |f| Const::scalar(Scalar::Float(f), t.clone()).into()),
        _ => Attribute::integer(0, t.clone()),
    }
}

/// Upstream's type conversion: unsigned integers signless, in a tensor too
fn signless<'a>(t: &Type<'a>) -> Type<'a> {
    let scalar = |t: &Type<'a>| match t {
        Type::Integer { signedness: Signedness::Unsigned, width } => Type::int(*width),
        t => t.clone(),
    };
    match t {
        Type::Shaped(s) if s.kind == ShapedKind::Tensor => Type::Shaped(Box::new(Shaped { elem: scalar(&s.elem).into(), ..*s.clone() })),
        t => scalar(t),
    }
}

fn ints<'a, O: TosaLinalgNamedRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Vec<i64> {
    mlirformat::Registry::prop(ssa.op(op), name).as_ref().and_then(Attribute::dense_values).unwrap_or_default()
}

fn acc_type<'a, O: TosaLinalgNamedRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<Type<'a>> {
    match mlirformat::Registry::prop(ssa.op(op), "acc_type") {
        Some(Attribute::Type(t)) => Some(t),
        _ => None,
    }
}

/// The zero point a `tosa.const` or `arith.constant` defining `v` holds (a non-zero float `-1`)
fn zp_value<'a, O: TosaLinalgNamedRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<i64> {
    let d = ssa.defining_op(v)?;
    let value = ssa.get::<tosa::ConstOp<'a>>(d).map(|c| c.values.clone()).or_else(|| ssa.get::<arith::Constant<'a>>(d).map(|c| c.value.clone()))?;
    match Const::try_from(&value).ok()?.at(0) {
        Scalar::Float(f) => Some(if f.is_zero() { 0 } else { -1 }),
        Scalar::Int(i) => Some(i.signed() as i64),
        _ => None,
    }
}

fn zp_ok<'a, O: TosaLinalgNamedRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId, zp: i64) -> bool {
    zp == 0 || elem(ssa.value_type(v)) == Type::int(8)
}

/// The maps linalg memoizes of a named op made here (`linalg.memoized_indexing_maps`)
fn memoized<'a>(layout: Layout, quantized: bool, stride: &[i64], dil: &[i64]) -> Attribute<'a> {
    let d = AffineExpr::Dim;
    let at = |o: u32, k: u32, i: usize| d(o).mul_const(stride[i]).add(d(k).mul_const(dil[i]));
    let ds = |v: &[u32]| v.iter().map(|x| d(*x)).collect::<Vec<_>>();
    let (n, maps): (u32, Vec<Vec<AffineExpr>>) = match layout {
        Layout::ConvFhwc => (7, vec![vec![d(0), at(1, 4, 0), at(2, 5, 1), d(6)], ds(&[3, 4, 5, 6]), ds(&[0, 1, 2, 3])]),
        Layout::ConvHwcf => (7, vec![vec![d(0), at(1, 4, 0), at(2, 5, 1), d(6)], ds(&[4, 5, 6, 3]), ds(&[0, 1, 2, 3])]),
        Layout::Conv3d => (9, vec![vec![d(0), at(1, 5, 0), at(2, 6, 1), at(3, 7, 2), d(8)], ds(&[5, 6, 7, 8, 4]), ds(&[0, 1, 2, 3, 4])]),
        Layout::Depthwise => (7, vec![vec![d(0), at(1, 5, 0), at(2, 6, 1), d(3)], ds(&[5, 6, 3, 4]), ds(&[0, 1, 2, 3, 4])]),
        Layout::QBatchMatmul => (4, vec![ds(&[0, 1, 3]), ds(&[0, 3, 2]), ds(&[0, 1, 2])]),
        Layout::Pooling => (6, vec![vec![d(0), at(1, 4, 0), at(2, 5, 1), d(3)], ds(&[4, 5]), ds(&[0, 1, 2, 3])]),
    };
    let mut maps: Vec<AffineMap> = maps.into_iter().map(|r| AffineMap { dims: n, syms: 0, results: r }.simplified()).collect();
    if quantized {
        let unit = AffineMap { dims: n, syms: 0, results: Vec::new() };
        maps.insert(2, unit.clone());
        maps.insert(3, unit);
    }
    Attribute::Array(maps.iter().map(Attribute::from).collect())
}

impl<'a, O: TosaLinalgNamedRegistry<'a>> L<'_, '_, 'a, O> {
    /// The named op `op` (just made) its body that of `kind`, its memoized maps set
    fn yaml_named(&mut self, op: OpId, kind: Named, layout: Layout, quantized: bool, stride: &[i64], dil: &[i64]) -> ValueId {
        self.structured(op, RegionLocs::Unknown, |l, a| l.named_body(kind, a));
        let maps = memoized(layout, quantized, stride, dil);
        self.rw.modify(op, |s| s.attrs_mut(op).push(mlircontext::NamedAttr { name: "linalg.memoized_indexing_maps".into(), value: Some(maps) }));
        self.ssa().result(op, 0)
    }

    fn apply_pad(&mut self, anchor: OpId, input: ValueId, pad: &[i64], value: Attribute<'a>) -> ValueId {
        if pad.iter().all(|p| *p == 0) {
            return input;
        }
        let it = self.ty(input);
        let shape = it.dims().unwrap_or_default();
        let padded: Vec<i64> = shape.iter().enumerate().map(|(i, d)| if *d == Dim::DYNAMIC { *d } else { d + pad[2 * i] + pad[2 * i + 1] }).collect();
        let low: Vec<i64> = (0..shape.len()).map(|i| pad[2 * i]).collect();
        let high: Vec<i64> = (0..shape.len()).map(|i| pad[2 * i + 1]).collect();
        let et = elem(&it);
        let pv = self.constant(value, et.clone());
        self.pad_static(anchor, input, &low, &high, pv, Type::tensor(&padded, et))
    }

    fn broadcasting_map(&self, source: ValueId, result: ValueId) -> AffineMap {
        let (rr, sd) = (self.ty(result).dims().unwrap_or_default().len() as u32, self.ty(source).dims().unwrap_or_default());
        let results = if sd.len() == 1 && sd[0] == 1 { vec![AffineExpr::Const(0)] } else { (0..sd.len() as u32).map(|d| AffineExpr::Dim(d + rr - sd.len() as u32)).collect() };
        AffineMap { dims: rr, syms: 0, results }
    }

    /// `source` broadcast into `result`, extended to its element type
    fn broadcast_ext(&mut self, anchor: OpId, source: ValueId, result: ValueId) -> ValueId {
        let rt = self.ty(result);
        let rank = rt.dims().unwrap_or_default().len();
        let maps = [self.broadcasting_map(source, result), AffineMap::identity(rank as u32)];
        let float = matches!(elem(&rt), Type::Float(_));
        let g = self.generic(anchor, core::slice::from_ref(&rt), &[source], &[result], &maps, &vec![true; rank], |l, a| {
            let rt = l.ty(a[1]);
            let in_ty = l.ty(a[0]);
            let v = match (in_ty != rt, float) {
                (false, _) => a[0],
                (true, true) => l.rw.put(arith::ExtF::default(), arith::ExtF::state(arith::ExtFParts { input: a[0], in_ty, out: rt }, Vec::new(), None)),
                (true, false) => l.rw.put(arith::ExtSI::default(), arith::ExtSI::state(arith::ExtSIParts { input: a[0], in_ty, out: rt }, Vec::new(), None)),
            };
            vec![v]
        });
        self.ssa().result(g, 0)
    }

    fn arith2(&mut self, k: u8, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        let rw = &mut *self.rw;
        match k {
            b'+' => rw.put(arith::AddI::default(), arith::AddI::state(arith::AddIParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            b'-' => rw.put(arith::SubI::default(), arith::SubI::state(arith::SubIParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            b'*' => rw.put(arith::MulI::default(), arith::MulI::state(arith::MulIParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            b'/' => rw.put(arith::DivUI::default(), arith::DivUI::state(arith::DivUIParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            b'<' => rw.put(arith::MinSI::default(), arith::MinSI::state(arith::MinSIParts { lhs: a, rhs: b, result }, Vec::new(), None)),
            _ => rw.put(arith::MaxSI::default(), arith::MaxSI::state(arith::MaxSIParts { lhs: a, rhs: b, result }, Vec::new(), None)),
        }
    }

    /// `(input + before + after - (dilation * (kernel - 1) + 1)) / stride + 1`
    fn output_dim(&mut self, input: ValueId, before: i64, after: i64, kernel: ValueId, stride: i64, dilation: i64) -> ValueId {
        let one = self.cidx(1);
        let pb = self.cidx(before);
        let a = self.arith2(b'+', input, pb);
        let pa = self.cidx(after);
        let a = self.arith2(b'+', a, pa);
        let k1 = self.arith2(b'-', kernel, one);
        let d = self.cidx(dilation);
        let dk = self.arith2(b'*', d, k1);
        let dk1 = self.arith2(b'+', dk, one);
        let s = self.arith2(b'-', a, dk1);
        let st = self.cidx(stride);
        let q = self.arith2(b'/', s, st);
        self.arith2(b'+', q, one)
    }

    #[allow(clippy::too_many_arguments)]
    fn conv_dyn_dims(&mut self, input: ValueId, weight: ValueId, rdims: &[i64], pad: &[i64], stride: &[i64], dil: &[i64], in_dims: &[i64], k_dims: &[i64]) -> Vec<ValueId> {
        let mut dims: Vec<Option<ValueId>> = vec![None; rdims.len()];
        for i in 0..in_dims.len() {
            let (id, kd) = (in_dims[i] as usize, k_dims[i]);
            if rdims[id] == Dim::DYNAMIC {
                let init = self.tdim(input, id as i64);
                let kern = self.tdim(weight, kd);
                dims[id] = Some(self.output_dim(init, pad[2 * i], pad[2 * i + 1], kern, stride[i], dil[i]));
            }
        }
        let rank = self.ty(input).dims().unwrap_or_default().len();
        for i in 0..rank.min(rdims.len()) {
            if rdims[i] == Dim::DYNAMIC && dims[i].is_none() {
                dims[i] = Some(self.tdim(input, i as i64));
            }
        }
        dims.into_iter().flatten().collect()
    }

    fn transpose_weight(&mut self, weight: ValueId, rank: usize) -> ValueId {
        let wt = self.ty(weight);
        let shape = wt.dims().unwrap_or_default();
        let perm: Vec<i64> = (1..rank as i64).chain([0]).collect();
        let ns: Vec<i64> = perm.iter().map(|p| shape[*p as usize]).collect();
        let parts = tosa::TransposeOpParts { input1: weight, input1_ty: wt.clone(), output: Type::tensor(&ns, elem(&wt)) };
        self.rw.put(tosa::TransposeOp { perms: Attribute::dense_i32(&perm) }, tosa::TransposeOp::state(parts, Vec::new(), None))
    }

    fn tosa_cast(&mut self, v: ValueId, output: Type<'a>) -> ValueId {
        let input_ty = self.ty(v);
        self.rw.put(tosa::CastOp::default(), tosa::CastOp::state(tosa::CastOpParts { input: v, input_ty, output }, Vec::new(), None))
    }

    fn i32_const(&mut self, v: i64) -> ValueId {
        self.constant(Attribute::integer(i128::from(v), Type::int(32)), Type::int(32))
    }
}

/// `ConvConverter` of conv2d (both kernel layouts) and conv3d
fn conv<'a, O: TosaLinalgNamedRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId, layout: Layout) -> bool {
    let ssa = l.ssa();
    let ops: Vec<ValueId> = ssa.operands(op).to_vec();
    let (mut input, mut weight, bias, izv, wzv) = (ops[0], ops[1], ops[2], ops[3], ops[4]);
    let it = l.ty(input);
    let rt = l.ty(ssa.result(op, 0));
    let ie = elem(&it);
    let (pad_a, stride, dil) = (ints(ssa, op, "pad"), ints(ssa, op, "stride"), ints(ssa, op, "dilation"));
    let Some(acc) = acc_type(ssa, op) else { return false };
    let rdims = rt.dims().unwrap_or_default();
    let acc_ty = Type::tensor(&rdims, acc.clone());
    let (Some(izp), Some(wzp)) = (zp_value(ssa, izv), zp_value(ssa, wzv)) else { return false };
    if !zp_ok(ssa, izv, izp) || !zp_ok(ssa, wzv, wzp) {
        return false;
    }
    let has_zp = izp != 0 || wzp != 0;
    let static_ = |t: &Type<'_>| !t.dims().unwrap_or_default().contains(&Dim::DYNAMIC);
    if !static_(&l.ty(weight)) || !static_(&l.ty(bias)) || matches!(ie, Type::Integer { signedness: Signedness::Unsigned, .. }) {
        return false;
    }
    let mut zero_attr = zero(&ie);
    if has_zp {
        let w = ie.bit_width().unwrap_or(8);
        let (lo, hi) = (-(1i64 << (w - 1)), (1i64 << (w - 1)) - 1);
        if izp < lo || izp > hi {
            return false;
        }
        zero_attr = Attribute::integer(i128::from(izp), ie.clone());
    }
    l.rw.set_before(op);
    let sizes: Vec<i64> = (1..rdims.len() as i64 - 1).collect();
    let dyn_dims = l.conv_dyn_dims(input, weight, &rdims, &pad_a, &stride, &dil, &sizes, &sizes);
    let mut pad = vec![0, 0];
    pad.extend(&pad_a);
    pad.extend([0, 0]);
    input = l.apply_pad(op, input, &pad, zero_attr);
    let rank = it.dims().unwrap_or_default().len();
    if (rank == 4 && layout == Layout::ConvHwcf) || rank == 5 {
        weight = l.transpose_weight(weight, rank);
    }
    let empty = l.empty(&rdims, acc.clone(), &dyn_dims);
    let bb = l.broadcast_ext(op, bias, empty);
    let result = if has_zp {
        let i = l.i32_const(izp);
        let k = l.i32_const(wzp);
        let inputs = [input, weight, i, k];
        let c = match layout {
            Layout::ConvFhwc => windowed!(l, op, Conv2dNhwcFhwcQ, Conv2dNhwcFhwcQParts, inputs, bb, rt, &stride, &dil, false),
            Layout::ConvHwcf => windowed!(l, op, Conv2dNhwcHwcfQ, Conv2dNhwcHwcfQParts, inputs, bb, rt, &stride, &dil, false),
            _ => windowed!(l, op, Conv3dNdhwcDhwcfQ, Conv3dNdhwcDhwcfQParts, inputs, bb, rt, &stride, &dil, false),
        };
        l.yaml_named(c, Named::MulAddZp, layout, true, &stride, &dil)
    } else {
        let inputs = [input, weight];
        let c = match layout {
            Layout::ConvFhwc => windowed!(l, op, Conv2dNhwcFhwc, Conv2dNhwcFhwcParts, inputs, bb, acc_ty, &stride, &dil, false),
            Layout::ConvHwcf => windowed!(l, op, Conv2dNhwcHwcf, Conv2dNhwcHwcfParts, inputs, bb, acc_ty, &stride, &dil, false),
            _ => windowed!(l, op, Conv3dNdhwcDhwcf, Conv3dNdhwcDhwcfParts, inputs, bb, acc_ty, &stride, &dil, false),
        };
        let v = l.yaml_named(c, Named::MulAdd, layout, false, &stride, &dil);
        if rt != acc_ty { l.tosa_cast(v, rt) } else { v }
    };
    l.rw.replace_op(op, &[result]);
    true
}

use linalg::{Conv2dNhwcFhwcParts, Conv2dNhwcFhwcQParts, Conv2dNhwcHwcfParts, Conv2dNhwcHwcfQParts, Conv3dNdhwcDhwcfParts, Conv3dNdhwcDhwcfQParts, DepthwiseConv2dNhwcHwcmParts, DepthwiseConv2dNhwcHwcmQParts, PoolingNhwcMaxParts, PoolingNhwcMaxUnsignedParts, PoolingNhwcSumParts};

/// `DepthwiseConvConverter`
fn depthwise<'a, O: TosaLinalgNamedRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId) -> bool {
    let ssa = l.ssa();
    let ops: Vec<ValueId> = ssa.operands(op).to_vec();
    let (mut input, weight, bias, izv, wzv) = (ops[0], ops[1], ops[2], ops[3], ops[4]);
    let it = l.ty(input);
    let rt = l.ty(ssa.result(op, 0));
    let rdims = rt.dims().unwrap_or_default();
    let rank = rdims.len();
    let (ie, re) = (elem(&it), elem(&rt));
    let (pad_a, stride, dil) = (ints(ssa, op, "pad"), ints(ssa, op, "stride"), ints(ssa, op, "dilation"));
    let Some(acc) = acc_type(ssa, op) else { return false };
    let static_ = |t: &Type<'_>| !t.dims().unwrap_or_default().contains(&Dim::DYNAMIC);
    if !static_(&l.ty(weight)) || !static_(&l.ty(bias)) {
        return false;
    }
    let (Some(izp), Some(wzp)) = (zp_value(ssa, izv), zp_value(ssa, wzv)) else { return false };
    if !zp_ok(ssa, izv, izp) || !zp_ok(ssa, wzv, wzp) {
        return false;
    }
    let null = izp == 0 && wzp == 0;
    let ws = l.ty(weight).dims().unwrap_or_default();
    let mut zero_attr = zero(&ie);
    if !null {
        let w = ie.bit_width().unwrap_or(8);
        if izp < -(1i64 << (w - 1)) || izp > (1i64 << (w - 1)) - 1 {
            return false;
        }
        zero_attr = Attribute::integer(i128::from(izp), ie.clone());
    }
    l.rw.set_before(op);
    let dyn_dims = l.conv_dyn_dims(input, weight, &rdims, &pad_a, &stride, &dil, &[1, 2], &[0, 1]);
    let mut pad = vec![0, 0];
    pad.extend(&pad_a);
    pad.extend([0, 0]);
    input = l.apply_pad(op, input, &pad, zero_attr);
    let conv_dims = [rdims[0], rdims[1], rdims[2], ws[2], ws[3]];
    let conv_ty = Type::tensor(&conv_dims, acc.clone());
    let empty = l.empty(&conv_dims, acc.clone(), &dyn_dims);
    let z = l.constant(zero(&acc), acc.clone());
    let fill = l.fill(op, z, empty, conv_ty.clone());
    let zt = l.ssa().result(fill, 0);
    let bias_empty = l.empty(&rdims, re.clone(), &dyn_dims);
    let maps = [l.broadcasting_map(bias, bias_empty), AffineMap::identity(rank as u32), AffineMap::identity(rank as u32)];
    let reassoc: Vec<Vec<i64>> = (0..rank as i64).map(|i| if i as usize == rank - 1 { vec![i, i + 1] } else { vec![i] }).collect();
    let float = matches!(ie, Type::Float(_));
    let result = if null {
        let c = windowed!(l, op, DepthwiseConv2dNhwcHwcm, DepthwiseConv2dNhwcHwcmParts, [input, weight], zt, conv_ty, &stride, &dil, false);
        let mut v = l.yaml_named(c, Named::MulAdd, Layout::Depthwise, false, &stride, &dil);
        if acc != re {
            v = l.tosa_cast(v, Type::tensor(&conv_dims, re.clone()));
        }
        let r = l.collapse(v, &reassoc, rt.clone());
        let g = l.generic(op, core::slice::from_ref(&rt), &[bias, r], &[bias_empty], &maps, &vec![true; rank], |l, a| {
            let result = l.ty(a[0]);
            vec![if float {
                l.rw.put(arith::AddF::default(), arith::AddF::state(arith::AddFParts { lhs: a[0], rhs: a[1], result }, Vec::new(), None))
            } else {
                l.rw.put(arith::AddI::default(), arith::AddI::state(arith::AddIParts { lhs: a[0], rhs: a[1], result }, Vec::new(), None))
            }]
        });
        l.ssa().result(g, 0)
    } else {
        let i = l.i32_const(izp);
        let k = l.i32_const(wzp);
        let c = windowed!(l, op, DepthwiseConv2dNhwcHwcmQ, DepthwiseConv2dNhwcHwcmQParts, [input, weight, i, k], zt, conv_ty, &stride, &dil, false);
        let v = l.yaml_named(c, Named::MulAddZp, Layout::Depthwise, true, &stride, &dil);
        let r = l.collapse(v, &reassoc, rt.clone());
        let g = l.generic(op, core::slice::from_ref(&rt), &[bias, r], &[bias_empty], &maps, &vec![true; rank], |l, a| {
            let rt = l.ty(a[1]);
            let in_ty = l.ty(a[0]);
            let bv = if in_ty != rt { l.rw.put(arith::ExtSI::default(), arith::ExtSI::state(arith::ExtSIParts { input: a[0], in_ty, out: rt.clone() }, Vec::new(), None)) } else { a[0] };
            vec![l.rw.put(arith::AddI::default(), arith::AddI::state(arith::AddIParts { lhs: bv, rhs: a[1], result: rt }, Vec::new(), None))]
        });
        l.ssa().result(g, 0)
    };
    l.rw.replace_op(op, &[result]);
    true
}

/// `MatMulConverter`
fn matmul<'a, O: TosaLinalgNamedRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId) -> bool {
    let p = tosa::MatMulOp::parts(l.ssa(), op);
    let ot = p.output.clone();
    let od = ot.dims().unwrap_or_default();
    let (Some(az), Some(bz)) = (zp_value(l.ssa(), p.a_zp), zp_value(l.ssa(), p.b_zp)) else { return false };
    if !zp_ok(l.ssa(), p.a_zp, az) || !zp_ok(l.ssa(), p.b_zp, bz) || od.len() < 3 {
        return false;
    }
    l.rw.set_before(op);
    let mut dyn_dims = Vec::new();
    for (i, (src, d)) in [(p.a, 0), (p.a, 1), (p.b, 2)].iter().enumerate() {
        if od[i] == Dim::DYNAMIC {
            dyn_dims.push(l.tdim(*src, *d));
        }
    }
    let oe = elem(&ot);
    let z = l.constant(zero(&oe), oe.clone());
    let empty = l.empty(&od, oe, &dyn_dims);
    let fill = l.fill(op, z, empty, ot.clone());
    let zt = l.ssa().result(fill, 0);
    let v = if az == 0 && bz == 0 {
        let region = l.region(op);
        let m = |r: [u32; 3]| Attribute::from(&AffineMap { dims: 4, syms: 0, results: r.iter().map(|d| AffineExpr::Dim(*d)).collect() });
        let maps = Attribute::Array(vec![m([0, 1, 3]), m([0, 3, 2]), m([0, 1, 2])]);
        let (inputs_ty, outputs_ty) = (vec![l.ty(p.a), l.ty(p.b)], vec![l.ty(zt)]);
        let parts = linalg::BatchMatmulParts { inputs: vec![p.a, p.b], outputs: vec![zt], region, inputs_ty, outputs_ty, result_tensors: vec![ot.clone()] };
        let c = l.rw.create(linalg::BatchMatmul { indexing_maps: Some(maps), cast: None }, linalg::BatchMatmul::state(parts, Vec::new(), None));
        l.structured(c, RegionLocs::Unknown, |l, a| l.named_body(Named::MulAdd, a));
        l.ssa().result(c, 0)
    } else {
        let ac = l.i32_const(az);
        let bc = l.i32_const(bz);
        let region = l.region(op);
        let inputs = vec![p.a, p.b, ac, bc];
        let inputs_ty = inputs.iter().map(|v| l.ty(*v)).collect();
        let outputs_ty = vec![l.ty(zt)];
        let parts = linalg::QuantizedBatchMatmulParts { inputs, outputs: vec![zt], region, inputs_ty, outputs_ty, result_tensors: vec![ot.clone()] };
        let c = l.rw.create(linalg::QuantizedBatchMatmul::default(), linalg::QuantizedBatchMatmul::state(parts, Vec::new(), None));
        l.yaml_named(c, Named::MulAddZp, Layout::QBatchMatmul, true, &[], &[])
    };
    l.rw.replace_op(op, &[v]);
    true
}

/// `MaxPool2dConverter`
fn max_pool<'a, O: TosaLinalgNamedRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId) -> bool {
    let p = tosa::MaxPool2dOp::parts(l.ssa(), op);
    let (input, it, ot) = (p.input, p.input_ty.clone(), p.output.clone());
    let unsigned = matches!(elem(&ot), Type::Integer { signedness: Signedness::Unsigned, .. });
    let rt = signless(&ot);
    let re = elem(&it);
    let ssa = l.ssa();
    let (kernel, pad_a, stride) = (ints(ssa, op, "kernel"), ints(ssa, op, "pad"), ints(ssa, op, "stride"));
    let ignore = matches!(ssa.get::<tosa::MaxPool2dOp<'a>>(op).and_then(|m| m.nan_mode.clone()), Some(Attribute::Extended { ext, .. }) if ext.body.as_deref().is_some_and(|b| b.contains("IGNORE")));
    let rd = ot.dims().unwrap_or_default();
    if rd.len() != 4 || kernel.len() < 2 || stride.len() < 2 || pad_a.len() < 4 {
        return false;
    }
    let initial: Attribute<'a> = match &re {
        Type::Float(k @ (FloatKind::F32 | FloatKind::BF16 | FloatKind::F16)) => Const::scalar(Scalar::Float(ApFloat::largest(*k, true)), re.clone()).into(),
        Type::Integer { width, .. } if unsigned => match Attribute::integer(0, Type::int(*width)) {
            Attribute::Int { lit, .. } => Attribute::Int { lit, ty: Some(re.clone()) },
            a => a,
        },
        Type::Integer { width, .. } => Attribute::integer(-(1i128 << (width - 1)), re.clone()),
        _ => return false,
    };
    l.rw.set_before(op);
    let mut dyn_dims = Vec::new();
    if rd[0] == Dim::DYNAMIC {
        dyn_dims.push(l.tdim(input, 0));
    }
    for dim in [1usize, 2] {
        if rd[dim] != Dim::DYNAMIC {
            continue;
        }
        let i = dim - 1;
        let ihw = l.tdim(input, dim as i64);
        let khw = l.cidx(kernel[i]);
        dyn_dims.push(l.output_dim(ihw, pad_a[2 * i], pad_a[2 * i + 1], khw, stride[i], 1));
    }
    if rd[3] == Dim::DYNAMIC {
        dyn_dims.push(l.tdim(input, 3));
    }
    let mut pad = vec![0, 0];
    pad.extend(&pad_a);
    pad.extend([0, 0]);
    let padded = l.apply_pad(op, input, &pad, initial.clone());
    let iv = l.constant(initial, re.clone());
    let empty = l.empty(&rt.dims().unwrap_or_default(), elem(&rt), &dyn_dims);
    let fill = l.fill(op, iv, empty, rt.clone());
    let filled = l.ssa().result(fill, 0);
    let window = l.empty(&kernel, re.clone(), &[]);
    if unsigned {
        let c = windowed!(l, op, PoolingNhwcMaxUnsigned, PoolingNhwcMaxUnsignedParts, [padded, window], filled, rt, &stride, &[1, 1], true);
        let v = l.yaml_named(c, Named::MaxU, Layout::Pooling, false, &stride, &[1, 1]);
        l.rw.replace_op(op, &[v]);
        return true;
    }
    let c = windowed!(l, op, PoolingNhwcMax, PoolingNhwcMaxParts, [padded, window], filled, rt, &stride, &[1, 1], true);
    let v = l.yaml_named(c, Named::MaxS, Layout::Pooling, false, &stride, &[1, 1]);
    if !matches!(re, Type::Float(_)) || !ignore {
        l.rw.replace_op(op, &[v]);
        return true;
    }
    // nan_mode IGNORE: the pooling as a generic whose body selects the output where the input is NaN
    let maps: Vec<AffineMap> = match &memoized(Layout::Pooling, false, &stride, &[1, 1]) {
        Attribute::Array(ms) => ms.iter().filter_map(|m| AffineMap::try_from(m).ok()).collect(),
        _ => Vec::new(),
    };
    let ssa = l.ssa();
    let Some(&block) = ssa.regions(c).first().and_then(|r| ssa.blocks(*r).first()) else { return false };
    let old_args: Vec<ValueId> = ssa.args(block).to_vec();
    let Some(max_op) = ssa.first_op(block) else { return false };
    let g = l.generic(op, core::slice::from_ref(&rt), &[padded, window], &[filled], &maps, &[true, true, true, true, false, false], |l, a| {
        let mut m = Mapping::default();
        for (x, y) in old_args.iter().zip(a) {
            m.map_value(*x, *y);
        }
        let cl = l.rw.clone_op(max_op, &mut m);
        let r = l.ssa().result(cl, 0);
        let mut cmp = arith::CmpF::default();
        // the predicate's enum is not exported: set as the property it reads from (14: uno)
        let _ = mlirformat::Op::set_prop(&mut cmp, "predicate", Some(Attribute::i64(14)));
        let ty = l.ty(a[0]);
        let nan = l.rw.put(cmp, arith::CmpF::state(arith::CmpFParts { lhs: a[0], rhs: a[0], ty, result: Type::int(1) }, Vec::new(), None));
        let last = a[a.len() - 1];
        let result = l.ty(r);
        vec![l.rw.put(arith::Select::default(), arith::Select::state(arith::SelectParts { condition: nan, true_value: last, false_value: r, condition_ty: Type::int(1), result }, Vec::new(), None))]
    });
    let gv = l.ssa().result(g, 0);
    l.rw.erase_op(c);
    l.rw.replace_op(op, &[gv]);
    true
}

/// `AvgPool2dConverter`
fn avg_pool<'a, O: TosaLinalgNamedRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId) -> bool {
    let p = tosa::AvgPool2dOp::parts(l.ssa(), op);
    let (input, izv, ozv) = (p.input, p.input_zp, p.output_zp);
    let it = p.input_ty.clone();
    let ie = elem(&it);
    let rt = p.output.clone();
    let re = elem(&rt);
    let ssa = l.ssa();
    let Some(acc) = acc_type(ssa, op) else { return false };
    let acc_ty = Type::tensor(&rt.dims().unwrap_or_default(), acc.clone());
    let (Some(izp), Some(ozp)) = (zp_value(ssa, izv), zp_value(ssa, ozv)) else { return false };
    let (pad_a, kernel, stride) = (ints(ssa, op, "pad"), ints(ssa, op, "kernel"), ints(ssa, op, "stride"));
    let dynamic: Vec<Vec<i64>> = [&it, &rt].iter().map(|t| t.dims().unwrap_or_default()).filter(|d| d.contains(&Dim::DYNAMIC)).collect();
    if dynamic.iter().any(|d| d[1..].contains(&Dim::DYNAMIC)) || kernel.len() < 2 || stride.len() < 2 || pad_a.len() < 4 {
        return false;
    }
    l.rw.set_before(op);
    let dyn_dims = if dynamic.is_empty() { Vec::new() } else { vec![l.tdim(input, 0)] };
    let mut pad = vec![0, 0];
    pad.extend(&pad_a);
    pad.extend([0, 0]);
    let padded = l.apply_pad(op, input, &pad, zero(&ie));
    let iv = l.constant(zero(&acc), acc.clone());
    let empty = l.empty(&acc_ty.dims().unwrap_or_default(), acc.clone(), &dyn_dims);
    let fill = l.fill(op, iv, empty, acc_ty.clone());
    let filled = l.ssa().result(fill, 0);
    let window = l.empty(&kernel, acc.clone(), &[]);
    let c = windowed!(l, op, PoolingNhwcSum, PoolingNhwcSumParts, [padded, window], filled, acc_ty, &stride, &[1, 1], true);
    let pool = l.yaml_named(c, Named::Sum, Layout::Pooling, false, &stride, &[1, 1]);
    let ih = l.tdim(pool, 1);
    let iw = l.tdim(pool, 2);
    let one = l.cidx(1);
    let ih = l.arith2(b'-', ih, one);
    let iw = l.arith2(b'-', iw, one);
    let gempty = l.empty(&rt.dims().unwrap_or_default(), re.clone(), &dyn_dims);
    let rank = rt.dims().unwrap_or_default().len() as u32;
    let id = AffineMap::identity(rank);
    let g = l.generic(op, core::slice::from_ref(&rt), &[pool], &[gempty], &[id.clone(), id], &vec![true; rank as usize], |l, a| {
        let zero_i = l.cidx(0);
        // a padded dim's valid count reduced by how far the window hangs over the padding
        let pad_fn = |l: &mut L<'_, '_, 'a, O>, valid: ValueId, pos: ValueId, pd: i64| -> ValueId {
            if pd == 0 {
                return valid;
            }
            let pv = l.cidx(pd);
            let dpos = l.arith2(b'-', pos, pv);
            let off = l.arith2(b'<', dpos, zero_i);
            l.arith2(b'+', valid, off)
        };
        let coverage = |l: &mut L<'_, '_, 'a, O>, i: usize, isize: ValueId| -> ValueId {
            let sv = l.cidx(stride[i - 1]);
            let mut val = l.cidx(kernel[i - 1]);
            let mut left = l.index(i as i64);
            let mut right = l.arith2(b'-', isize, left);
            left = l.arith2(b'*', left, sv);
            right = l.arith2(b'*', right, sv);
            val = pad_fn(l, val, left, pad[i * 2]);
            val = pad_fn(l, val, right, pad[i * 2 + 1]);
            l.arith2(b'>', one, val)
        };
        let kh = coverage(l, 1, ih);
        let kw = coverage(l, 2, iw);
        let m = l.arith2(b'*', kh, kw);
        let count = l.cast_scalar(m, &Type::int(32), false);
        let mut pv = a[0];
        if matches!(acc, Type::Float(_)) {
            let cf = l.cast_scalar(count, &acc, false);
            let result = l.ty(pv);
            pv = l.rw.put(arith::DivF::default(), arith::DivF::state(arith::DivFParts { lhs: pv, rhs: cf, result }, Vec::new(), None));
            if acc.bit_width() > re.bit_width() {
                pv = l.cast_scalar(pv, &re, false);
            }
            return vec![pv];
        }
        if izp != 0 {
            let z = l.constant(Attribute::integer(i128::from(izp), acc.clone()), acc.clone());
            let off = l.arith2(b'*', count, z);
            pv = l.arith2(b'-', pv, off);
        }
        let i32t = Type::int(32);
        let one32 = l.i32_const(1);
        let t32 = l.i32_const(32);
        let csub = l.arith2(b'-', count, one32);
        let lz = l.rw.put(math::CountLeadingZerosOp::default(), math::CountLeadingZerosOp::state(math::CountLeadingZerosOpParts { operand: csub, result: i32t.clone() }, Vec::new(), None));
        let k = l.arith2(b'-', t32, lz);
        let k64 = l.cast_scalar(k, &Type::int(64), true);
        let tsp = l.constant(Attribute::integer((1 << 30) + 1, Type::int(64)), Type::int(64));
        let result = l.ty(tsp);
        let num = l.rw.put(arith::ShLI::default(), arith::ShLI::state(arith::ShLIParts { lhs: tsp, rhs: k64, result }, Vec::new(), None));
        let c64 = l.cast_scalar(count, &Type::int(64), true);
        let mult = l.arith2(b'/', num, c64);
        let mult = l.cast_scalar(mult, &i32t, false);
        let k8 = l.cast_scalar(k, &Type::int(8), false);
        let t8 = l.constant(Attribute::integer(30, Type::int(8)), Type::int(8));
        let shift = l.arith2(b'+', k8, t8);
        let (value_ty, multiplier_ty, shift_ty) = (l.ty(pv), l.ty(mult), l.ty(shift));
        let parts = tosa::ApplyScaleOpParts { value: pv, multiplier: mult, shift, value_ty, multiplier_ty, shift_ty, output: i32t.clone() };
        let mut scaled = l.rw.put(tosa::ApplyScaleOp { rounding_mode: Attribute::dialect("tosa.rounding_mode", "<SINGLE_ROUND>") }, tosa::ApplyScaleOp::state(parts, Vec::new(), None));
        if ozp != 0 {
            let st = l.ty(scaled);
            let z = l.constant(Attribute::integer(i128::from(ozp), st.clone()), st);
            scaled = l.arith2(b'+', scaled, z);
        }
        let w = re.bit_width().unwrap_or(32);
        let mn = l.constant(Attribute::integer(-(1i128 << (w - 1)), acc.clone()), acc.clone());
        let mx = l.constant(Attribute::integer((1i128 << (w - 1)) - 1, acc.clone()), acc.clone());
        let lo = l.arith2(b'>', mn, scaled);
        let mut c = l.arith2(b'<', mx, lo);
        if re != l.ty(c) {
            c = l.cast_scalar(c, &re, false);
        }
        vec![c]
    });
    let gv = l.ssa().result(g, 0);
    l.rw.replace_op(op, &[gv]);
    true
}

/// `TransposeConverter`
fn transpose<'a, O: TosaLinalgNamedRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId) -> bool {
    let input = l.ssa().operand(op, 0);
    let Some(perms) = l.ssa().get::<tosa::TransposeOp<'a>>(op).and_then(|t| t.perms.dense_values()) else { return false };
    l.rw.set_before(op);
    let sizes = l.mixed_sizes(input);
    let permuted: Vec<Ofr> = perms.iter().filter_map(|p| sizes.get(*p as usize).copied()).collect();
    let e = elem(&l.ty(input));
    let init = l.empty_mixed(&permuted, e);
    let init_ty = l.ty(init);
    let region = l.region(op);
    let parts = linalg::TransposeParts { input, init, region, input_ty: l.ty(input), init_ty: init_ty.clone(), result: vec![init_ty] };
    let t = l.rw.create(linalg::Transpose { permutation: Attribute::dense_i64(&perms) }, linalg::Transpose::state(parts, Vec::new(), None));
    l.structured(t, RegionLocs::Operands, |l, a| l.named_body(Named::Copy, a));
    let v = l.ssa().result(t, 0);
    l.rw.replace_op(op, &[v]);
    true
}

/// Which lowering a pattern is
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Conv2dFhwc,
    Conv2dHwcf,
    Conv3d,
    Depthwise,
    MatMul,
    MaxPool,
    AvgPool,
    Transpose,
}

/// A lowering, as a type
pub trait Lowering {
    const KIND: Kind;
    const NAME: &'static str;
}

macro_rules! lowering {
    ($($t:ident, $k:ident;)*) => {$(
        #[doc = concat!("`", stringify!($t), "`")]
        pub struct $t;

        impl Lowering for $t {
            const KIND: Kind = Kind::$k;
            const NAME: &'static str = stringify!($t);
        }
    )*};
}

lowering! {
    ConvConverterFhwc, Conv2dFhwc;
    ConvConverterHwcf, Conv2dHwcf;
    Conv3DConverter, Conv3d;
    DepthwiseConvConverter, Depthwise;
    MatMulConverter, MatMul;
    MaxPool2dConverter, MaxPool;
    AvgPool2dConverter, AvgPool;
    TransposeConverter, Transpose;
}

/// The pattern of lowering `K`
pub struct ToLinalgNamed<K>(core::marker::PhantomData<K>);

impl<'a, O: TosaLinalgNamedRegistry<'a>, K: Lowering> Pattern<'a, O> for ToLinalgNamed<K> {
    const NAME: &'static str = K::NAME;

    fn matches(op: &O) -> bool {
        match K::KIND {
            Kind::Conv2dFhwc | Kind::Conv2dHwcf => Contains::<tosa::Conv2DOp<'a>>::as_op(op).is_some(),
            Kind::Conv3d => Contains::<tosa::Conv3DOp<'a>>::as_op(op).is_some(),
            Kind::Depthwise => Contains::<tosa::DepthwiseConv2DOp<'a>>::as_op(op).is_some(),
            Kind::MatMul => Contains::<tosa::MatMulOp<'a>>::as_op(op).is_some(),
            Kind::MaxPool => Contains::<tosa::MaxPool2dOp<'a>>::as_op(op).is_some(),
            Kind::AvgPool => Contains::<tosa::AvgPool2dOp<'a>>::as_op(op).is_some(),
            Kind::Transpose => Contains::<tosa::TransposeOp<'a>>::as_op(op).is_some(),
        }
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let l = &mut L { rw };
        match K::KIND {
            Kind::Conv2dFhwc => conv(l, op, Layout::ConvFhwc),
            Kind::Conv2dHwcf => conv(l, op, Layout::ConvHwcf),
            Kind::Conv3d => conv(l, op, Layout::Conv3d),
            Kind::Depthwise => depthwise(l, op),
            Kind::MatMul => matmul(l, op),
            Kind::MaxPool => max_pool(l, op),
            Kind::AvgPool => avg_pool(l, op),
            Kind::Transpose => transpose(l, op),
        }
    }
}

type P<K> = ToLinalgNamed<K>;

/// `tosa-to-linalg-named`, on a `func.func`: option `prefer-conv2d-kernel-layout-hwcf`; the ops
/// it lowers illegal (a full conversion upstream)
pub struct TosaToLinalgNamed;

impl<'a, O: TosaLinalgNamedRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for TosaToLinalgNamed {
    const NAME: &'static str = "tosa-to-linalg-named";
    const ANCHOR: Option<&'static str> = Some("func.func");
    const OPTIONS: &'static [&'static str] = &["prefer-conv2d-kernel-layout-hwcf"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let hwcf = matches!(options.get("prefer-conv2d-kernel-layout-hwcf"), Some("" | "true" | "1"));
        let keep = |n: &str| match n {
            "ConvConverterFhwc" => !hwcf,
            "ConvConverterHwcf" => hwcf,
            _ => true,
        };
        let patterns: Selection<'a, O, (P<ConvConverterFhwc>, (P<ConvConverterHwcf>, (P<Conv3DConverter>, (P<DepthwiseConvConverter>, (P<MatMulConverter>, (P<MaxPool2dConverter>, (P<AvgPool2dConverter>, (P<TransposeConverter>, ()))))))))> = Selection::filtered(keep);
        type Illegal<'a> = (IsOp<tosa::Conv2DOp<'a>>, (IsOp<tosa::Conv3DOp<'a>>, (IsOp<tosa::DepthwiseConv2DOp<'a>>, (IsOp<tosa::MaxPool2dOp<'a>>, (IsOp<tosa::AvgPool2dOp<'a>>, (IsOp<tosa::MatMulOp<'a>>, (IsOp<tosa::TransposeOp<'a>>, ())))))));
        apply_partial_conversion::<O, _, (), Illegal<'a>>(ssa, op, &patterns)
    }
}
