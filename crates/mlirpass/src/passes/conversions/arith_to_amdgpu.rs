//! `ArithToAmdgpu`：arith 的浮点扩展 / 截断换成 AMD GPU 的打包转换指令（MLIR 的 `-convert-arith-to-amdgpu`，
//! `ArithToAMDGPU.cpp`）。
//!
//! 规则（都在贪心驱动里跑，同 MLIR 的 `applyPatternsGreedily`：折叠、删死代码、常量上提照做）：
//! - `arith.extf`：源是芯片支持的 fp8（gfx942 的 FNUZ 两种；gfx950 / gfx12+ 的 OCP 两种）→ `amdgpu.ext_packed_fp8`，
//!   向量按 4 个一组切、每组两两转换，再 `arith.extf` / `arith.truncf` 到目标宽度；
//! - `arith.truncf`：目标是支持的 fp8 → `amdgpu.packed_trunc_2xfp8`（`saturate-fp8-truncf` 时先夹到目标范围）；
//! - `arith.truncf` f32 → f16（`allow-packed-f16-round-to-zero` 时）→ `rocdl.cvt.pkrtz`；
//! - `arith.scaling_extf` / `arith.scaling_truncf`（只 gfx950）→ `amdgpu.scaled_ext_packed` / `packed_scaled_trunc`，
//!   按缩放因子的原始形状（看穿 `vector.broadcast` / `shape_cast`）分块。

use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, FloatKind, OpId, ShapedKind, Signedness, Ty, TypeData, ValueId};
use mlirformat::{ApFloat, Const, Scalar};
use mlirformat::dialects::{amdgpu, arith, llvm, rocdl, vector};
use StaticSingleAssignment;

