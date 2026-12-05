use alloc::vec;
use alloc::vec::Vec;

use crate::patterns;
use mlirformat::{Attribute, Dim, FloatKind, Type, tosa};

use crate::patterns::{Named, RegionLocs, i64_elements};
use mlirformat::{linalg_hand, Op};
use mlirformat::interfaces::types::Ofr;
use crate::{ConversionRewriter, Mapping, OpId, ValueId};
use mlirformat::{AffineExpr, AffineMap, ApFloat, Const, Scalar};
use mlirformat::arith;
use mlirformat::math;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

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

/// The windowed named op `$ty` (strides and dilations its only attributes) of `inputs` into
/// `output`, boxed, with a new region
macro_rules! named_op {
    ($cr:expr, $ty:path, $inputs:expr, $output:expr, $rt:expr, $stride:expr, $dil:expr, $vector:expr) => {{
        let inputs: Vec<ValueId> = $inputs.to_vec();
        let region = $cr.rw.new_region();
        let it = $cr.rw.body.types(&inputs);
        let ot = $cr.ty($output);
        let op: alloc::boxed::Box<dyn Op<'_> + '_> = alloc::boxed::Box::new(<$ty>::new(inputs, vec![$output], Some(i64_elements($stride, $vector)), Some(i64_elements($dil, $vector)), region, it, vec![ot], vec![($rt).clone()]));
        op
    }};
}

pub struct TosaToLinalgNamed;

#[patterns(converter, hwcf: bool)]
impl TosaToLinalgNamed {
    fn ints(cr: &Cr<'_, '_, '_>, op: OpId, name: &str) -> Vec<i64> {
        cr.rw.body.dense_i64(op, name)
    }

