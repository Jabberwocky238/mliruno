//! `convert-vector-to-llvm` 的第一阶段：vector → vector 的逐步降级（MLIR `ConvertVectorToLLVMPass::runOnOperation`
//! 里 `applyPatternsGreedily` 那一段的规则，登记顺序同上游）。
//!
//! - vector 的向量到向量规范化（`populateVectorToVectorCanonicalizationPatterns`）
//! - `bitcast` 展开到一维（`UnrollBitCastOp`）；向量来源的 `broadcast` 逐维展开（`BroadcastOpLowering`）
//! - `outerproduct` → `broadcast` + `fma` / 乘法与合并（`OuterProductOpLowering`，含 `vector.mask` 包着的）
//! - n 维 `create_mask` / `constant_mask` 展开（`CreateMaskOpLowering`、`ConstantMaskOpLowering`）
//! - 固定长度的 `shape_cast` → `extract` / `insert`（及 strided slice）（`ShapeCastOpRewritePattern`）
//! - n 维 `interleave` / `deinterleave` 展开到一维（`UnrollInterleaveOp`、`UnrollDeinterleaveOp`）
//! - `transpose` 逐元素（`Transpose2DWithUnitDimToShapeCast`、`TransposeOpLowering`）
//! - 不超过一维的 `transfer_read` / `transfer_write` → `load` / `store`（`TransferReadToVectorLoadLowering` 等）
//! - 一维 `create_mask` → 比较；越界的 transfer 补遮罩；`select` 两个 i1 常量（`populateVectorMaskMaterializationPatterns`）
//! - `insert_strided_slice` / `extract_strided_slice` 拆解（`populateVectorInsertExtractStridedSliceTransforms`）
//! - n 维 `fma`、`gather`、`from_elements`、`to_elements` 逐行展开
//!
//! 未做：`contract` 的降级、可伸缩的 `shape_cast`。

use mlircontext::At;
use crate::consts::IrBuild;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, Op, OpId, Ty, TypeData, ValueId};
use mlirformat::{AffineExpr, AffineMap, ApInt, Const, Shaped, Scalar};
use mlirformat::dialects::{arith, llvm, memref, ub, vector};

use super::LlvmTypes;
use super::memref_to_llvm::Layout;
use crate::behaviors::{vector_combine, vector_masking as masking};
use crate::{Rewriter, Rule, RuleTable};

/// 第一阶段的规则表；`force32` 即 `force-32bit-vector-indices`
pub(super) fn prelowering(force32: bool, llvm_intr: LlvmIntr) -> RuleTable {
    let mut t = RuleTable::new();
    if llvm_intr.contract {
        t.add(ContractToMatrixMultiply);
    }
    if llvm_intr.transpose {
        t.add(TransposeToMatrixTranspose);
    }
    t.vector_to_vector();
    t.add(UnrollBitCast).add(BroadcastLowering).add(OuterProductLowering);
    t.add(CreateMaskLowering).add(ConstantMaskLowering);
    t.add(ShapeCastLowering);
    t.add(UnrollInterleave).add(UnrollDeinterleave);
    t.add(TransposeUnitDimToShapeCast).add(TransposeLowering);
    t.add(TransferReadToLoad(Some(1))).add(TransferWriteToStore(Some(1)));
    t.add(CreateMaskToCompare(force32)).add(MaterializeReadMask).add(MaterializeWriteMask).add(FoldI1Select);
    t.add(DecomposeDifferentRankInsertStridedSlice).add(DecomposeNdExtractStridedSlice);
    t.add(SameRankInsertStridedSliceToShuffle).add(ExtractStridedSlice1dToShuffle).add(ExtractStridedSlice1dToChain);
    t.add(FmaNd).add(UnrollGather).add(UnrollFromElements).add(UnrollToElements);
    t
}

// ---------------------------------------------------------------- 辅助

/// 向量类型的（各维长度，各维是否可伸缩）
fn shape(ty: Ty) -> Option<(Vec<i64>, Vec<bool>)> {
    let s = Shaped::vector(ty).ok()?.shaped();
    let dims = s.shape.as_ref()?;
    Some((dims.iter().map(i64::from).collect(), dims.iter().map(|d| matches!(d, Dim::Scalable(_))).collect()))
}

fn scalable(ty: Ty) -> bool {
    shape(ty).is_some_and(|(_, s)| s.contains(&true))
}

fn elem(ty: Ty) -> Ty {
    ty.element_type().clone().into_static()
}

/// 去掉前 `n` 维的向量类型；全去掉时是元素类型（`extract` 的结果类型）
fn drop_front(ty: Ty, n: usize) -> Ty {
    let (d, s) = shape(ty).unwrap_or_default();
    if n >= d.len() {
        return elem(ty);
    }
    Type::vector(&d[n..], &s[n..], elem(ty))
}

fn product(d: &[i64]) -> i64 {
    d.iter().product()
}

/// `DenseArray` 属性的各项
fn dense(a: Attr) -> Vec<i64> {
    match a {
        AttrData::DenseArray { values, .. } => values.to_vec(),
        _ => Vec::new(),
    }
}

fn value<'a, T: Op>(rw: &mut Rewriter<'_, 'a>, t: &T, at: OpId) -> ValueId {
    let o = rw.create(t, at);
    rw.ssa().op(o).result(0)
}