use crate::{Canonicalize, Chipset, Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

const GFX942: Chipset = Chipset::new(9, 4, 2);
const GFX950: Chipset = Chipset::new(9, 5, 0);

/// convert-arith-to-amdgpu
pub struct ArithToAmdgpu {
    driver: Canonicalize,
}

impl ArithToAmdgpu {
    /// `saturate`：`saturate-fp8-truncf`；`f16_rtz`：`allow-packed-f16-round-to-zero`
    pub fn new(chipset: Chipset, saturate: bool, f16_rtz: bool) -> Self {
        let mut rules = RuleTable::new();
        if chipset == GFX942 || ocp_fp8(chipset) {
            rules.add(ExtFp8 { chipset }).add(TruncFp8 { chipset, saturate });
        }
        if f16_rtz {
            rules.add(TruncF16);
        }
        if chipset == GFX950 {
            rules.add(ScalingExt).add(ScalingTrunc);
        }
        let mut driver = Canonicalize::new().top_down(false);
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl Pass for ArithToAmdgpu {
    fn name(&self) -> &str {
        "convert-arith-to-amdgpu"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

/// 芯片有 OCP fp8 转换（MLIR `hasOcpFp8`）
fn ocp_fp8(c: Chipset) -> bool {
    (c.major == 9 && c.minor >= 5) || c.major >= 12
}

/// 芯片能直接转换的 fp8（MLIR `isSupportedF8`）
fn supported_f8(t: Ty, c: Chipset) -> bool {
    match t {
        TypeData::Float(k) if c == GFX942 => matches!(k, FloatKind::F8E4M3FNUZ | FloatKind::F8E5M2FNUZ),
        TypeData::Float(k) if ocp_fp8(c) => matches!(k, FloatKind::F8E4M3FN | FloatKind::F8E5M2),
        _ => false,
    }
}

const F32: Ty = Ty::F32;
const I32: Ty = TypeData::Integer { signedness: Signedness::Signless, width: 32 };

/// 一维向量类型 `vector<n x elem>`
fn vec1(n: i64, elem: Ty) -> Ty {
    Type::vector(&[n], &[], elem.clone())
}

/// 向量类型的形状；不是向量时 `None`
fn vector_dims(t: Ty) -> Option<Vec<i64>> {
    t.shaped().filter(|s| s.kind == ShapedKind::Vector)?;
    t.dims()
}

fn scalable(t: Ty) -> bool {
    t.shape().is_some_and(|d| d.iter().any(|d| matches!(d, mlircontext::Dim::Scalable(_))))
}

fn is_tensor(t: Ty) -> bool {
    t.shaped().is_some_and(|s| s.kind == ShapedKind::Tensor)
}

fn width(t: Ty) -> u32 {
    t.bit_width().unwrap_or(32)
}

/// 全零常量：`ty` 是向量时是 splat
fn zero(rw: &mut Rewriter<'_, '_>, ty: Ty, before: OpId) -> ValueId {
    let z = Scalar::zero(ty.element_type()).expect("浮点类型");
    constant(rw, z, ty, before)
}

/// 标量或 splat 常量（MLIR `createScalarOrSplatConstant`）
fn constant(rw: &mut Rewriter<'_, '_>, v: Scalar, ty: Ty, before: OpId) -> ValueId {
    let value = if ty.shaped().is_some() { Attribute::from(Const::splat(v, ty.clone())) } else { v.into_attr(ty.clone()) };
    rw.create_value(&arith::Constant { value, result: rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() }, before)
}

fn extract(rw: &mut Rewriter<'_, '_>, v: ValueId, pos: &[i64], result: Ty, before: OpId) -> ValueId {
    rw.create_value(&vector::ExtractOp { source: v, static_position: Attribute::dense_i64(pos), result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, before)
}

fn insert(rw: &mut Rewriter<'_, '_>, v: ValueId, dest: ValueId, pos: &[i64], result: Ty, before: OpId) -> ValueId {
    rw.create_value(&vector::InsertOp { value_to_store: v, dest, static_position: Attribute::dense_i64(pos), result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, before)
}

fn shape_cast(rw: &mut Rewriter<'_, '_>, v: ValueId, result: Ty, before: OpId) -> ValueId {
    rw.create_value(&vector::ShapeCastOp { source: v, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, before)
}

/// `vector.extract_strided_slice`，步长全 1
fn slice(rw: &mut Rewriter<'_, '_>, v: ValueId, offsets: &[i64], sizes: &[i64], elem: Ty, before: OpId) -> ValueId {
    let strides = vec![1; offsets.len()];
    let result = Type::vector(sizes, &[], elem.clone());
    let op = vector::ExtractStridedSliceOp { source: v, offsets: Attribute::int_array(offsets), sizes: Attribute::int_array(sizes), strides: Attribute::int_array(&strides), result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() };
    rw.create_value(&op, before)
}

/// `vector.insert_strided_slice`，步长全 1
fn insert_slice(rw: &mut Rewriter<'_, '_>, v: ValueId, dest: ValueId, offsets: &[i64], before: OpId) -> ValueId {
    let strides = vec![1; offsets.len()];
    let result_id = rw.ssa().value(dest).ty();
    let op = vector::InsertStridedSliceOp { value_to_store: v, dest, offsets: Attribute::int_array(offsets), strides: Attribute::int_array(&strides), result: result_id, ..Default::default() };
    rw.create_value(&op, before)
}

fn ty(rw: &Rewriter<'_, '_>, v: ValueId) -> Ty {
    rw.ssa().value(v).ty().clone().into_static()
}

/// f32 值换成 `des`（元素宽度小于 32 就截断、大于就扩展；MLIR `castF32To`）
fn cast_f32_to(rw: &mut Rewriter<'_, '_>, des: Ty, v: ValueId, before: OpId) -> ValueId {
    match width(des.element_type()) {
        32 => v,
        w if w < 32 => rw.create_value(&arith::TruncF { input: v, out: rw.ssa().cfg().interners().legacy_ty(&des), ..Default::default() }, before),
        _ => rw.create_value(&arith::ExtF { input: v, out: rw.ssa().cfg().interners().legacy_ty(&des), ..Default::default() }, before),
    }
}

/// 标量浮点换成 f32（MLIR `castToF32`）
fn cast_to_f32(rw: &mut Rewriter<'_, '_>, v: ValueId, before: OpId) -> ValueId {
    match width(&ty(rw, v)) {
        32 => v,
        w if w < 32 => rw.create_value(&arith::ExtF { input: v, out: rw.ssa().cfg().interners().legacy_ty(&F32), ..Default::default() }, before),
        _ => rw.create_value(&arith::TruncF { input: v, out: rw.ssa().cfg().interners().legacy_ty(&F32), ..Default::default() }, before),
    }
}

/// `arith.extf` fp8 → 更宽的浮点
struct ExtFp8 {
    chipset: Chipset,
}

impl<'a> Rule<'a> for ExtFp8 {
    type Root = arith::ExtF;

    fn rewrite(&self, r: &arith::ExtF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let in_ty = ty(rw, r.input);
        let in_dims = vector_dims(&in_ty);
        if in_dims.is_some() && scalable(&in_ty) {
            return false;
        }
        let in_elem = in_ty.element_type().clone();
        if !supported_f8(&in_elem, self.chipset) {
            return false;
        }
        let out_ty = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        let out_elem = out_ty.element_type().clone();
        let Some(in_dims) = in_dims else {
            let res_ty = rw.ssa().cfg().interners().legacy_ty(&F32);
            let f = rw.create_value(&amdgpu::ExtPackedFp8Op { source: r.input, index: Attribute::integer(0, I32), res: res_ty, ..Default::default() }, op);
            let v = cast_f32_to(rw, &out_elem, f, op);
            rw.replace(op, &[v]);
            return true;
        };
        let n: i64 = in_dims.iter().product();
        if in_dims.is_empty() {
            let splat = zero(rw, &out_ty, op);
            let s = extract(rw, r.input, &[], in_elem, op);
            let elem = rw.ssa().cfg().interners().legacy_ty(&out_elem);
            let e = rw.create_value(&arith::ExtF { input: s, out: elem, ..Default::default() }, op);
            let v = insert(rw, e, splat, &[], out_ty.clone(), op);
            rw.replace(op, &[v]);
            return true;
        }
        let flat = vec1(n, &out_elem);
        let mut result = zero(rw, &flat, op);
        let mut input = r.input;
        if in_dims.len() > 1 {
            input = shape_cast(rw, input, vec1(n, &in_elem), op);
        }
        let pair = vec1(2, &F32);
        for i in (0..n).step_by(4) {
            let elems = n.min(i + 4) - i;
            let part = slice(rw, input, &[i], &[elems], &in_elem, op);
            for j in (0..elems).step_by(2) {
                if i + j + 1 < n {
                    let res_ty = rw.ssa().cfg().interners().legacy_ty(&pair);
                    let fs = rw.create_value(&amdgpu::ExtPackedFp8Op { source: part, index: Attribute::integer((j / 2) as i128, I32), res: res_ty, ..Default::default() }, op);
                    let v = cast_f32_to(rw, &vec1(2, &out_elem), fs, op);
                    result = insert_slice(rw, v, result, &[i + j], op);
                } else {
                    let res_ty = rw.ssa().cfg().interners().legacy_ty(&F32);
                    let f = rw.create_value(&amdgpu::ExtPackedFp8Op { source: part, index: Attribute::integer((j / 2 * 2) as i128, I32), res: res_ty, ..Default::default() }, op);
                    let v = cast_f32_to(rw, &out_elem, f, op);
                    result = insert(rw, v, result, &[i + j], flat.clone(), op);
                }
            }
        }
        if in_dims.len() > 1 {
            result = shape_cast(rw, result, out_ty.clone(), op);
        }
        rw.replace(op, &[result]);
        true
    }
}

/// 有限值夹到 `out_elem` 的最大最小值之间（非有限值原样）：防止转换把越界值变成 NaN（MLIR `clampInput`）
fn clamp(rw: &mut Rewriter<'_, '_>, out_elem: Ty, source: ValueId, before: OpId) -> ValueId {
    let src_ty = ty(rw, source);
    let (TypeData::Float(src), TypeData::Float(dst)) = (src_ty.element_type().clone(), out_elem) else { return source };
    let conv = |x: f64| Scalar::Float(ApFloat::from_f64(src, x).expect("源类型能表示"));
    let min = conv(ApFloat::largest(*dst, true).to_f64());
    let max = conv(ApFloat::largest(*dst, false).to_f64());
    let min = constant(rw, min, &src_ty, before);
    let max = constant(rw, max, &src_ty, before);
    let inf = constant(rw, conv(f64::INFINITY), &src_ty, before);
    let neg_inf = constant(rw, conv(f64::NEG_INFINITY), &src_ty, before);
    let i1 = src_ty.i1_like();
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&i1);
    let cmp = |rw: &mut Rewriter<'_, '_>, predicate, rhs| rw.create_value(&arith::CmpF { predicate, lhs: source, rhs, result: result_ty, ..Default::default() }, before);
    let is_inf = cmp(rw, arith::CmpFPredicate::oeq, inf);
    let is_neg_inf = cmp(rw, arith::CmpFPredicate::oeq, neg_inf);
    let is_nan = cmp(rw, arith::CmpFPredicate::uno, source);
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&i1);
    let any = rw.create_value(&arith::OrI { lhs: is_inf, rhs: is_neg_inf, result: result_ty, ..Default::default() }, before);
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&i1);
    let non_finite = rw.create_value(&arith::OrI { lhs: any, rhs: is_nan, result: result_ty, ..Default::default() }, before);
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&src_ty);
    let below = rw.create_value(&arith::MaximumF { lhs: source, rhs: min, result: result_ty, ..Default::default() }, before);
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&src_ty);
    let clamped = rw.create_value(&arith::MinimumF { lhs: below, rhs: max, result: result_ty, ..Default::default() }, before);
    rw.create_value(&arith::Select { condition: non_finite, true_value: source, false_value: clamped, result: rw.ssa().cfg().interners().legacy_ty(&src_ty), ..Default::default() }, before)
}

/// `arith.truncf` → fp8
struct TruncFp8 {
    chipset: Chipset,
    saturate: bool,
}

impl<'a> Rule<'a> for TruncFp8 {
    type Root = arith::TruncF;

    fn rewrite(&self, r: &arith::TruncF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if r.roundingmode.is_some() {
            return false;
        }
        let out_ty = r.out.clone();
        let out_dims = vector_dims(rw.ssa().cfg().interners().legacy_type(out_ty));
        if out_dims.is_some() && scalable(rw.ssa().cfg().interners().legacy_type(out_ty)) {
            return false;
        }
        let in_ty = ty(rw, r.input);
        if matches!(in_ty.element_type(), TypeData::Float(_)) && width(in_ty.element_type()) <= 8 && self.saturate {
            return false;
        }
        let out_elem = rw.ssa().cfg().interners().legacy_type(out_ty).element_type().clone();
        if !supported_f8(&out_elem, self.chipset) {
            return false;
        }
        let mut input = r.input;
        if self.saturate {
            input = clamp(rw, &out_elem, input, op);
        }
        let packed = vec1(4, &out_elem);
        let in_dims = vector_dims(&in_ty);
        let Some(in_dims) = in_dims else {
            let f = cast_to_f32(rw, input, op);
            let res_ty = rw.ssa().cfg().interners().legacy_ty(&packed);
            let t = rw.create_value(&amdgpu::PackedTrunc2xFp8Op { source_a: f, word_index: Attribute::integer(0, I32), res: res_ty, ..Default::default() }, op);
            let v = extract(rw, t, &[0], out_elem, op);
            rw.replace(op, &[v]);
            return true;
        };
        let Some(out_dims) = out_dims else { return false };
        // 0 维向量：MLIR 在这里插回标量 0（结果类型不对），不照搬
        if out_dims.is_empty() {
            return false;
        }
        let n: i64 = out_dims.iter().product();
        let in_elem = in_ty.element_type().clone();
        let mut result = zero(rw, &vec1(n, &out_elem), op);
        if in_dims.len() > 1 {
            input = shape_cast(rw, input, vec1(n, &in_elem), op);
        }
        for i in (0..n).step_by(4) {
            let elems = n.min(i + 4) - i;
            let mut this: Option<ValueId> = None;
            for j in (0..elems).step_by(2) {
                let a = extract(rw, input, &[i + j], in_elem.clone(), op);
                let a = cast_to_f32(rw, a, op);
                let b = if j + 1 < elems {
                    let b = extract(rw, input, &[i + j + 1], in_elem.clone(), op);
                    Some(cast_to_f32(rw, b, op))
                } else {
                    None
                };
                let t = amdgpu::PackedTrunc2xFp8Op { source_a: a, source_b: b, word_index: Attribute::integer((j / 2) as i128, I32), existing: this, res: rw.ssa().cfg().interners().legacy_ty(&packed), ..Default::default() };
                this = Some(rw.create_value(&t, op));
            }
            let mut this = this.expect("至少一个元素");
            if elems < 4 {
                this = slice(rw, this, &[0], &[elems], &out_elem, op);
            }
            result = insert_slice(rw, this, result, &[i], op);
        }
        if out_dims.len() != 1 {
            result = shape_cast(rw, result, rw.ssa().cfg().interners().legacy_type(out_ty).clone(), op);
        }
        rw.replace(op, &[result]);
        true
    }
}

/// `arith.truncf` f32 → f16 用向零舍入的打包转换
struct TruncF16;

impl<'a> Rule<'a> for TruncF16 {
    type Root = arith::TruncF;

    fn rewrite(&self, r: &arith::TruncF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let out_ty = rw.ssa().cfg().interners().legacy_type(r.out).clone();
        let out_dims = vector_dims(&out_ty);
        if out_dims.is_some() && scalable(&out_ty) {
            return false;
        }
        let in_ty = ty(rw, r.input);
        if !(matches!(out_ty.element_type(), Ty::F16) && matches!(in_ty.element_type(), Ty::F32)) {
            return false;
        }
        let out_elem = out_ty.element_type().clone();
        let pair = vec1(2, &out_elem);
        let h_res = rw.ssa().cfg().interners().legacy_ty(&F32);
        let poison = |rw: &mut Rewriter<'_, '_>| rw.create_value(&llvm::PoisonOp { res: h_res, ..Default::default() }, op);
        let Some(in_dims) = vector_dims(&in_ty) else {
            let b = poison(rw);
            let h_res = rw.ssa().cfg().interners().legacy_ty(&pair);
            let t = rw.create_value(&rocdl::CvtPkRtzOp { src_a: r.input, src_b: b, res: h_res, ..Default::default() }, op);
            let v = extract(rw, t, &[0], out_elem, op);
            rw.replace(op, &[v]);
            return true;
        };
        let Some(out_dims) = out_dims else { return false };
        let n: i64 = out_dims.iter().product();
        let mut result = zero(rw, &out_ty, op);
        let mut input = r.input;
        if in_dims.len() > 1 {
            input = shape_cast(rw, input, vec1(n, &F32), op);
        }
        for i in (0..n).step_by(2) {
            let elems = n.min(i + 2) - i;
            let a = extract(rw, input, &[i], F32, op);
            let b = if elems == 2 { extract(rw, input, &[i + 1], F32, op) } else { poison(rw) };
            let h_res = rw.ssa().cfg().interners().legacy_ty(&pair);
            let t = rw.create_value(&rocdl::CvtPkRtzOp { src_a: a, src_b: b, res: h_res, ..Default::default() }, op);
            let t = slice(rw, t, &[0], &[elems], &out_elem, op);
            result = insert_slice(rw, t, result, &[i], op);
        }
        if in_dims.len() > 1 && out_dims.len() != 1 {
            result = shape_cast(rw, result, out_ty, op);
        }
        rw.replace(op, &[result]);
        true
    }
}

/// 缩放因子的原始值：看穿 `vector.shape_cast`，穿过一层 `vector.broadcast` 停（MLIR `getOriginalVectorValue`）
fn original_vector(rw: &Rewriter<'_, '_>, mut v: ValueId) -> ValueId {
    let ssa = rw.ssa();
    while let Some(d) = ssa.value(v).defining_op() {
        if let Some(c) = ssa.op(d).get::<vector::ShapeCastOp>() {
            v = c.source;
        } else {
            if let Some(b) = ssa.op(d).get::<vector::BroadcastOp>() {
                v = b.source;
            }
            break;
        }
    }
    v
}

/// 缩放 op 共用的准备：缩放因子换成 f32，按缩放因子的原始形状求分块大小
struct Blocks {
    scale: ValueId,
    in_dims: Vec<i64>,
    ratio: Vec<i64>,
}

/// 缩放因子换成 f32；返回换过的缩放因子
fn scale_to_f32(rw: &mut Rewriter<'_, '_>, scale: ValueId, op: OpId) -> ValueId {
    let sty = ty(rw, scale);
    let f32_ty = sty.with_element(F32);
    match width(sty.element_type()) {
        w if w < 32 => rw.create_value(&arith::ExtF { input: scale, out: rw.ssa().cfg().interners().legacy_ty(&f32_ty), ..Default::default() }, op),
        w if w > 32 => rw.create_value(&arith::TruncF { input: scale, out: rw.ssa().cfg().interners().legacy_ty(&f32_ty), ..Default::default() }, op),
        _ => scale,
    }
}

fn blocks(rw: &Rewriter<'_, '_>, input: ValueId, orig_scale: ValueId, scale: ValueId) -> Blocks {
    let in_dims = vector_dims(&ty(rw, input)).unwrap_or_default();
    let orig = original_vector(rw, orig_scale);
    let mut sshape = vector_dims(&ty(rw, orig)).unwrap_or_default();
    while sshape.len() < in_dims.len() {
        sshape.push(1);
    }
    // MLIR `computeShapeRatio`：逐维整除；不整除就按 1 分块
    let ratio = if sshape.len() == in_dims.len() && in_dims.iter().zip(&sshape).all(|(a, b)| *b != 0 && a % b == 0) {
        in_dims.iter().zip(&sshape).map(|(a, b)| a / b).collect()
    } else {
        vec![1; in_dims.len()]
    };
    Blocks { scale, in_dims, ratio }
}

impl Blocks {
    /// 按 `ratio` 铺满 `in_dims` 的各块起点，行优先（MLIR `StaticTileOffsetRange`）
    fn offsets(&self) -> Vec<Vec<i64>> {
        let mut out = vec![Vec::new()];
        for (d, r) in self.in_dims.iter().zip(&self.ratio) {
            out = out.into_iter().flat_map(|p| (0..*d).step_by(*r as usize).map(move |k| [p.as_slice(), &[k]].concat())).collect();
        }
        out
    }
}

/// `arith.scaling_extf`
struct ScalingExt;

impl<'a> Rule<'a> for ScalingExt {
    type Root = arith::ScalingExtF;

    fn rewrite(&self, r: &arith::ScalingExtF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (in_ty, s_ty, out_ty) = (ty(rw, r.input), ty(rw, r.scale), r.out.clone());
        let out_vec = vector_dims(rw.ssa().cfg().interners().legacy_type(out_ty)).is_some();
        if (out_vec && scalable(rw.ssa().cfg().interners().legacy_type(out_ty))) || is_tensor(rw.ssa().cfg().interners().legacy_type(out_ty)) || is_tensor(&in_ty) || is_tensor(&s_ty) {
            return false;
        }
        let in_elem = in_ty.element_type().clone();
        let out_elem = rw.ssa().cfg().interners().legacy_type(out_ty).element_type().clone();
        let in_width = i64::from(32 / width(&in_elem));
        let scale = scale_to_f32(rw, r.scale, op);
        let pair = vec1(2, &out_elem);
        if !out_vec {
            let vector_ty = rw.ssa().cfg().interners().legacy_ty(&vec1(1, &in_elem));
            let cast = rw.create_value(&vector::BroadcastOp { source: r.input, vector: vector_ty, ..Default::default() }, op);
            let res_ty = rw.ssa().cfg().interners().legacy_ty(&pair);
            let e = rw.create_value(&amdgpu::ScaledExtPackedOp { source: cast, scale, index: Attribute::integer(0, I32), res: res_ty, ..Default::default() }, op);
            let v = extract(rw, e, &[0], out_elem, op);
            rw.replace(op, &[v]);
            return true;
        }
        let b = blocks(rw, r.input, r.scale, scale);
        let size: i64 = b.ratio.iter().product();
        let h2 = rw.ssa().cfg().interners().legacy_type(out_ty).clone();
        let mut result = zero(rw, &h2, op);
        for offsets in b.offsets() {
            let block = slice(rw, r.input, &offsets, &b.ratio, &in_elem, op);
            let flat = shape_cast(rw, block, vec1(size, &in_elem), op);
            let uniform = extract(rw, b.scale, &offsets, F32, op);
            let mut block_res = zero(rw, &vec1(size, &out_elem), op);
            let mut i = 0;
            while i < size {
                let w = in_width.min(size - i);
                let part = slice(rw, flat, &[i], &[w], &in_elem, op);
                let mut j = 0;
                while j < w {
                    let ow = 2.min(w - j);
                    let res_ty = rw.ssa().cfg().interners().legacy_ty(&pair);
                    let mut e = rw.create_value(&amdgpu::ScaledExtPackedOp { source: part, scale: uniform, index: Attribute::integer((j / 2) as i128, I32), res: res_ty, ..Default::default() }, op);
                    if ow < 2 {
                        e = slice(rw, e, &[0], &[ow], &out_elem, op);
                    }
                    block_res = insert_slice(rw, e, block_res, &[i + j], op);
                    j += ow;
                }
                i += w;
            }
            let cast = shape_cast(rw, block_res, Type::vector(&b.ratio, &[], out_elem.clone()), op);
            result = insert_slice(rw, cast, result, &offsets, op);
        }
        rw.replace(op, &[result]);
        true
    }
}

/// `arith.scaling_truncf`
struct ScalingTrunc;

impl<'a> Rule<'a> for ScalingTrunc {
    type Root = arith::ScalingTruncF;

    fn rewrite(&self, r: &arith::ScalingTruncF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (in_ty, s_ty, out_ty) = (ty(rw, r.input), ty(rw, r.scale), r.out.clone());
        let out_vec = vector_dims(rw.ssa().cfg().interners().legacy_type(out_ty)).is_some();
        if (out_vec && scalable(rw.ssa().cfg().interners().legacy_type(out_ty))) || is_tensor(rw.ssa().cfg().interners().legacy_type(out_ty)) || is_tensor(&in_ty) || is_tensor(&s_ty) {
            return false;
        }
        let in_elem = in_ty.element_type().clone();
        let out_elem = rw.ssa().cfg().interners().legacy_type(out_ty).element_type().clone();
        let scale = scale_to_f32(rw, r.scale, op);
        let zero_s = zero(rw, &out_elem, op);
        let out_width = i64::from(32 / width(&out_elem));
        let packed = vec1(out_width, &out_elem);
        if !out_vec {
            let vector_ty = rw.ssa().cfg().interners().legacy_ty(&vec1(1, &in_elem));
            let cast = rw.create_value(&vector::BroadcastOp { source: r.input, vector: vector_ty, ..Default::default() }, op);
            let res_ty = rw.ssa().cfg().interners().legacy_ty(&packed);
            let t = rw.create_value(&amdgpu::PackedScaledTruncOp { source: cast, scale, index: Attribute::integer(0, I32), res: res_ty, ..Default::default() }, op);
            let v = extract(rw, t, &[0], out_elem, op);
            rw.replace(op, &[v]);
            return true;
        }
        let b = blocks(rw, r.input, r.scale, scale);
        let size: i64 = b.ratio.iter().product();
        let h1 = rw.ssa().cfg().interners().legacy_type(out_ty).clone();
        let mut result = zero(rw, &h1, op);
        for offsets in b.offsets() {
            let block = slice(rw, r.input, &offsets, &b.ratio, &in_elem, op);
            let flat = shape_cast(rw, block, vec1(size, &in_elem), op);
            let uniform = extract(rw, b.scale, &offsets, F32, op);
            let mut block_res = zero(rw, &vec1(size, &out_elem), op);
            let mut i = 0;
            while i < size {
                let ow = out_width.min(size - i);
                let mut t = if ow <= 2 {
                    let part = slice(rw, flat, &[i], &[ow], &in_elem, op);
                    rw.create_value(&amdgpu::PackedScaledTruncOp { source: part, scale: uniform, index: Attribute::integer(0, I32), res: rw.ssa().cfg().interners().legacy_ty(&packed), ..Default::default() }, op)
                } else {
                    let vector_ty = rw.ssa().cfg().interners().legacy_ty(&packed);
                    let mut t = rw.create_value(&vector::BroadcastOp { source: zero_s, vector: vector_ty, ..Default::default() }, op);
                    let mut j = 0;
                    while j < ow {
                        let iw = 2.min(ow - j);
                        let part = slice(rw, flat, &[i + j], &[iw], &in_elem, op);
                        let st = amdgpu::PackedScaledTruncOp { source: part, scale: uniform, index: Attribute::integer((j / 2) as i128, I32), existing: Some(t), res: rw.ssa().cfg().interners().legacy_ty(&packed), ..Default::default() };
                        t = rw.create_value(&st, op);
                        j += 2;
                    }
                    t
                };
                if ow != out_width {
                    t = slice(rw, t, &[0], &[ow], &out_elem, op);
                }
                block_res = insert_slice(rw, t, block_res, &[i], op);
                i += ow;
            }
            let cast = shape_cast(rw, block_res, Type::vector(&b.ratio, &[], out_elem.clone()), op);
            result = insert_slice(rw, cast, result, &offsets, op);
        }
        rw.replace(op, &[result]);
        true
    }
}