    fn ty<'a>(cr: &Cr<'_, 'a, '_>, v: ValueId) -> Type<'a> {
        cr.rw.body[v].ty.clone()
    }

    fn elem<'a>(t: &Type<'a>) -> Type<'a> {
        t.element_type().clone()
    }

    fn zp_ok(cr: &Cr<'_, '_, '_>, v: ValueId, zp: i64) -> bool {
        zp == 0 || Self::elem(&Self::ty(cr, v)) == Type::int(8)
    }

    fn zero<'a>(t: &Type<'a>) -> Attribute<'a> {
        match t {
            Type::Float(k) => Const::scalar(Scalar::Float(ApFloat::from_f64(*k, 0.0).expect("a float")), t.clone()).into(),
            _ => Attribute::integer(0, t.clone()),
        }
    }

    fn apply_pad<'a>(cr: &mut Cr<'_, 'a, '_>, input: ValueId, pad: &[i64], value: Attribute<'a>) -> ValueId {
        if pad.iter().all(|p| *p == 0) {
            return input;
        }
        let it = Self::ty(cr, input);
        let shape = it.dims().unwrap_or_default();
        let padded: Vec<i64> = shape.iter().enumerate().map(|(i, d)| if *d == Dim::DYNAMIC { *d } else { d + pad[2 * i] + pad[2 * i + 1] }).collect();
        let low: Vec<i64> = (0..shape.len()).map(|i| pad[2 * i]).collect();
        let high: Vec<i64> = (0..shape.len()).map(|i| pad[2 * i + 1]).collect();
        let et = Self::elem(&it);
        let pv = cr.constant(value, et.clone());
        cr.pad_static(input, &low, &high, pv, Type::tensor(&padded, et))
    }

    fn broadcasting_map(cr: &Cr<'_, '_, '_>, source: ValueId, result: ValueId) -> AffineMap {
        let (rr, sd) = ((Self::ty(cr, result)).dims().unwrap_or_default().len() as u32, (Self::ty(cr, source)).dims().unwrap_or_default());
        let results = if sd.len() == 1 && sd[0] == 1 { vec![AffineExpr::Const(0)] } else { (0..sd.len() as u32).map(|d| AffineExpr::Dim(d + rr - sd.len() as u32)).collect() };
        AffineMap { dims: rr, syms: 0, results }
    }

    fn broadcast_ext(cr: &mut Cr<'_, '_, '_>, source: ValueId, result: ValueId) -> ValueId {
        let rt = Self::ty(cr, result);
        let rank = rt.dims().unwrap_or_default().len();
        let maps = [Self::broadcasting_map(cr, source, result), AffineMap::identity(rank as u32)];
        let float = matches!(Self::elem(&rt), Type::Float(_));
        let g = cr.generic(core::slice::from_ref(&rt), &[source], &[result], &maps, &vec![true; rank], &mut |cr, a| {
            let rt = Self::ty(cr, a[1]);
            let v = match (Self::ty(cr, a[0]) != rt, float) {
                (false, _) => a[0],
                (true, true) => cr.emit(arith::ExtF { input: a[0], in_ty: cr.ty(a[0]), out: rt, ..Default::default() }),
                (true, false) => cr.emit(arith::ExtSI { input: a[0], in_ty: cr.ty(a[0]), out: rt, ..Default::default() }),
            };
            vec![v]
        });
        cr.rw.body[g].results[0]
    }

    fn output_dim(cr: &mut Cr<'_, '_, '_>, input: ValueId, before: i64, after: i64, kernel: ValueId, stride: i64, dilation: i64) -> ValueId {
        let one = cr.constant(Attribute::integer(1, (Type::Index).clone()), Type::Index);
        let pb = cr.cidx(before);
        let a = cr.emit(arith::AddI { lhs: input, rhs: pb, result: cr.ty(input), ..Default::default() });
        let pa = cr.cidx(after);
        let a = cr.emit(arith::AddI { lhs: a, rhs: pa, result: cr.ty(a), ..Default::default() });
        let k1 = cr.emit(arith::SubI { lhs: kernel, rhs: one, result: cr.ty(kernel), ..Default::default() });
        let d = cr.cidx(dilation);
        let dk = cr.emit(arith::MulI { lhs: d, rhs: k1, result: cr.ty(d), ..Default::default() });
        let dk1 = cr.emit(arith::AddI { lhs: dk, rhs: one, result: cr.ty(dk), ..Default::default() });
        let s = cr.emit(arith::SubI { lhs: a, rhs: dk1, result: cr.ty(a), ..Default::default() });
        let st = cr.cidx(stride);
        let q = cr.emit(arith::DivUI { lhs: s, rhs: st, result: cr.ty(s), ..Default::default() });
        cr.emit(arith::AddI { lhs: q, rhs: one, result: cr.ty(q), ..Default::default() })
    }

    fn conv_dyn_dims(cr: &mut Cr<'_, '_, '_>, input: ValueId, weight: ValueId, rdims: &[i64], pad: &[i64], stride: &[i64], dil: &[i64], in_dims: &[i64], k_dims: &[i64]) -> Vec<ValueId> {
        let mut dims: Vec<Option<ValueId>> = vec![None; rdims.len()];
        for i in 0..in_dims.len() {
            let (id, kd) = (in_dims[i] as usize, k_dims[i]);
            if rdims[id] == Dim::DYNAMIC {
                let init = cr.tdim(input, id as i64);
                let kern = cr.tdim(weight, kd);
                dims[id] = Some(Self::output_dim(cr, init, pad[2 * i], pad[2 * i + 1], kern, stride[i], dil[i]));
            }
        }
        let rank = (Self::ty(cr, input)).dims().unwrap_or_default().len();
        for i in 0..rank {
            if rdims[i] == Dim::DYNAMIC && dims[i].is_none() {
                dims[i] = Some(cr.tdim(input, i as i64));
            }
        }
        dims.into_iter().flatten().collect()
    }

    fn transpose_weight<'a>(cr: &mut Cr<'_, 'a, '_>, weight: ValueId, rank: usize) -> ValueId {
        let wt = Self::ty(cr, weight);
        let shape = wt.dims().unwrap_or_default();
        let perm: Vec<i64> = (1..rank as i64).chain([0]).collect();
        let ns: Vec<i64> = perm.iter().map(|p| shape[*p as usize]).collect();
        let perms = Attribute::dense_i32(&perm);
        cr.emit(tosa::TransposeOp { input1: weight.into(), perms, input1_ty: wt.clone(), output: Type::tensor(&ns, Self::elem(&wt)), ..Default::default() })
    }

    fn acc_type<'a>(cr: &Cr<'_, 'a, '_>, op: OpId) -> Option<Type<'a>> {
        match cr.rw.body[op].get("acc_type") {
            Some(Attribute::Type(t)) => Some(t.clone()),
            _ => None,
        }
    }

    fn conv(cr: &mut Cr<'_, '_, '_>, op: OpId, layout: Layout) -> bool {
        let b = &*cr.rw.body;
        let (mut input, mut weight, bias) = (b[op].operands()[0], b[op].operands()[1], b[op].operands()[2]);
        let (izv, wzv) = (b[op].operands()[3], b[op].operands()[4]);
        let it = Self::ty(cr, input);
        let rt = Self::ty(cr, cr.rw.body[op].results[0]);
        let ie = Self::elem(&it);
        let (pad_a, stride, dil) = (Self::ints(cr, op, "pad"), Self::ints(cr, op, "stride"), Self::ints(cr, op, "dilation"));
        let Some(acc) = Self::acc_type(cr, op) else { return false };
        let rdims = rt.dims().unwrap_or_default();
        let acc_ty = Type::tensor(&rdims, acc.clone());
        let (Some(izp), Some(wzp)) = (cr.rw.body.zp_value(izv), cr.rw.body.zp_value(wzv)) else { return false };
        if !Self::zp_ok(cr, izv, izp) || !Self::zp_ok(cr, wzv, wzp) {
            return false;
        }
        let has_zp = izp != 0 || wzp != 0;
        let static_ = |t: &Type<'_>| !t.dims().unwrap_or_default().contains(&Dim::DYNAMIC);
        if !static_(&Self::ty(cr, weight)) || !static_(&Self::ty(cr, bias)) {
            return false;
        }
        if matches!(ie, Type::Integer { signedness: mlirformat::Signedness::Unsigned, .. }) {
            return false;
        }
        let sizes: Vec<i64> = (1..rdims.len() as i64 - 1).collect();
        let dyn_dims = Self::conv_dyn_dims(cr, input, weight, &rdims, &pad_a, &stride, &dil, &sizes, &sizes);
        let mut zero_attr = Self::zero(&ie);
        if has_zp {
            let w = ie.bit_width().unwrap_or(8);
            let (lo, hi) = (-(1i64 << (w - 1)), (1i64 << (w - 1)) - 1);
            if izp < lo || izp > hi {
                return false;
            }
            zero_attr = Attribute::integer(i128::from(izp), ie.clone());
        }
        let mut pad = vec![0, 0];
        pad.extend(&pad_a);
        pad.extend([0, 0]);
        input = Self::apply_pad(cr, input, &pad, zero_attr);
        let rank = it.dims().unwrap_or_default().len();
        if (rank == 4 && layout == Layout::ConvHwcf) || rank == 5 {
            weight = Self::transpose_weight(cr, weight, rank);
        }
        let empty = cr.empty(&rdims, acc.clone(), &dyn_dims);
        let bb = Self::broadcast_ext(cr, bias, empty);
        let conv = if has_zp {
            let i = cr.constant(Attribute::integer(i128::from(izp), (Type::int(32)).clone()), Type::int(32));
            let k = cr.constant(Attribute::integer(i128::from(wzp), (Type::int(32)).clone()), Type::int(32));
            let inputs = [input, weight, i, k];
            let op = match layout {
                Layout::ConvFhwc => named_op!(cr, linalg_hand::Conv2dNhwcFhwcQ, &inputs, bb, &rt, &stride, &dil, false),
                Layout::ConvHwcf => named_op!(cr, linalg_hand::Conv2dNhwcHwcfQ, &inputs, bb, &rt, &stride, &dil, false),
                _ => named_op!(cr, linalg_hand::Conv3dNdhwcDhwcfQ, &inputs, bb, &rt, &stride, &dil, false),
            };
            let c = Self::yaml_named(cr, op, Named::MulAddZp, layout, true, &stride, &dil);
            cr.rw.body[c].results[0]
        } else {
            let inputs = [input, weight];
            let op = match layout {
                Layout::ConvFhwc => named_op!(cr, linalg_hand::Conv2dNhwcFhwc, &inputs, bb, &acc_ty, &stride, &dil, false),
                Layout::ConvHwcf => named_op!(cr, linalg_hand::Conv2dNhwcHwcf, &inputs, bb, &acc_ty, &stride, &dil, false),
                _ => named_op!(cr, linalg_hand::Conv3dNdhwcDhwcf, &inputs, bb, &acc_ty, &stride, &dil, false),
            };
            let c = Self::yaml_named(cr, op, Named::MulAdd, layout, false, &stride, &dil);
            let mut v = cr.rw.body[c].results[0];
            if rt != acc_ty {
                v = cr.emit(tosa::CastOp { input: v.into(), input_ty: Self::ty(cr, v), output: rt, ..Default::default() });
            }
            v
        };
        cr.replace_values(op, &[conv]);
        true
    }

    #[convert(tosa::Conv2DOp, when = !hwcf, untyped)]
    fn conv2d_fhwc<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::Conv2DOp<'a>) -> bool {
        Self::conv(cr, op, Layout::ConvFhwc)
    }

    #[convert(tosa::Conv2DOp, when = hwcf, untyped)]
    fn conv2d_hwcf<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::Conv2DOp<'a>) -> bool {
        Self::conv(cr, op, Layout::ConvHwcf)
    }

    #[convert(tosa::Conv3DOp, untyped)]
    fn conv3d<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::Conv3DOp<'a>) -> bool {
        Self::conv(cr, op, Layout::Conv3d)
    }

    #[convert(tosa::DepthwiseConv2DOp, untyped)]
    fn depthwise<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::DepthwiseConv2DOp<'a>) -> bool {
        let b = &*cr.rw.body;
        let (mut input, weight, bias) = (b[op].operands()[0], b[op].operands()[1], b[op].operands()[2]);
        let (izv, wzv) = (b[op].operands()[3], b[op].operands()[4]);
        let it = Self::ty(cr, input);
        let rt = Self::ty(cr, cr.rw.body[op].results[0]);
        let rdims = rt.dims().unwrap_or_default();
        let rank = rdims.len();
        let (ie, re) = (Self::elem(&it), Self::elem(&rt));
        let (pad_a, stride, dil) = (Self::ints(cr, op, "pad"), Self::ints(cr, op, "stride"), Self::ints(cr, op, "dilation"));
        let Some(acc) = Self::acc_type(cr, op) else { return false };
        let static_ = |t: &Type<'_>| !t.dims().unwrap_or_default().contains(&Dim::DYNAMIC);
        if !static_(&Self::ty(cr, weight)) || !static_(&Self::ty(cr, bias)) {
            return false;
        }
        let dyn_dims = Self::conv_dyn_dims(cr, input, weight, &rdims, &pad_a, &stride, &dil, &[1, 2], &[0, 1]);
        let (Some(izp), Some(wzp)) = (cr.rw.body.zp_value(izv), cr.rw.body.zp_value(wzv)) else { return false };
        if !Self::zp_ok(cr, izv, izp) || !Self::zp_ok(cr, wzv, wzp) {
            return false;
        }
        let null = izp == 0 && wzp == 0;
        let ws = (Self::ty(cr, weight)).dims().unwrap_or_default();
        let mut zero_attr = Self::zero(&ie);
        if !null {
            let w = ie.bit_width().unwrap_or(8);
            if izp < -(1i64 << (w - 1)) || izp > (1i64 << (w - 1)) - 1 {
                return false;
            }
            zero_attr = Attribute::integer(i128::from(izp), ie.clone());
        }
        let mut pad = vec![0, 0];
        pad.extend(&pad_a);
        pad.extend([0, 0]);
        input = Self::apply_pad(cr, input, &pad, zero_attr);
        let conv_dims = [rdims[0], rdims[1], rdims[2], ws[2], ws[3]];
        let conv_ty = Type::tensor(&conv_dims, acc.clone());
        let empty = cr.empty(&conv_dims, acc.clone(), &dyn_dims);
        let zero = cr.constant(Self::zero(&acc), acc.clone());
        let fill = cr.fill(zero, empty, conv_ty.clone());
        let zt = cr.rw.body[fill].results[0];
        let bias_empty = cr.empty(&rdims, re.clone(), &dyn_dims);
        let maps = [Self::broadcasting_map(cr, bias, bias_empty), AffineMap::identity(rank as u32), AffineMap::identity(rank as u32)];
        let reassoc: Vec<Vec<i64>> = (0..rank as i64).map(|i| if i as usize == rank - 1 { vec![i, i + 1] } else { vec![i] }).collect();
        let float = matches!(ie, Type::Float(_));
        let result = if null {
            let op = named_op!(cr, linalg_hand::DepthwiseConv2dNhwcHwcm, &[input, weight], zt, &conv_ty, &stride, &dil, false);
            let c = Self::yaml_named(cr, op, Named::MulAdd, Layout::Depthwise, false, &stride, &dil);
            let mut v = cr.rw.body[c].results[0];
            if acc != re {
                v = cr.emit(tosa::CastOp { input: v.into(), input_ty: Self::ty(cr, v), output: Type::tensor(&conv_dims, re.clone()), ..Default::default() });
            }
            let r = cr.collapse(v, &reassoc, rt.clone());
            let g = cr.generic(core::slice::from_ref(&rt), &[bias, r], &[bias_empty], &maps, &vec![true; rank], &mut |cr, a| vec![if float { cr.emit(arith::AddF { lhs: a[0], rhs: a[1], result: cr.ty(a[0]), ..Default::default() }) } else { cr.emit(arith::AddI { lhs: a[0], rhs: a[1], result: cr.ty(a[0]), ..Default::default() }) }]);
            cr.rw.body[g].results[0]
        } else {
            let i = cr.constant(Attribute::integer(i128::from(izp), (Type::int(32)).clone()), Type::int(32));
            let k = cr.constant(Attribute::integer(i128::from(wzp), (Type::int(32)).clone()), Type::int(32));
            let op = named_op!(cr, linalg_hand::DepthwiseConv2dNhwcHwcmQ, &[input, weight, i, k], zt, &conv_ty, &stride, &dil, false);
            let c = Self::yaml_named(cr, op, Named::MulAddZp, Layout::Depthwise, true, &stride, &dil);
            let v = cr.rw.body[c].results[0];
            let r = cr.collapse(v, &reassoc, rt.clone());
            let g = cr.generic(core::slice::from_ref(&rt), &[bias, r], &[bias_empty], &maps, &vec![true; rank], &mut |cr, a| {
                let rt = Self::ty(cr, a[1]);
                let bv = if Self::ty(cr, a[0]) != rt { cr.emit(arith::ExtSI { input: a[0], in_ty: cr.ty(a[0]), out: rt, ..Default::default() }) } else { a[0] };
                vec![cr.emit(arith::AddI { lhs: bv, rhs: a[1], result: cr.ty(bv), ..Default::default() })]
            });
            cr.rw.body[g].results[0]
        };
        cr.replace_values(op, &[result]);
        true
    }

    fn batch_matmul_maps<'a>() -> Attribute<'a> {
        let m = |r: [u32; 3]| Attribute::from(&AffineMap { dims: 4, syms: 0, results: r.iter().map(|d| AffineExpr::Dim(*d)).collect() });
        Attribute::Array(vec![m([0, 1, 3]), m([0, 3, 2]), m([0, 1, 2])])
    }

    #[convert(tosa::MatMulOp, untyped)]
    fn matmul<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::MatMulOp<'a>) -> bool {
        let b = &*cr.rw.body;
        let (a0, a1, azv, bzv) = (b[op].operands()[0], b[op].operands()[1], b[op].operands()[2], b[op].operands()[3]);
        let ot = Self::ty(cr, cr.rw.body[op].results[0]);
        let od = ot.dims().unwrap_or_default();
        let mut dyn_dims = Vec::new();
        for (i, (src, d)) in [(a0, 0), (a0, 1), (a1, 2)].iter().enumerate() {
            if od[i] == Dim::DYNAMIC {
                dyn_dims.push(cr.tdim(*src, *d));
            }
        }
        let oe = Self::elem(&ot);
        let zero = cr.constant(Self::zero(&oe), oe.clone());
        let empty = cr.empty(&od, oe, &dyn_dims);
        let fill = cr.fill(zero, empty, ot.clone());
        let zt = cr.rw.body[fill].results[0];
        let (Some(az), Some(bz)) = (cr.rw.body.zp_value(azv), cr.rw.body.zp_value(bzv)) else { return false };
        if !Self::zp_ok(cr, azv, az) || !Self::zp_ok(cr, bzv, bz) {
            return false;
        }
        let (a, bb) = (o[0][0], o[1][0]);
        let r = if az == 0 && bz == 0 {
            let region = cr.rw.new_region();
            let it = cr.rw.body.types(&[a, bb]);
            let op = linalg_hand::BatchMatmul { inputs: vec![a, bb], outputs: vec![zt], indexing_maps: Some(Self::batch_matmul_maps()), region, inputs_ty: it, outputs_ty: vec![cr.ty(zt)], result_tensors: vec![ot.clone()], ..Default::default() };
            cr.named(alloc::boxed::Box::new(op), Named::MulAdd, RegionLocs::Unknown)
        } else {
            let ac = cr.constant(Attribute::integer(i128::from(az), (Type::int(32)).clone()), Type::int(32));
            let bc = cr.constant(Attribute::integer(i128::from(bz), (Type::int(32)).clone()), Type::int(32));
            let region = cr.rw.new_region();
            let inputs = vec![a, bb, ac, bc];
            let it = cr.rw.body.types(&inputs);
            let op = linalg_hand::QuantizedBatchMatmul::new(inputs, vec![zt], region, it, vec![cr.ty(zt)], vec![ot.clone()]);
            Self::yaml_named(cr, alloc::boxed::Box::new(op), Named::MulAddZp, Layout::QBatchMatmul, true, &[], &[])
        };
        let v = cr.rw.body[r].results[0];
        cr.replace_values(op, &[v]);
        true
    }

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

    fn yaml_named<'a>(cr: &mut Cr<'_, 'a, '_>, op: alloc::boxed::Box<dyn Op<'a> + 'a>, kind: Named, layout: Layout, quantized: bool, stride: &[i64], dil: &[i64]) -> OpId {
        let p = cr.named(op, kind, RegionLocs::Unknown);
        cr.rw.body[p].set("linalg.memoized_indexing_maps", Self::memoized(layout, quantized, stride, dil));
        p
    }

    #[convert(tosa::MaxPool2dOp)]
    fn max_pool<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::MaxPool2dOp<'a>) -> bool {
        let input = o[0][0];
        let it = Self::ty(cr, input);
        let ot = Self::ty(cr, cr.rw.body[op].results[0]);
        let unsigned = matches!(Self::elem(&ot), Type::Integer { signedness: mlirformat::Signedness::Unsigned, .. });
        let Some(rt) = cr.type_converter().and_then(|tc| tc.convert(&ot)) else { return false };
        let re = Self::elem(&it);
        let (kernel, pad_a, stride) = (Self::ints(cr, op, "kernel"), Self::ints(cr, op, "pad"), Self::ints(cr, op, "stride"));
        let rd = ot.dims().unwrap_or_default();
        let mut dyn_dims = Vec::new();
        if rd[0] == Dim::DYNAMIC {
            dyn_dims.push(cr.tdim(input, 0));
        }
        for dim in [1usize, 2] {
            if rd[dim] != Dim::DYNAMIC {
                continue;
            }
            let i = dim - 1;
            let ihw = cr.tdim(input, dim as i64);
            let khw = cr.cidx(kernel[i]);
            dyn_dims.push(Self::output_dim(cr, ihw, pad_a[2 * i], pad_a[2 * i + 1], khw, stride[i], 1));
        }
        if rd[3] == Dim::DYNAMIC {
            dyn_dims.push(cr.tdim(input, 3));
        }
        let initial: Attribute = match &re {
            Type::Float(k @ (FloatKind::F32 | FloatKind::BF16 | FloatKind::F16)) => Const::scalar(Scalar::Float(ApFloat::largest(*k, true)), re.clone()).into(),
            Type::Integer { width, .. } if unsigned => Attribute::integer(0, (Type::int(*width)).clone()).with_ty(&re),
            Type::Integer { width, .. } => Attribute::integer(-(1i128 << (width - 1)), re.clone()),
            _ => return false,
        };
        let mut pad = vec![0, 0];
        pad.extend(&pad_a);
        pad.extend([0, 0]);
        let padded = Self::apply_pad(cr, input, &pad, initial.clone());
        let iv = cr.constant(initial, re.clone());
        let empty = cr.empty(&rt.dims().unwrap_or_default(), Self::elem(&rt), &dyn_dims);
        let fill = cr.fill(iv, empty, rt.clone());
        let filled = cr.rw.body[fill].results[0];
        let window = cr.empty(&kernel, re.clone(), &[]);
        if unsigned {
            let pool = named_op!(cr, linalg_hand::PoolingNhwcMaxUnsigned, &[padded, window], filled, &rt, &stride, &[1, 1], true);
            let p = Self::yaml_named(cr, pool, Named::MaxU, Layout::Pooling, false, &stride, &[1, 1]);
            let v = cr.rw.body[p].results[0];
            cr.replace_values(op, &[v]);
            return true;
        }
        let pool = named_op!(cr, linalg_hand::PoolingNhwcMax, &[padded, window], filled, &rt, &stride, &[1, 1], true);
        let p = Self::yaml_named(cr, pool, Named::MaxS, Layout::Pooling, false, &stride, &[1, 1]);
        let v = cr.rw.body[p].results[0];
        let ignore = matches!(cr.rw.body[op].get("nan_mode"), Some(Attribute::Extended { ext, .. }) if ext.body.as_deref().is_some_and(|b| b.contains("IGNORE")));
        if !matches!(re, Type::Float(_)) || !ignore {
            cr.replace_values(op, &[v]);
            return true;
        }
        let maps: Vec<AffineMap> = match &Self::memoized(Layout::Pooling, false, &stride, &[1, 1]) {
            Attribute::Array(ms) => ms.iter().filter_map(|m| AffineMap::try_from(m).ok()).collect(),
            _ => Vec::new(),
        };
        let region = cr.rw.body[p].regions()[0];
        let block = cr.rw.body[region].blocks[0];
        let (old_args, max_op) = (cr.rw.body[block].args.clone(), cr.rw.body.first_op(block).expect("an op in the block"));
        let g = cr.generic(core::slice::from_ref(&rt), &[padded, window], &[filled], &maps, &[true, true, true, true, false, false], &mut |cr, a| {
            let mut m = Mapping::default();
            for (x, y) in old_args.iter().zip(a) {
                m.map(*x, *y);
            }
            let c = cr.rw.clone(max_op, &mut m);
            let nan = cr.emit(arith::CmpF { predicate: arith::CmpFPredicate::try_from((14) as i64).expect("case"), lhs: a[0], rhs: a[0], ty: cr.ty(a[0]), result: Type::int(1), ..Default::default() });
            let r = cr.rw.body[c].results[0];
            let last = *a.last().expect("an output");
            vec![cr.emit(arith::Select { condition: nan, true_value: last, false_value: r, condition_ty: cr.ty(nan), result: Self::ty(cr, r), ..Default::default() })]
        });
        let gv = cr.rw.body[g].results[0];
        cr.erase(p);
        cr.replace_values(op, &[gv]);
        true
    }

    pub fn dynamic_batch(cr: &mut Cr<'_, '_, '_>, params: &[ValueId]) -> Option<Vec<ValueId>> {
        let dynamic: Vec<Vec<i64>> = params.iter().map(|p| (Self::ty(cr, *p)).dims().unwrap_or_default()).filter(|d| d.contains(&Dim::DYNAMIC)).collect();
        if dynamic.is_empty() {
            return Some(Vec::new());
        }
        if dynamic.iter().any(|d| d[1..].contains(&Dim::DYNAMIC)) {
            return None;
        }
        Some(vec![cr.tdim(params[0], 0)])
    }

    #[convert(tosa::AvgPool2dOp, untyped)]
    fn avg_pool<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::AvgPool2dOp<'a>) -> bool {
        let b = &*cr.rw.body;
        let (input, izv, ozv, out) = (b[op].operands()[0], b[op].operands()[1], b[op].operands()[2], b[op].results[0]);
        let it = Self::ty(cr, input);
        let ie = Self::elem(&it);
        let rt = Self::ty(cr, out);
        let re = Self::elem(&rt);
        let Some(acc) = Self::acc_type(cr, op) else { return false };
        let acc_ty = Type::tensor(&rt.dims().unwrap_or_default(), acc.clone());
        let Some(dyn_dims) = Self::dynamic_batch(cr, &[input, out]) else { return false };
        let (Some(izp), Some(ozp)) = (cr.rw.body.zp_value(izv), cr.rw.body.zp_value(ozv)) else { return false };
        let (pad_a, kernel, stride) = (Self::ints(cr, op, "pad"), Self::ints(cr, op, "kernel"), Self::ints(cr, op, "stride"));
        let mut pad = vec![0, 0];
        pad.extend(&pad_a);
        pad.extend([0, 0]);
        let padded = Self::apply_pad(cr, input, &pad, Self::zero(&ie));
        let iv = cr.constant(Self::zero(&acc), acc.clone());
        let empty = cr.empty(&acc_ty.dims().unwrap_or_default(), acc.clone(), &dyn_dims);
        let fill = cr.fill(iv, empty, acc_ty.clone());
        let filled = cr.rw.body[fill].results[0];
        let window = cr.empty(&kernel, acc.clone(), &[]);
        let pool = named_op!(cr, linalg_hand::PoolingNhwcSum, &[padded, window], filled, &acc_ty, &stride, &[1, 1], true);
        let p = Self::yaml_named(cr, pool, Named::Sum, Layout::Pooling, false, &stride, &[1, 1]);
        let pool = cr.rw.body[p].results[0];
        let ih = cr.tdim(pool, 1);
        let iw = cr.tdim(pool, 2);
        let one = cr.cidx(1);
        let ih = cr.emit(arith::SubI { lhs: ih, rhs: one, result: cr.ty(ih), ..Default::default() });
        let iw = cr.emit(arith::SubI { lhs: iw, rhs: one, result: cr.ty(iw), ..Default::default() });
        let gempty = cr.empty(&rt.dims().unwrap_or_default(), re.clone(), &dyn_dims);
        let rank = rt.dims().unwrap_or_default().len() as u32;
        let id = AffineMap::identity(rank);
        let g = cr.generic(core::slice::from_ref(&rt), &[pool], &[gempty], &[id.clone(), id], &vec![true; rank as usize], &mut |cr, a| {
            let zero = cr.cidx(0);
            let pad_fn = |cr: &mut Cr<'_, '_, '_>, valid: ValueId, pos: ValueId, p: i64| -> ValueId {
                if p == 0 {
                    return valid;
                }
                let pv = cr.cidx(p);
                let dpos = cr.emit(arith::SubI { lhs: pos, rhs: pv, result: cr.ty(pos), ..Default::default() });
                let off = cr.emit(arith::MinSI { lhs: dpos, rhs: zero, result: cr.ty(dpos), ..Default::default() });
                cr.emit(arith::AddI { lhs: valid, rhs: off, result: cr.ty(valid), ..Default::default() })
            };
            let coverage = |cr: &mut Cr<'_, '_, '_>, i: usize, isize: ValueId| -> ValueId {
                let sv = cr.cidx(stride[i - 1]);
                let mut val = cr.cidx(kernel[i - 1]);
                let mut left = cr.index(i as i64);
                let mut right = cr.emit(arith::SubI { lhs: isize, rhs: left, result: cr.ty(isize), ..Default::default() });
                left = cr.emit(arith::MulI { lhs: left, rhs: sv, result: cr.ty(left), ..Default::default() });
                right = cr.emit(arith::MulI { lhs: right, rhs: sv, result: cr.ty(right), ..Default::default() });
                val = pad_fn(cr, val, left, pad[i * 2]);
                val = pad_fn(cr, val, right, pad[i * 2 + 1]);
                cr.emit(arith::MaxSI { lhs: one, rhs: val, result: cr.ty(one), ..Default::default() })
            };
            let kh = coverage(cr, 1, ih);
            let kw = coverage(cr, 2, iw);
            let m = cr.emit(arith::MulI { lhs: kh, rhs: kw, result: cr.ty(kh), ..Default::default() });
            let count = cr.emit(arith::IndexCast { input: m, in_ty: cr.ty(m), out: Type::int(32), ..Default::default() });
            let mut pv = a[0];
            if matches!(acc, Type::Float(_)) {
                let cf = cr.emit(arith::SIToFP { input: count, in_ty: cr.ty(count), out: acc.clone(), ..Default::default() });
                pv = cr.emit(arith::DivF { lhs: pv, rhs: cf, result: cr.ty(pv), ..Default::default() });
                if acc.bit_width() > re.bit_width() {
                    pv = cr.emit(arith::TruncF { input: pv, in_ty: cr.ty(pv), out: re.clone(), ..Default::default() });
                }
                return vec![pv];
            }
            if izp != 0 {
                let z = cr.constant(Attribute::integer(i128::from(izp), acc.clone()), acc.clone());
                let off = cr.emit(arith::MulI { lhs: count, rhs: z, result: acc.clone(), ..Default::default() });
                pv = cr.emit(arith::SubI { lhs: pv, rhs: off, result: acc.clone(), ..Default::default() });
            }
            let i32t = Type::int(32);
            let one32 = cr.constant(Attribute::integer(1, i32t.clone()), i32t.clone());
            let t32 = cr.constant(Attribute::integer(32, i32t.clone()), i32t.clone());
            let csub = cr.emit(arith::SubI { lhs: count, rhs: one32, result: cr.ty(count), ..Default::default() });
            let lz = cr.emit(math::CountLeadingZerosOp { operand: csub, result: i32t.clone(), ..Default::default() });
            let k = cr.emit(arith::SubI { lhs: t32, rhs: lz, result: cr.ty(t32), ..Default::default() });
            let k64 = cr.emit(arith::ExtUI { input: k, in_ty: cr.ty(k), out: Type::int(64), ..Default::default() });
            let tsp = cr.constant(Attribute::integer((1 << 30) + 1, (Type::int(64)).clone()), Type::int(64));
            let num = cr.emit(arith::ShLI { lhs: tsp, rhs: k64, result: cr.ty(tsp), ..Default::default() });
            let c64 = cr.emit(arith::ExtUI { input: count, in_ty: cr.ty(count), out: Type::int(64), ..Default::default() });
            let mult = cr.emit(arith::DivUI { lhs: num, rhs: c64, result: cr.ty(num), ..Default::default() });
            let mult = cr.emit(arith::TruncI { input: mult, in_ty: cr.ty(mult), out: i32t.clone(), ..Default::default() });
            let k8 = cr.emit(arith::TruncI { input: k, in_ty: cr.ty(k), out: Type::int(8), ..Default::default() });
            let t8 = cr.constant(Attribute::integer(30, (Type::int(8)).clone()), Type::int(8));
            let shift = cr.emit(arith::AddI { lhs: k8, rhs: t8, result: cr.ty(k8), ..Default::default() });
            let rounding = Attribute::dialect("tosa.rounding_mode", "<SINGLE_ROUND>");
            let tys = cr.rw.body.types(&[pv, mult, shift]);
            let mut scaled = cr.emit(tosa::ApplyScaleOp { value: pv.into(), multiplier: mult.into(), shift: shift.into(), rounding_mode: rounding, value_ty: tys[0].clone(), multiplier_ty: tys[1].clone(), shift_ty: tys[2].clone(), output: i32t.clone(), ..Default::default() });
            if ozp != 0 {
                let st = Self::ty(cr, scaled);
                let z = cr.constant(Attribute::integer(i128::from(ozp), st.clone()), st);
                scaled = cr.emit(arith::AddI { lhs: scaled, rhs: z, result: cr.ty(scaled), ..Default::default() });
            }
            let w = re.bit_width().unwrap_or(32);
            let mn = cr.constant(Attribute::integer(-(1i128 << (w - 1)), acc.clone()), acc.clone());
            let mx = cr.constant(Attribute::integer((1i128 << (w - 1)) - 1, acc.clone()), acc.clone());
            let lo = cr.emit(arith::MaxSI { lhs: mn, rhs: scaled, result: cr.ty(mn), ..Default::default() });
            let mut c = cr.emit(arith::MinSI { lhs: mx, rhs: lo, result: cr.ty(mx), ..Default::default() });
            if re != Self::ty(cr, c) {
                c = cr.emit(arith::TruncI { input: c, in_ty: cr.ty(c), out: re.clone(), ..Default::default() });
            }
            vec![c]
        });
        let gv = cr.rw.body[g].results[0];
        cr.replace_values(op, &[gv]);
        true
    }

    #[convert(tosa::TransposeOp, untyped)]
    fn transpose<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::TransposeOp<'a>) -> bool {
        let input = cr.rw.body[op].operands()[0];
        let Some(perms) = cr.rw.body[op].get("perms").as_ref().and_then(Attribute::dense_values) else { return false };
        let sizes = cr.mixed_sizes(input);
        let permuted: Vec<Ofr> = perms.iter().map(|p| sizes[*p as usize]).collect();
        let e = Self::elem(&Self::ty(cr, input));
        let init = cr.empty_mixed(&permuted, e);
        let it = Self::ty(cr, init);
        let region = cr.rw.new_region();
        let tr = linalg_hand::Transpose { input, init, permutation: Attribute::dense_i64(&perms), region, input_ty: cr.ty(input), init_ty: it.clone(), result: vec![it], ..Default::default() };
        let t = cr.named(alloc::boxed::Box::new(tr), Named::Copy, RegionLocs::Operands);
        let v = cr.rw.body[t].results[0];
        cr.replace_values(op, &[v]);
        true
    }
}