fn extract(rw: &mut Rewriter<'_, '_>, source: ValueId, pos: &[i64], at: OpId) -> ValueId {
    let result = drop_front(rw.ssa().value(source).ty(), pos.len());
    value(rw, &vector::ExtractOp { source, static_position: Attribute::dense_i64(pos), result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, at)
}

fn insert(rw: &mut Rewriter<'_, '_>, v: ValueId, dest: ValueId, pos: &[i64], at: OpId) -> ValueId {
    let result = rw.ty_of(dest);
    value(rw, &vector::InsertOp { value_to_store: v, dest, static_position: Attribute::dense_i64(pos), result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, at)
}

fn poison(rw: &mut Rewriter<'_, '_>, ty: Ty, at: OpId) -> ValueId {
    value(rw, &ub::PoisonOp { result: rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() }, at)
}

fn broadcast(rw: &mut Rewriter<'_, '_>, ty: Ty, source: ValueId, at: OpId) -> ValueId {
    value(rw, &vector::BroadcastOp { source, vector: rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() }, at)
}

fn constant(rw: &mut Rewriter<'_, '_>, k: Const<'static>, at: OpId) -> ValueId {
    let result = rw.ssa().cfg().interners().legacy_ty(&k.ty);
    value(rw, &arith::Constant { value: Attribute::from(k), result, ..Default::default() }, at)
}

/// 类型为 `ty` 的零（向量为 splat）
fn zero(rw: &mut Rewriter<'_, '_>, ty: Ty, at: OpId) -> Option<ValueId> {
    let z = Scalar::zero(ty.element_type())?;
    let elements = ty.shaped().is_some();
    Some(constant(rw, Const { ty: ty.clone(), values: vec![z], elements }, at))
}

fn bool_scalar(b: bool) -> Scalar {
    Scalar::Int(ApInt::new(1, i128::from(b)))
}

/// MLIR `createUnrollIterator(ty, target)` 展开的前几维：秩不超过 `target`、或第一维就可伸缩时 `None`
fn unroll_lead(ty: Ty, target: usize) -> Option<Vec<i64>> {
    let (d, s) = shape(ty)?;
    if d.len() <= target {
        return None;
    }
    let n = d.len() - target;
    let k = s[..n].iter().position(|&x| x).unwrap_or(n);
    (k > 0).then(|| d[..k].to_vec())
}

/// `shape` 内所有位置，行优先
fn all_positions(shape: &[i64]) -> Vec<Vec<i64>> {
    let total = product(shape);
    let mut out = Vec::new();
    let mut p = vec![0; shape.len()];
    for _ in 0..total {
        out.push(p.clone());
        inplace_add(1, shape, &mut p);
    }
    out
}

/// 多维下标 `rhs` 加上 `lhs`（各维按 `base` 进位）。MLIR `inplaceAdd`
fn inplace_add(mut lhs: i64, base: &[i64], rhs: &mut [i64]) {
    for dim in (0..rhs.len()).rev() {
        let inc = rhs[dim] + lhs;
        lhs = inc / base[dim];
        rhs[dim] = inc % base[dim];
        if lhs == 0 {
            break;
        }
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

// ---------------------------------------------------------------- bitcast / broadcast

/// n 维 `bitcast` 逐个一维展开。MLIR `UnrollBitCastOp`（目标秩 1）
struct UnrollBitCast;

impl<'a> Rule<'a> for UnrollBitCast {
    type Root = vector::BitCastOp;

    fn rewrite(&self, r: &vector::BitCastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(lead) = unroll_lead(rw.ssa().cfg().interners().legacy_type(r.result), 1) else { return false };
        let sub = drop_front(rw.ssa().cfg().interners().legacy_type(r.result), lead.len());
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let mut res = poison(rw, &result, op);
        for p in all_positions(&lead) {
            let e = extract(rw, r.source, &p, op);
            let b = value(rw, &vector::BitCastOp { source: e, result: rw.ssa().cfg().interners().legacy_ty(&sub), ..Default::default() }, op);
            res = insert(rw, b, res, &p, op);
        }
        rw.replace(op, &[res]);
        true
    }
}

/// 向量来源的 `broadcast` 降一维。MLIR `BroadcastOpLowering`
pub(crate) struct BroadcastLowering;

impl<'a> Rule<'a> for BroadcastLowering {
    type Root = vector::BroadcastOp;

    fn rewrite(&self, r: &vector::BroadcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let dst = &r.vector;
        let src_ty = rw.ty_of(r.source);
        let Some((sd, _)) = shape(&src_ty) else { return false };
        let Some((dd, ds)) = shape(rw.ssa().cfg().interners().legacy_type(*dst)) else { return false };
        if product(&sd) == 1 && !scalable(&src_ty) {
            let e = extract(rw, r.source, &vec![0; sd.len()], op);
            let h17 = rw.ssa().cfg().interners().legacy_type(*dst).clone();
            let b = broadcast(rw, &h17, e, op);
            rw.replace(op, &[b]);
            return true;
        }
        if sd.len() < dd.len() {
            let res_ty = drop_front(rw.ssa().cfg().interners().legacy_type(*dst), 1);
            let b = broadcast(rw, &res_ty, r.source, op);
            let h16 = rw.ssa().cfg().interners().legacy_type(*dst).clone();
            let mut res = poison(rw, &h16, op);
            for d in 0..dd[0] {
                res = insert(rw, b, res, &[d], op);
            }
            rw.replace(op, &[res]);
            return true;
        }
        let Some(m) = (0..dd.len()).find(|&i| sd[i] != dd[i]) else {
            rw.replace(op, &[r.source]);
            return true;
        };
        if m != 0 && ds[0] {
            return false;
        }
        let res_ty = drop_front(rw.ssa().cfg().interners().legacy_type(*dst), 1);
        let h15 = rw.ssa().cfg().interners().legacy_type(*dst).clone();
        let mut res = poison(rw, &h15, op);
        if m == 0 {
            let e = extract(rw, r.source, &[0], op);
            let b = broadcast(rw, &res_ty, e, op);
            for d in 0..dd[0] {
                res = insert(rw, b, res, &[d], op);
            }
        } else {
            for d in 0..dd[0] {
                let e = extract(rw, r.source, &[d], op);
                let b = broadcast(rw, &res_ty, e, op);
                res = insert(rw, b, res, &[d], op);
            }
        }
        rw.replace(op, &[res]);
        true
    }
}

// ---------------------------------------------------------------- outerproduct

const FLOAT_KINDS: [&str; 4] = ["minnumf", "maxnumf", "minimumf", "maximumf"];
const INT_KINDS: [&str; 7] = ["and", "minui", "minsi", "maxui", "maxsi", "or", "xor"];

/// `x * y`（再与 `acc` 按 `kind` 合并；浮点 `add` 且 `acc` 是向量时用 `fma`）。MLIR `createContractArithOp`
fn contract_arith(rw: &mut Rewriter<'_, '_>, x: ValueId, y: ValueId, acc: Option<ValueId>, kind: &str, int: bool, mask: Option<ValueId>, at: OpId) -> ValueId {
    let ty = rw.ty_of(x);
    let mul = if int {
        let h = rw.ssa().cfg().interners().legacy_ty(&ty);
        value(rw, &arith::MulI { lhs: x, rhs: y, result: h, ..Default::default() }, at)
    } else {
        if let Some(a) = acc.filter(|&a| kind == "add" && shape(rw.ssa().value(a).ty()).is_some()) {
            let f = value(rw, &vector::FMAOp { lhs: x, rhs: y, acc: a, result: rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() }, at);
            let Some(m) = mask else { return f };
            let h = rw.ssa().cfg().interners().legacy_ty(&ty);
            return value(rw, &arith::Select { condition: m, true_value: f, false_value: a, result: h, ..Default::default() }, at);
        }
        let h = rw.ssa().cfg().interners().legacy_ty(&ty);
        value(rw, &arith::MulF { lhs: x, rhs: y, result: h, ..Default::default() }, at)
    };
    match acc {
        None => mul,
        Some(a) => vector_combine(rw, kind, mul, a, None, mask, at).unwrap_or(mul),
    }
}

/// `outerproduct` → 逐行 `broadcast` 与乘加（右边是标量时整个 `broadcast`）。MLIR `OuterProductOpLowering`
struct OuterProductLowering;

impl<'a> Rule<'a> for OuterProductLowering {
    type Root = vector::OuterProductOp;

    fn rewrite(&self, r: &vector::OuterProductOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res_ty = &r.result;
        let Some((rd, rs)) = shape(rw.ssa().cfg().interners().legacy_type(*res_ty)) else { return false };
        if rd.len() >= 2 && rs.iter().all(|&s| s) {
            return false;
        }
        let int = matches!(rw.ssa().cfg().interners().legacy_type(*res_ty).element_type(), TypeData::Integer { .. } | Ty::INDEX);
        let kind: String = r.kind.as_ref().and_then(|k| k.case_of("vector.kind")).map_or_else(|| String::from("add"), String::from);
        if (int && FLOAT_KINDS.contains(&kind.as_str())) || (!int && INT_KINDS.contains(&kind.as_str())) {
            return false;
        }
        let (root, mask) = match masking(rw, op) {
            Some((m, mk)) => (m, Some(mk)),
            None => (op, None),
        };
        let acc = r.acc.first().copied();
        let lhs_ty = rw.ty_of(r.lhs);
        let rhs_ty = rw.ty_of(r.rhs);
        if shape(&rhs_ty).is_none() {
            let b = broadcast(rw, &lhs_ty, r.rhs, root);
            let m = contract_arith(rw, r.lhs, b, acc, &kind, int, mask, root);
            rw.replace(root, &[m]);
            return true;
        }
        let res_t = rw.ssa().cfg().interners().legacy_type(*res_ty).clone();
        let Some(mut res) = zero(rw, &res_t, root) else { return false };
        for d in 0..rd[0] {
            let x = extract(rw, r.lhs, &[d], root);
            let a = broadcast(rw, &rhs_ty, x, root);
            let racc = acc.map(|v| extract(rw, v, &[d], root));
            let m = mask.map(|v| extract(rw, v, &[d], root));
            let v = contract_arith(rw, a, r.rhs, racc, &kind, int, m, root);
            res = insert(rw, v, res, &[d], root);
        }
        rw.replace(root, &[res]);
        true
    }
}

// ---------------------------------------------------------------- 遮罩

/// n 维 `create_mask` → 按首维逐行 `select`。MLIR `CreateMaskOpLowering`
struct CreateMaskLowering;

impl<'a> Rule<'a> for CreateMaskLowering {
    type Root = vector::CreateMaskOp;

    fn rewrite(&self, r: &vector::CreateMaskOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((d, s)) = shape(rw.ssa().cfg().interners().legacy_type(r.result)) else { return false };
        if d.len() <= 1 || s[0] {
            return false;
        }
        let idx = r.mask_dim_sizes[0];
        let low = drop_front(rw.ssa().cfg().interners().legacy_type(r.result), 1);
        let t = value(rw, &vector::CreateMaskOp { mask_dim_sizes: r.mask_dim_sizes[1..].to_vec(), result: rw.ssa().cfg().interners().legacy_ty(&low), ..Default::default() }, op);
        let Some(f) = zero(rw, &low, op) else { return false };
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(mut res) = zero(rw, &result, op) else { return false };
        for i in 0..d[0] {
            let bnd = rw.index_const(i, At::Before(op));
            let c = value(rw, &arith::CmpI { predicate: arith::CmpIPredicate::slt, lhs: bnd, rhs: idx, result: Ty::I1, ..Default::default() }, op);
            let h = rw.ssa().cfg().interners().legacy_ty(&low);
            let sel = value(rw, &arith::Select { condition: c, true_value: t, false_value: f, result: h, ..Default::default() }, op);
            res = insert(rw, sel, res, &[i], op);
        }
        rw.replace(op, &[res]);
        true
    }
}

/// `constant_mask` → 常量（0、1 维）或逐行 `insert` 低一维的 `constant_mask`。MLIR `ConstantMaskOpLowering`
struct ConstantMaskLowering;

impl<'a> Rule<'a> for ConstantMaskLowering {
    type Root = vector::ConstantMaskOp;

    fn rewrite(&self, r: &vector::ConstantMaskOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((d, s)) = shape(rw.ssa().cfg().interners().legacy_type(r.result)) else { return false };
        let sizes = dense(&r.mask_dim_sizes);
        let Some(&t) = sizes.first() else { return false };
        let ty = r.result.clone();
        if d.is_empty() {
            let v = constant(rw, Const { ty: rw.ssa().cfg().interners().legacy_type(ty).clone(), values: vec![bool_scalar(t == 1)], elements: true }, op);
            rw.replace(op, &[v]);
            return true;
        }
        if d.len() == 1 {
            let values = if t == 0 || t == d[0] { vec![bool_scalar(t != 0)] } else { (0..d[0]).map(|i| bool_scalar(i < t)).collect() };
            let v = constant(rw, Const { ty: rw.ssa().cfg().interners().legacy_type(ty).clone(), values, elements: true }, op);
            rw.replace(op, &[v]);
            return true;
        }
        if s[0] {
            return false;
        }
        let low = drop_front(rw.ssa().cfg().interners().legacy_type(r.result), 1);
        let tv = value(rw, &vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&sizes[1..]), result: rw.ssa().cfg().interners().legacy_ty(&low), ..Default::default() }, op);
        let ty_ty = rw.ssa().cfg().interners().legacy_type(ty).clone();
        let Some(mut res) = zero(rw, &ty_ty, op) else { return false };
        for i in 0..t {
            res = insert(rw, tv, res, &[i], op);
        }
        rw.replace(op, &[res]);
        true
    }
}

/// 0、1 维固定长度的 `create_mask` → `[0, 1, ..] < broadcast(界)`（32 位下标时界先截到 `i32::MAX`）。
/// MLIR `VectorCreateMaskOpConversion`（`buildVectorComparison`）
struct CreateMaskToCompare(bool);

impl<'a> Rule<'a> for CreateMaskToCompare {
    type Root = vector::CreateMaskOp;

    fn rewrite(&self, r: &vector::CreateMaskOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((d, _)) = shape(rw.ssa().cfg().interners().legacy_type(r.result)) else { return false };
        if scalable(rw.ssa().cfg().interners().legacy_type(r.result)) || d.len() > 1 {
            return false;
        }
        let Some(&b) = r.mask_dim_sizes.first() else { return false };
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let v = vector_comparison(rw, self.0, d.first().copied(), b, op, &result);
        rw.replace(op, &[v]);
        true
    }
}

/// MLIR `buildVectorComparison`：`dim` 为 `None` 时是 0 维
fn vector_comparison(rw: &mut Rewriter<'_, '_>, force32: bool, dim: Option<i64>, mut b: ValueId, at: OpId, mask_ty: Ty) -> ValueId {
    let bits = if force32 { 32 } else { 64 };
    let idx = Type::int(bits);
    let (ty, values) = match dim {
        None => (Type::vector(&[], &[], idx.clone()), vec![Scalar::Int(ApInt::new(bits, 0))]),
        Some(n) => (Type::vector(&[n], &[], idx.clone()), (0..n).map(|i| Scalar::Int(ApInt::new(bits, i128::from(i)))).collect()),
    };
    let indices = constant(rw, Const { ty: ty.clone(), values, elements: true }, at);
    if force32 {
        let max = rw.index_const((1 << 31) - 1, At::Before(at));
        b = value(rw, &arith::MinSI { lhs: b, rhs: max, result: Ty::INDEX, ..Default::default() }, at);
    }
    let h = rw.ssa().cfg().interners().legacy_ty(&idx);
    let bound = value(rw, &arith::IndexCast { input: b, out: h, ..Default::default() }, at);
    let bounds = broadcast(rw, &ty, bound, at);
    let h = rw.ssa().cfg().interners().legacy_ty(&mask_ty);
    value(rw, &arith::CmpI { predicate: arith::CmpIPredicate::slt, lhs: indices, rhs: bounds, result: h, ..Default::default() }, at)
}

/// `select %c, true, false`（`vector<1xi1>` 常量）→ `broadcast %c`。MLIR `FoldI1Select`
struct FoldI1Select;

impl<'a> Rule<'a> for FoldI1Select {
    type Root = arith::Select;

    fn rewrite(&self, r: &arith::Select, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((d, s)) = shape(rw.ssa().cfg().interners().legacy_type(r.result)) else { return false };
        if *rw.ssa().cfg().interners().legacy_type(r.result).element_type() != Ty::I1 || shape(rw.ssa().value(r.condition).ty()).is_some() {
            return false;
        }
        if d != [1] || s[0] {
            return false;
        }
        let splat = |v: ValueId| {
            let c = rw.ssa().value(v).defining::<arith::Constant>()?;
            let k = Const::try_from(&c.value).ok()?;
            (k.elements && k.is_splat()).then(|| k.as_int()).flatten().map(|i| !i.is_zero())
        };
        if splat(r.true_value) != Some(true) || splat(r.false_value) != Some(false) {
            return false;
        }
        let ty = Type::vector(&[1], &[], Ty::I1);
        let v = broadcast(rw, &ty, r.condition, op);
        rw.replace(op, &[v]);
        true
    }
}

// ---------------------------------------------------------------- shape_cast

/// 固定长度的 `shape_cast` → `extract` / `insert`（公共尾维之前的维长有大于 1 的公约数时再用 strided slice）。
/// MLIR `ShapeCastOpRewritePattern`
struct ShapeCastLowering;

impl<'a> Rule<'a> for ShapeCastLowering {
    type Root = vector::ShapeCastOp;

    fn rewrite(&self, r: &vector::ShapeCastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let src_ty = rw.ty_of(r.source);
        let res_ty = r.result.clone();
        let (Some((sd, _)), Some((rd, _))) = (shape(&src_ty), shape(rw.ssa().cfg().interners().legacy_type(res_ty))) else { return false };
        if scalable(&src_ty) || scalable(rw.ssa().cfg().interners().legacy_type(res_ty)) {
            return false;
        }
        let (srank, rrank) = (sd.len(), rd.len());
        let (mut si, mut ri) = (srank as i64 - 1, rrank as i64 - 1);
        while si >= 0 && ri >= 0 && sd[si as usize] == rd[ri as usize] {
            si -= 1;
            ri -= 1;
        }
        if si < 0 || ri < 0 {
            // 只差前面的 1
            let delta = srank as i64 - rrank as i64;
            let (sl, rl) = (delta.max(0) as usize, (-delta).max(0) as usize);
            let h11 = rw.ssa().cfg().interners().legacy_type(res_ty).clone();
            let p = poison(rw, &h11, op);
            let e = extract(rw, r.source, &vec![0; sl], op);
            let v = insert(rw, e, p, &vec![0; rl], op);
            rw.replace(op, &[v]);
            return true;
        }
        let (si, ri) = (si as usize, ri as usize);
        let (ss, rs) = (sd[si], rd[ri]);
        let g = gcd(ss, rs);
        if g == 1 {
            let (sdim, rdim) = (si + 1, ri + 1);
            let mut ext = vec![0; sdim];
            let mut ins = vec![0; rdim];
            let h10 = rw.ssa().cfg().interners().legacy_type(res_ty).clone();
            let mut res = poison(rw, &h10, op);
            for _ in 0..product(&sd[..sdim]) {
                let e = extract(rw, r.source, &ext, op);
                res = insert(rw, e, res, &ins, op);
                inplace_add(1, &sd[..sdim], &mut ext);
                inplace_add(1, &rd[..rdim], &mut ins);
            }
            rw.replace(op, &[res]);
            return true;
        }
        let strided_rank = srank - si;
        let (extract_period, insert_period) = (ss / g, rs / g);
        let mut atomic = sd[si..].to_vec();
        atomic[0] = g;
        let slices = product(&sd) / product(&atomic);
        let el = elem(rw.ssa().cfg().interners().legacy_type(res_ty));
        let part_ty = Type::vector(&rd[ri..], &[], el.clone());
        let atomic_ty = Type::vector(&atomic, &[], el);
        let mut ext = vec![0; si];
        let mut ins = vec![0; ri];
        let mut ext_off = vec![0; strided_rank];
        let mut ins_off = vec![0; strided_rank];
        let ones = vec![1; strided_rank];
        let h9 = rw.ssa().cfg().interners().legacy_type(res_ty).clone();
        let mut res = poison(rw, &h9, op);
        let part = poison(rw, &part_ty, op);
        let (mut extracted, mut inserted) = (r.source, part);
        for i in 0..slices {
            let (ep, ip) = (i % extract_period, i % insert_period);
            if ep == 0 {
                extracted = extract(rw, r.source, &ext, op);
                inplace_add(1, &sd[..si], &mut ext);
            }
            ext_off[0] = ep * g;
            let es = value(
                rw,
                &vector::ExtractStridedSliceOp {
                    source: extracted,
                    offsets: Attribute::int_array(&ext_off),
                    sizes: Attribute::int_array(&atomic),
                    strides: Attribute::int_array(&ones),
                    result: rw.ssa().cfg().interners().legacy_ty(&atomic_ty),
                    ..Default::default()
                },
                op,
            );
            if ip == 0 {
                inserted = part;
            }
            ins_off[0] = ip * g;
            inserted = value(
                rw,
                &vector::InsertStridedSliceOp { value_to_store: es, dest: inserted, offsets: Attribute::int_array(&ins_off), strides: Attribute::int_array(&ones), result: rw.ssa().cfg().interners().legacy_ty(&part_ty), ..Default::default() },
                op,
            );
            if ip + 1 == insert_period {
                res = insert(rw, inserted, res, &ins, op);
                inplace_add(1, &rd[..ri], &mut ins);
            }
        }
        rw.replace(op, &[res]);
        true
    }
}

// ---------------------------------------------------------------- interleave / transpose

/// n 维 `interleave` 逐个一维展开。MLIR `UnrollInterleaveOp`
struct UnrollInterleave;

impl<'a> Rule<'a> for UnrollInterleave {
    type Root = vector::InterleaveOp;

    fn rewrite(&self, r: &vector::InterleaveOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(lead) = unroll_lead(rw.ssa().cfg().interners().legacy_type(r.result), 1) else { return false };
        let sub = drop_front(rw.ssa().cfg().interners().legacy_type(r.result), lead.len());
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(mut res) = zero(rw, &result, op) else { return false };
        for p in all_positions(&lead) {
            let l = extract(rw, r.lhs, &p, op);
            let h = extract(rw, r.rhs, &p, op);
            let v = value(rw, &vector::InterleaveOp { lhs: l, rhs: h, result: rw.ssa().cfg().interners().legacy_ty(&sub), ..Default::default() }, op);
            res = insert(rw, v, res, &p, op);
        }
        rw.replace(op, &[res]);
        true
    }
}

/// n 维 `deinterleave` 逐个一维展开。MLIR `UnrollDeinterleaveOp`
struct UnrollDeinterleave;

impl<'a> Rule<'a> for UnrollDeinterleave {
    type Root = vector::DeinterleaveOp;

    fn rewrite(&self, r: &vector::DeinterleaveOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(lead) = unroll_lead(rw.ssa().cfg().interners().legacy_type(r.res1), 1) else { return false };
        let sub = drop_front(rw.ssa().cfg().interners().legacy_type(r.res1), lead.len());
        let res1 = rw.ssa().cfg().interners().legacy_type(r.res1).clone();
        let Some(empty) = zero(rw, &res1, op) else { return false };
        let (mut even, mut odd) = (empty, empty);
        for p in all_positions(&lead) {
            let s = extract(rw, r.source, &p, op);
            let res1_ty = rw.ssa().cfg().interners().legacy_ty(&sub);
            let res2_ty = rw.ssa().cfg().interners().legacy_ty(&sub);
            let d = rw.create(&vector::DeinterleaveOp { source: s, res1: res1_ty, res2: res2_ty, ..Default::default() }, op);
            let (a, b) = (rw.ssa().op(d).result(0), rw.ssa().op(d).result(1));
            even = insert(rw, a, even, &p, op);
            odd = insert(rw, b, odd, &p, op);
        }
        rw.replace(op, &[even, odd]);
        true
    }
}

/// 二维、有一维是 1 的 `transpose [1, 0]` → `shape_cast`。MLIR `Transpose2DWithUnitDimToShapeCast`
pub(crate) struct TransposeUnitDimToShapeCast;

impl<'a> Rule<'a> for TransposeUnitDimToShapeCast {
    type Root = vector::TransposeOp;

    fn rewrite(&self, r: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((d, s)) = shape(rw.ssa().cfg().interners().legacy_type(r.result)) else { return false };
        if d.len() != 2 || dense(&r.permutation) != [1, 0] || !((d[0] == 1 && !s[0]) || (d[1] == 1 && !s[1])) {
            return false;
        }
        let v = value(rw, &vector::ShapeCastOp { source: r.vector, result: r.result.clone(), ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

/// `transpose` → 逐个（不动的尾维整块）`extract` / `insert`。MLIR `TransposeOpLowering`（`EltWise`）
struct TransposeLowering;

impl<'a> Rule<'a> for TransposeLowering {
    type Root = vector::TransposeOp;

    fn rewrite(&self, r: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let in_ty = rw.ty_of(r.vector);
        let Some((ind, _)) = shape(&in_ty) else { return false };
        if scalable(&in_ty) {
            return false;
        }
        let perm = dense(&r.permutation);
        let mut n = perm.len();
        for &p in perm.iter().rev() {
            if p != n as i64 - 1 {
                break;
            }
            n -= 1;
        }
        let pruned = &perm[..n];
        let in_shape = &ind[..n];
        let mut strides = vec![1; n];
        for i in (0..n.saturating_sub(1)).rev() {
            strides[i] = strides[i + 1] * in_shape[i + 1];
        }
        let res_ty = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let mut res = poison(rw, &res_ty, op);
        for linear in 0..product(in_shape) {
            let mut rest = linear;
            let ext: Vec<i64> = strides
                .iter()
                .map(|&s| {
                    let q = rest / s;
                    rest %= s;
                    q
                })
                .collect();
            let ins: Vec<i64> = pruned.iter().map(|&p| ext[p as usize]).collect();
            let e = extract(rw, r.vector, &ext, op);
            res = insert(rw, e, res, &ins, op);
        }
        rw.replace(op, &[res]);
        true
    }
}

/// 哪些 op 直接降到 llvm 的矩阵内建函数（`vector-contract-lowering=llvmintr`、`vector-transpose-lowering=llvmintr`）
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct LlvmIntr {
    pub(super) contract: bool,
    pub(super) transpose: bool,
}

fn i32_attr(n: i64) -> Attr {
    Attribute::integer(i128::from(n), Ty::I32)
}

fn flat(n: i64, elem: Ty) -> Ty {
    Type::vector(&[n], &[], elem)
}

/// 二维 `transpose [1, 0]` → `shape_cast` 成一维、`llvm.intr.matrix.transpose`、再 `shape_cast` 回来；可伸缩的不管。
/// MLIR `TransposeOpToMatrixTransposeOpLowering`（优先于逐个元素的展开）
struct TransposeToMatrixTranspose;

impl<'a> Rule<'a> for TransposeToMatrixTranspose {
    type Root = vector::TransposeOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let in_ty = rw.ty_of(r.vector);
        let Some((d, _)) = shape(rw.ssa().cfg().interners().legacy_type(r.result)) else { return false };
        if scalable(&in_ty) || d.len() != 2 || dense(&r.permutation) != [1, 0] {
            return false;
        }
        let ft = flat(product(&d), elem(rw.ssa().cfg().interners().legacy_type(r.result)));
        let m = value(rw, &vector::ShapeCastOp { source: r.vector, result: rw.ssa().cfg().interners().legacy_ty(&ft), ..Default::default() }, op);
        let h_res = rw.ssa().cfg().interners().legacy_ty(&ft);
        let t = value(rw, &llvm::MatrixTransposeOp { matrix: m, rows: i32_attr(d[0]), columns: i32_attr(d[1]), res: h_res, ..Default::default() }, op);
        let v = value(rw, &vector::ShapeCastOp { source: t, result: r.result.clone(), ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

/// 行主序矩阵乘的 `contract`（迭代 `[parallel, parallel, reduction]`，A 为 (m, k) 或 (k, m)，B 为 (k, n) 或 (n, k)，
/// C 为 (m, n) 或 (n, m)）→ 转置成行主序、`shape_cast` 成一维、`llvm.intr.matrix.multiply`、`shape_cast` 回来、
/// 再与累加值相加；有遮罩、可伸缩、元素不是整数 / 浮点的不管。MLIR `ContractionOpToMatmulOpLowering`
struct ContractToMatrixMultiply;

impl<'a> Rule<'a> for ContractToMatrixMultiply {
    type Root = vector::ContractionOp;
    const BENEFIT: u16 = 100;

    fn rewrite(&self, r: &vector::ContractionOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if masking(rw, op).is_some() {
            return false;
        }
        let iters: Vec<&str> = match &r.iterator_types {
            AttrData::Array(xs) => xs.iter().filter_map(|x| x.case_of("vector.iterator_type")).collect(),
            _ => return false,
        };
        if iters.len() != 3 || iters[0] != "parallel" || iters[1] != "parallel" || iters[2] != "reduction" {
            return false;
        }
        if scalable(rw.ssa().cfg().interners().legacy_type(r.result)) {
            return false;
        }
        let lhs_ty = rw.ty_of(r.lhs);
        let e = elem(&lhs_ty);
        if !matches!(e, TypeData::Integer { .. } | TypeData::Float(_)) || e != *rw.ssa().cfg().interners().legacy_type(r.result).element_type() {
            return false;
        }
        let maps: Vec<AffineMap> = match &r.indexing_maps {
            AttrData::Array(xs) => xs.iter().filter_map(|x| AffineMap::try_from(x).ok()).collect(),
            _ => return false,
        };
        if maps.len() != 3 {
            return false;
        }
        // 二维结果的映射是 (a, b) 时为 (a, b) 两个维号
        let pair = |m: &AffineMap| match (m.dims, m.syms, m.results.as_slice()) {
            (3, 0, [AffineExpr::Dim(a), AffineExpr::Dim(b)]) => Some((*a, *b)),
            _ => None,
        };
        let (mm, n, k) = (0, 1, 2);
        let lhs_t = match pair(&maps[0]) {
            Some(p) if p == (mm, k) => false,
            Some(p) if p == (k, mm) => true,
            _ => return false,
        };
        let rhs_t = match pair(&maps[1]) {
            Some(p) if p == (k, n) => false,
            Some(p) if p == (n, k) => true,
            _ => return false,
        };
        let acc_t = match pair(&maps[2]) {
            Some(p) if p == (mm, n) => false,
            Some(p) if p == (n, mm) => true,
            _ => return false,
        };
        let transpose = |rw: &mut Rewriter<'_, 'a>, v: ValueId| {
            let (d, _) = shape(rw.ty_of(v)).unwrap_or_default();
            let result = Type::vector(&[d[1], d[0]], &[], elem(rw.ty_of(v)));
            value(rw, &vector::TransposeOp { vector: v, permutation: Attribute::dense_i64(&[1, 0]), result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, op)
        };
        let lhs = if lhs_t { transpose(rw, r.lhs) } else { r.lhs };
        let rhs = if rhs_t { transpose(rw, r.rhs) } else { r.rhs };
        let (Some((ld, _)), Some((rd, _))) = (shape(rw.ty_of(lhs)), shape(rw.ty_of(rhs))) else { return false };
        let (rows, cols, rcols) = (ld[0], ld[1], rd[1]);
        let lf = value(rw, &vector::ShapeCastOp { source: lhs, result: rw.ssa().cfg().interners().legacy_ty(&flat(rows * cols, e.clone())), ..Default::default() }, op);
        let rf = value(rw, &vector::ShapeCastOp { source: rhs, result: rw.ssa().cfg().interners().legacy_ty(&flat(product(&rd), e.clone())), ..Default::default() }, op);
        let h_res = rw.ssa().cfg().interners().legacy_ty(&flat(rows * rcols, e.clone()));
        let mul = llvm::MatrixMultiplyOp { lhs: lf, rhs: rf, lhs_rows: i32_attr(rows), lhs_columns: i32_attr(cols), rhs_columns: i32_attr(rcols), res: h_res, ..Default::default() };
        let mul = value(rw, &mul, op);
        let mut mul = value(rw, &vector::ShapeCastOp { source: mul, result: rw.ssa().cfg().interners().legacy_ty(&Type::vector(&[rows, rcols], &[], elem(rw.ty_of(r.acc)))), ..Default::default() }, op);
        if acc_t {
            mul = transpose(rw, mul);
        }
        let result = r.result.clone();
        let res = if matches!(e, TypeData::Integer { .. }) {
            value(rw, &arith::AddI { lhs: r.acc, rhs: mul, result, ..Default::default() }, op)
        } else {
            value(rw, &arith::AddF { lhs: r.acc, rhs: mul, result, ..Default::default() }, op)
        };
        rw.replace(op, &[res]);
        true
    }
}

// ---------------------------------------------------------------- transfer

/// 置换映射是带广播的次恒等（`(d0, .., dn) -> (d_{n-k+1}, .., 0, ..)`）时，广播的结果位置。MLIR `isMinorIdentityWithBroadcasting`
fn minor_identity_with_broadcast(map: &AffineMap) -> Option<Vec<usize>> {
    let (dims, n) = (map.dims as usize, map.results.len());
    if dims < n {
        return None;
    }
    let start = dims - n;
    let mut b = Vec::new();
    for (i, e) in map.results.iter().enumerate() {
        match e {
            AffineExpr::Const(0) => b.push(i),
            AffineExpr::Dim(d) if *d as usize == start + i => {}
            _ => return None,
        }
    }
    Some(b)
}

/// memref 的最内维步长是 1（MLIR `isLastDimUnitStride`）
fn last_dim_unit_stride(ty: Ty) -> bool {
    Layout::of(&LlvmTypes::default(), ty).is_some_and(|l| l.strides.last().is_none_or(|s| *s == Some(1)))
}

/// `in_bounds` 各项（广播的维总在界内）有越界的。MLIR `hasOutOfBoundsDim`
fn out_of_bounds(map: Attr, in_bounds: Attr) -> bool {
    AffineMap::try_from(map).map_or(true, |m| m.has_out_of_bounds_dim(in_bounds))
}

/// 秩不超过上限（`None` 不限）、不越界、最内维步长 1 的 `transfer_read` → `load` / `maskedload`（再 `broadcast`）。
/// MLIR `TransferReadToVectorLoadLowering`
pub(super) struct TransferReadToLoad(pub(super) Option<usize>);

impl<'a> Rule<'a> for TransferReadToLoad {
    type Root = vector::TransferReadOp;

    fn rewrite(&self, r: &vector::TransferReadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((vd, vs)) = shape(rw.ssa().cfg().interners().legacy_type(r.vector)) else { return false };
        if self.0.is_some_and(|m| vd.len() > m) || masking(rw, op).is_some() {
            return false;
        }
        let Ok(map) = AffineMap::try_from(&r.permutation_map) else { return false };
        let Some(bdims) = minor_identity_with_broadcast(&map) else { return false };
        let base_ty = rw.ty_of(r.base);
        if !Shaped::memref(base_ty).is_ok() || !last_dim_unit_stride(&base_ty) {
            return false;
        }
        let mut ud = vd.clone();
        for &i in &bdims {
            ud[i] = 1;
        }
        let unb = Type::vector(&ud, &vs, elem(rw.ssa().cfg().interners().legacy_type(r.vector)));
        let mel = base_ty.element_type();
        if (shape(mel).is_some() && *mel != unb) || (shape(mel).is_none() && *mel != *rw.ssa().cfg().interners().legacy_type(r.vector).element_type()) {
            return false;
        }
        if out_of_bounds(&r.permutation_map, &r.in_bounds) {
            return false;
        }
        let mut v = if let Some(&mask) = r.mask.first() {
            if vd.len() != 1 {
                return false;
            }
            let fill = broadcast(rw, &unb, r.padding, op);
            value(rw, &vector::MaskedLoadOp { base: r.base, indices: r.indices.clone(), mask, pass_thru: fill, result: rw.ssa().cfg().interners().legacy_ty(&unb), ..Default::default() }, op)
        } else {
            value(rw, &vector::LoadOp { base: r.base, indices: r.indices.clone(), result: rw.ssa().cfg().interners().legacy_ty(&unb), ..Default::default() }, op)
        };
        if !bdims.is_empty() {
            let vector_ty = rw.ssa().cfg().interners().legacy_type(r.vector).clone();
            v = broadcast(rw, &vector_ty, v, op);
        }
        rw.replace(op, &[v]);
        true
    }
}

/// 同上，`transfer_write` → `store` / `maskedstore`（置换映射须是次恒等）。MLIR `TransferWriteToVectorStoreLowering`
pub(super) struct TransferWriteToStore(pub(super) Option<usize>);

impl<'a> Rule<'a> for TransferWriteToStore {
    type Root = vector::TransferWriteOp;

    fn rewrite(&self, r: &vector::TransferWriteOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let vty = rw.ty_of(r.value_to_store);
        let Some((vd, _)) = shape(&vty) else { return false };
        if self.0.is_some_and(|m| vd.len() > m) || masking(rw, op).is_some() {
            return false;
        }
        let Ok(map) = AffineMap::try_from(&r.permutation_map) else { return false };
        if minor_identity_with_broadcast(&map).is_none_or(|b| !b.is_empty()) {
            return false;
        }
        let base_ty = rw.ty_of(r.base);
        if !Shaped::memref(base_ty).is_ok() || !last_dim_unit_stride(&base_ty) {
            return false;
        }
        let mel = base_ty.element_type();
        if (shape(mel).is_some() && *mel != *vty) || (shape(mel).is_none() && *mel != *vty.element_type()) {
            return false;
        }
        if out_of_bounds(&r.permutation_map, &r.in_bounds) {
            return false;
        }
        if let Some(&mask) = r.mask.first() {
            if vd.len() != 1 {
                return false;
            }
            rw.create(&vector::MaskedStoreOp { base: r.base, indices: r.indices.clone(), mask, value_to_store: r.value_to_store, ..Default::default() }, op);
        } else {
            rw.create(&vector::StoreOp { value_to_store: r.value_to_store, base: r.base, indices: r.indices.clone(), ..Default::default() }, op);
        }
        rw.replace(op, &[]);
        true
    }
}

/// 越界的一维 transfer 的界内遮罩：`create_mask(dim(base, 末维) - 末维下标)`（与原遮罩 `andi`）。MLIR `MaterializeTransferMask`
fn transfer_mask(rw: &mut Rewriter<'_, '_>, base: ValueId, indices: &[ValueId], old: Option<ValueId>, vty: Ty, at: OpId) -> Option<ValueId> {
    let last = indices.len().checked_sub(1)?;
    if !Shaped::memref(rw.ssa().value(base).ty()).is_ok() {
        return None;
    }
    let off = indices[last];
    let k = rw.index_const(last as i64, At::Before(at));
    let dim = value(rw, &memref::DimOp { source: base, index: k, result: Ty::INDEX, ..Default::default() }, at);
    let b = value(rw, &arith::SubI { lhs: dim, rhs: off, result: Ty::INDEX, ..Default::default() }, at);
    let (d, s) = shape(vty)?;
    let mty = Type::vector(&d, &s, Ty::I1);
    let mut mask = value(rw, &vector::CreateMaskOp { mask_dim_sizes: vec![b], result: rw.ssa().cfg().interners().legacy_ty(&mty), ..Default::default() }, at);
    if let Some(m) = old {
        let h = rw.ssa().cfg().interners().legacy_ty(&mty);
        mask = value(rw, &arith::AndI { lhs: mask, rhs: m, result: h, ..Default::default() }, at);
    }
    Some(mask)
}

struct MaterializeReadMask;

impl<'a> Rule<'a> for MaterializeReadMask {
    type Root = vector::TransferReadOp;

    fn rewrite(&self, r: &vector::TransferReadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !out_of_bounds(&r.permutation_map, &r.in_bounds) || shape(rw.ssa().cfg().interners().legacy_type(r.vector)).is_none_or(|(d, _)| d.len() > 1) || r.indices.is_empty() || !Shaped::memref(rw.ssa().value(r.base).ty()).is_ok() {
            return false;
        }
        let vec_ty = rw.ssa().cfg().interners().legacy_type(r.vector).clone();
        let Some(mask) = transfer_mask(rw, r.base, &r.indices, r.mask.first().copied(), &vec_ty, op) else { return false };
        rw.update(op, &vector::TransferReadOp { mask: vec![mask], in_bounds: AttrData::Array(vec![AttrData::Bool(true)]), ..r.clone() })
    }
}

struct MaterializeWriteMask;

impl<'a> Rule<'a> for MaterializeWriteMask {
    type Root = vector::TransferWriteOp;

    fn rewrite(&self, r: &vector::TransferWriteOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let vty = rw.ty_of(r.value_to_store);
        if !out_of_bounds(&r.permutation_map, &r.in_bounds) || shape(&vty).is_none_or(|(d, _)| d.len() > 1) || r.indices.is_empty() || !Shaped::memref(rw.ssa().value(r.base).ty()).is_ok() {
            return false;
        }
        let Some(mask) = transfer_mask(rw, r.base, &r.indices, r.mask.first().copied(), &vty, op) else { return false };
        rw.update(op, &vector::TransferWriteOp { mask: vec![mask], in_bounds: AttrData::Array(vec![AttrData::Bool(true)]), ..r.clone() })
    }
}

// ---------------------------------------------------------------- strided slice

fn ints(a: Attr) -> Vec<i64> {
    a.ints().unwrap_or_default()
}

/// 秩低于目标的 `insert_strided_slice` → `extract` 出同秩的一块、插进去、再 `insert` 回去。MLIR `DecomposeDifferentRankInsertStridedSlice`
struct DecomposeDifferentRankInsertStridedSlice;

impl<'a> Rule<'a> for DecomposeDifferentRankInsertStridedSlice {
    type Root = vector::InsertStridedSliceOp;

    fn rewrite(&self, r: &vector::InsertStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let offsets = ints(&r.offsets);
        if offsets.is_empty() {
            return false;
        }
        let src_rank = shape(rw.ssa().value(r.value_to_store).ty()).map_or(0, |(d, _)| d.len());
        let dst_rank = shape(rw.ssa().cfg().interners().legacy_type(r.result)).map_or(0, |(d, _)| d.len());
        let diff = dst_rank.saturating_sub(src_rank);
        if diff == 0 {
            return false;
        }
        let e = extract(rw, r.dest, &offsets[..diff], op);
        let ety = rw.ty_of(e);
        let inner = value(
            rw,
            &vector::InsertStridedSliceOp { value_to_store: r.value_to_store, dest: e, offsets: Attribute::int_array(&offsets[diff..]), strides: r.strides.clone(), result: rw.ssa().cfg().interners().legacy_ty(&ety), ..Default::default() },
            op,
        );
        let v = insert(rw, inner, r.dest, &offsets[..diff], op);
        rw.replace(op, &[v]);
        true
    }
}

/// 同秩 `insert_strided_slice`：一维 → 两个 `shuffle`；多维 → 逐行 `extract` / 递归 / `insert`。MLIR `ConvertSameRankInsertStridedSliceIntoShuffle`
struct SameRankInsertStridedSliceToShuffle;

impl<'a> Rule<'a> for SameRankInsertStridedSliceToShuffle {
    type Root = vector::InsertStridedSliceOp;

    fn rewrite(&self, r: &vector::InsertStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let src_ty = rw.ty_of(r.value_to_store);
        let (Some((sd, _)), Some((dd, _))) = (shape(&src_ty), shape(rw.ssa().cfg().interners().legacy_type(r.result))) else { return false };
        if sd.len() == 1 && (scalable(&src_ty) || scalable(rw.ssa().cfg().interners().legacy_type(r.result))) {
            return false;
        }
        let (offsets, strides) = (ints(&r.offsets), ints(&r.strides));
        if offsets.is_empty() || dd.len() != sd.len() {
            return false;
        }
        if *src_ty == *rw.ssa().cfg().interners().legacy_type(r.result) {
            rw.replace(op, &[r.value_to_store]);
            return true;
        }
        let (offset, size, stride) = (offsets[0], sd[0], strides[0]);
        if sd.len() == 1 {
            let (ns, nd) = (sd[0], dd[0]);
            let mut mask = vec![0; nd as usize];
            for i in 0..ns {
                mask[i as usize] = i;
            }
            let scaled_ty = Type::vector(&[nd], &[], elem(&src_ty));
            let scaled = value(rw, &vector::Shuffle { v1: r.value_to_store, v2: r.value_to_store, mask: Attribute::dense_i64(&mask), vector: rw.ssa().cfg().interners().legacy_ty(&scaled_ty), ..Default::default() }, op);
            let end = offset + size * stride;
            let mask: Vec<i64> = (0..nd).map(|i| if i < offset || i >= end || (i - offset) % stride != 0 { nd + i } else { (i - offset) / stride }).collect();
            let v = value(rw, &vector::Shuffle { v1: scaled, v2: r.dest, mask: Attribute::dense_i64(&mask), vector: r.result.clone(), ..Default::default() }, op);
            rw.replace(op, &[v]);
            return true;
        }
        let mut res = r.dest;
        let (mut off, mut idx) = (offset, 0);
        while off < offset + size * stride {
            let mut es = extract(rw, r.value_to_store, &[idx], op);
            if shape(rw.ssa().value(es).ty()).is_some() {
                let ed = extract(rw, r.dest, &[off], op);
                let ety = rw.ssa().cfg().interners().legacy_ty(rw.ty_of(ed));
                es = value(
                    rw,
                    &vector::InsertStridedSliceOp { value_to_store: es, dest: ed, offsets: Attribute::int_array(&offsets[1..]), strides: Attribute::int_array(&strides[1..]), result: ety, ..Default::default() },
                    op,
                );
            }
            res = insert(rw, es, res, &[off], op);
            off += stride;
            idx += 1;
        }
        rw.replace(op, &[res]);
        true
    }
}

/// 固定长度、只切首维的 `extract_strided_slice` → `shuffle`。MLIR `Convert1DExtractStridedSliceIntoShuffle`
struct ExtractStridedSlice1dToShuffle;

impl<'a> Rule<'a> for ExtractStridedSlice1dToShuffle {
    type Root = vector::ExtractStridedSliceOp;

    fn rewrite(&self, r: &vector::ExtractStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if scalable(rw.ssa().cfg().interners().legacy_type(r.result)) || scalable(rw.ssa().value(r.source).ty()) {
            return false;
        }
        let Some((offset, size, stride)) = slice_1d(r) else { return false };
        let mask: Vec<i64> = (0..size).map(|i| offset + i * stride).collect();
        let v = value(rw, &vector::Shuffle { v1: r.source, v2: r.source, mask: Attribute::dense_i64(&mask), vector: r.result.clone(), ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

/// 只切首维时的（偏移，大小，步长）
fn slice_1d(r: &vector::ExtractStridedSliceOp) -> Option<(i64, i64, i64)> {
    let (o, s, t) = (ints(&r.offsets), ints(&r.sizes), ints(&r.strides));
    (o.len() == 1).then(|| (o[0], s.first().copied().unwrap_or(0), t.first().copied().unwrap_or(1)))
}

/// 可伸缩、只切首维的 `extract_strided_slice` → 逐个 `extract` / `insert`。MLIR `Convert1DExtractStridedSliceIntoExtractInsertChain`
struct ExtractStridedSlice1dToChain;

impl<'a> Rule<'a> for ExtractStridedSlice1dToChain {
    type Root = vector::ExtractStridedSliceOp;

    fn rewrite(&self, r: &vector::ExtractStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !scalable(rw.ssa().cfg().interners().legacy_type(r.result)) && !scalable(rw.ssa().value(r.source).ty()) {
            return false;
        }
        let Some((offset, size, stride)) = slice_1d(r) else { return false };
        let elems: Vec<ValueId> = (0..size).map(|i| extract(rw, r.source, &[offset + i * stride], op)).collect();
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(mut res) = zero(rw, &result, op) else { return false };
        for (i, e) in elems.into_iter().enumerate() {
            res = insert(rw, e, res, &[i as i64], op);
        }
        rw.replace(op, &[res]);
        true
    }
}

/// 多维的 `extract_strided_slice` → 逐行 `extract`、切低一维、`insert`。MLIR `DecomposeNDExtractStridedSlice`
struct DecomposeNdExtractStridedSlice;

impl<'a> Rule<'a> for DecomposeNdExtractStridedSlice {
    type Root = vector::ExtractStridedSliceOp;

    fn rewrite(&self, r: &vector::ExtractStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (offsets, sizes, strides) = (ints(&r.offsets), ints(&r.sizes), ints(&r.strides));
        if offsets.len() <= 1 {
            return false;
        }
        let el = elem(rw.ssa().cfg().interners().legacy_type(r.result));
        let Some(z) = zero(rw, &el, op) else { return false };
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let mut res = broadcast(rw, &result, z, op);
        let (offset, size, stride) = (offsets[0], sizes[0], strides[0]);
        let (mut off, mut idx) = (offset, 0);
        while off < offset + size * stride {
            let one = extract(rw, r.source, &[off], op);
            let one_ty = rw.ty_of(one);
            let Some((od, os)) = shape(&one_ty) else { return false };
            let dims: Vec<i64> = od.iter().enumerate().map(|(i, &d)| sizes.get(i + 1).copied().unwrap_or(d)).collect();
            let ety = Type::vector(&dims, &os, el.clone());
            let e = value(
                rw,
                &vector::ExtractStridedSliceOp { source: one, offsets: Attribute::int_array(&offsets[1..]), sizes: Attribute::int_array(&sizes[1..]), strides: Attribute::int_array(&strides[1..]), result: rw.ssa().cfg().interners().legacy_ty(&ety), ..Default::default() },
                op,
            );
            res = insert(rw, e, res, &[idx], op);
            off += stride;
            idx += 1;
        }
        rw.replace(op, &[res]);
        true
    }
}

// ---------------------------------------------------------------- 逐行展开

/// n 维 `fma` 按首维逐行。MLIR `VectorFMAOpNDRewritePattern`
struct FmaNd;

impl<'a> Rule<'a> for FmaNd {
    type Root = vector::FMAOp;

    fn rewrite(&self, r: &vector::FMAOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((d, _)) = shape(rw.ssa().cfg().interners().legacy_type(r.result)) else { return false };
        if d.len() < 2 {
            return false;
        }
        let Some(z) = zero(rw, &elem(rw.ssa().cfg().interners().legacy_type(r.result)), op) else { return false };
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let mut res = broadcast(rw, &result, z, op);
        let sub = drop_front(rw.ssa().cfg().interners().legacy_type(r.result), 1);
        for i in 0..d[0] {
            let l = extract(rw, r.lhs, &[i], op);
            let h = extract(rw, r.rhs, &[i], op);
            let a = extract(rw, r.acc, &[i], op);
            let f = value(rw, &vector::FMAOp { lhs: l, rhs: h, acc: a, result: rw.ssa().cfg().interners().legacy_ty(&sub), ..Default::default() }, op);
            res = insert(rw, f, res, &[i], op);
        }
        rw.replace(op, &[res]);
        true
    }
}

/// 结果至少二维、首维固定长度时按首维逐行（MLIR `unrollVectorOp`）：`row(i)` 建第 `i` 行
fn unroll_rows(rw: &mut Rewriter<'_, '_>, op: OpId, ty: Ty, row: &mut dyn FnMut(&mut Rewriter<'_, '_>, Ty, i64) -> ValueId) -> bool {
    let Some((d, s)) = shape(ty) else { return false };
    if d.len() < 2 || s[0] {
        return false;
    }
    let mut res = poison(rw, ty, op);
    let sub = drop_front(ty, 1);
    for i in 0..d[0] {
        let v = row(rw, &sub, i);
        res = insert(rw, v, res, &[i], op);
    }
    rw.replace(op, &[res]);
    true
}

/// n 维 `gather` 按首维逐行。MLIR `UnrollGather`
pub(crate) struct UnrollGather;

impl<'a> Rule<'a> for UnrollGather {
    type Root = vector::GatherOp;

    fn rewrite(&self, r: &vector::GatherOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        unroll_rows(rw, op, &result, &mut |rw, sub, i| {
            let idx = extract(rw, r.indices, &[i], op);
            let m = extract(rw, r.mask, &[i], op);
            let p = extract(rw, r.pass_thru, &[i], op);
            value(rw, &vector::GatherOp { indices: idx, mask: m, pass_thru: p, result: rw.ssa().cfg().interners().legacy_ty(&sub), ..r.clone() }, op)
        })
    }
}

/// n 维 `from_elements` 按首维逐行。MLIR `UnrollFromElements`
struct UnrollFromElements;

impl<'a> Rule<'a> for UnrollFromElements {
    type Root = vector::FromElementsOp;

    fn rewrite(&self, r: &vector::FromElementsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let dest = rw.ssa().cfg().interners().legacy_type(r.dest).clone();
        unroll_rows(rw, op, &dest, &mut |rw, sub, i| {
            let n = sub.element_count().unwrap_or(1);
            let at = i as usize * n;
            let elements = r.elements.get(at..at + n).map(<[ValueId]>::to_vec).unwrap_or_default();
            value(rw, &vector::FromElementsOp { elements, dest: rw.ssa().cfg().interners().legacy_ty(&sub), ..Default::default() }, op)
        })
    }
}

/// n 维 `to_elements` → 先逐行 `extract`，再各行 `to_elements`。MLIR `UnrollToElements`
struct UnrollToElements;

impl<'a> Rule<'a> for UnrollToElements {
    type Root = vector::ToElementsOp;

    fn rewrite(&self, r: &vector::ToElementsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let src_ty = rw.ty_of(r.source);
        let Some((d, s)) = shape(&src_ty) else { return false };
        if d.len() < 2 || s[0] {
            return false;
        }
        let rows: Vec<ValueId> = (0..d[0]).map(|i| extract(rw, r.source, &[i], op)).collect();
        let el = elem(&src_ty);
        let mut out = Vec::new();
        for v in rows {
            let n = rw.ssa().value(v).ty().element_count().unwrap_or(1);
            let elements_ty: Vec<Ty> = (&vec![el.clone(); n]).iter().map(|t| rw.ssa().cfg().interners().legacy_ty(t)).collect();
            let elements_ty: Vec<Ty> = (&elements_ty).iter().map(|t| *t).collect();
            let o = rw.create(&vector::ToElementsOp { source: v, elements: elements_ty, ..Default::default() }, op);
            out.extend((0..n).map(|k| rw.ssa().op(o).result(k)));
        }
        rw.replace(op, &out);
        true
    }
}