trait WithTy<'a> {
    fn with_ty(self, ty: &Type<'a>) -> Self;
}

impl<'a> WithTy<'a> for Attribute<'a> {
    fn with_ty(self, ty: &Type<'a>) -> Self {
        match self {
            Attribute::Int { lit, .. } => Attribute::Int { lit, ty: Some(ty.clone()) },
            a => a,
        }
    }
}

// ---- moved here as it was from crates/mlirpass/src/legacy/passes/tosa/tosa_to_linalg_named.rs, to port onto SSA<O> ----

use crate::{TosaToLinalgNamed, TosaToTensor};
use mlirformat::Error;
use crate::pass;
use crate::{Action, Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mode, OpId, Run};

#[pass("tosa-to-linalg-named", on = "func.func")]
pub struct TosaToLinalgNamedPass {
    #[opt("prefer-conv2d-kernel-layout-hwcf")]
    hwcf: bool,
}

impl Run for TosaToLinalgNamedPass {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let tc = TosaToTensor::converter();
        let mut patterns = ConversionPatterns::default();
        let i = patterns.converter(&tc);
        TosaToLinalgNamed::populate(&mut patterns, i, self.hwcf);
        let mut target = ConversionTarget::default();
        target.legal_dialect("linalg").legal_dialect("tosa").legal_dialect("tensor").legal_dialect("scf");
        for o in [crate::op_key!(mlirformat::tosa::Conv2DOp), crate::op_key!(mlirformat::tosa::Conv3DOp), crate::op_key!(mlirformat::tosa::DepthwiseConv2DOp), crate::op_key!(mlirformat::tosa::MaxPool2dOp), crate::op_key!(mlirformat::tosa::AvgPool2dOp), crate::op_key!(mlirformat::tosa::MatMulOp), crate::op_key!(mlirformat::tosa::TransposeOp)] {
            target.illegal_op(o);
        }
        target.unknown(Action::Legal);
        Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Full)
    }
}
