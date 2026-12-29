//! nvvm 的 wmma：`gpu.subgroup_mma_*` → `nvvm.wmma.*`（上游 `WmmaOpsToNvvm.cpp`）。
//!
//! `!gpu.mma_matrix<RxCxT, "XOp">` 转成 `nvvm` 片段的结构体（[`mma_llvm_type`]，同上游 `convertMMAToLLVMType`）：
//! f16 → a/b 8 个、c 4 个 `vector<2xf16>`；f32 → 8 个 f32（a/b 为 tf32，按 i32 存 4 个）；f64 → a/b 单个 f64（不包结构体）、
//! c 2 个；s8/u8 → 按并行维 8/16/32 存 1/2/4 个 i32；i32 → 8 个 i32。
//!
//! - load / store：`getStridedElementPtr` 取地址，`leadDimension` 作 i32 步长；`transpose` → `col` 布局，否则 `row`；
//!   缺的一维按 nvvm 支持的形状推（同 `WMMALoadOp::infer*Dimension`）；
//! - compute：三个操作数拆成标量后 `nvvm.wmma.mma`；
//! - constant_matrix：标量填满向量后填满结构体；
//! - elementwise：逐个片段做 addf / mulf / divf / maxf / minf（max / min 为比较 + 选择，NaN 时取 NaN）。

use crate::consts::CtxBuild;
use alloc::format;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, TypeData, FloatKind, OpId, Sym, Ty, ValueId, Context, TypeTrait};
use mlirformat::{ApFloat, Shaped, Const, Scalar};
use mlirformat::dialects::{gpu, llvm, nvvm};
use mlirformat::dialects::llvm::{FCmpPredicate, LlvmStruct};
use mlirformat::Cursor;

use crate::passes::conversions::vector_to_llvm::element_ptr;
use crate::passes::conversions::{Cast, LlvmTypes, positions};
use super::index::I32;
use crate::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable, types: LlvmTypes) {
    t.add(Load(types)).add(Store(types)).add(Compute(types)).add(Constant(types)).add(Elementwise(types));
}

/// `!gpu.mma_matrix` 的形状、元素、片段
struct Mma {
    rows: i64,
    cols: i64,
    /// nvvm 的 `mma_type`（f16、f32、tf32、f64、s8、u8、s32）
    eltype: &'static str,
    /// a / b / c
    frag: &'static str,
}

impl Mma {
    fn of(ctx: &Context, ty: Ty) -> Option<Self> {
        use mlircontext::Signedness::{Signed, Signless, Unsigned};
        let m = gpu::MmaMatrix::of(ty, ctx)?;
        let [rows, cols] = m.shape[..] else { return None };
        let frag = match m.operand.as_str() {
            "AOp" => "a",
            "BOp" => "b",
            "COp" => "c",
            _ => return None,
        };
        let eltype = match ctx.ty_data(m.elem) {
            &TypeData::Float(mlircontext::FloatKind::F16) => "f16",
            &TypeData::Float(mlircontext::FloatKind::F32) if frag == "c" => "f32",
            &TypeData::Float(mlircontext::FloatKind::F32) => "tf32",
            &TypeData::Float(mlircontext::FloatKind::F64) => "f64",
            TypeData::Integer { signedness: Signed, width: 8 } => "s8",
            TypeData::Integer { signedness: Unsigned, width: 8 } => "u8",
            TypeData::Integer { signedness: Signless, width: 32 } => "s32",
            _ => return None,
        };
        Some(Self { rows, cols, eltype, frag })
    }

    /// 片段的（元素类型，个数）（同 `NVVM::inferMMAType`）
    fn parts(&self) -> Option<(&'static str, usize)> {
        let ab = self.frag != "c";
        Some(match self.eltype {
            "f16" => ("vector<2xf16>", if ab { 8 } else { 4 }),
            "f32" => ("f32", 8),
            "f64" => ("f64", if ab { 1 } else { 2 }),
            "tf32" => ("i32", 4),
            "s8" | "u8" => {
                let par = match self.frag {
                    "a" => self.rows,
                    "b" => self.cols,
                    _ => 0,
                };
                ("i32", match par {
                    8 => 1,
                    16 => 2,
                    32 => 4,
                    _ => return None,
                })
            }
            "s32" => ("i32", 8),
            _ => return None,
        })
    }

    /// 转成的 llvm 类型：f64 的 a / b 是单个 f64，其余是同元素结构体
    fn llvm(&self, ctx: &Context) -> Option<Ty> {
        let (e, n) = self.parts()?;
        if e == "f64" && n == 1 {
            return Some(ctx.ty(TypeData::Float(mlircontext::FloatKind::F64)));
        }
        let fields: Vec<&str> = core::iter::repeat_n(e, n).collect();
        Some(Cursor::fixed_type(ctx, &format!("!llvm.struct<({})>", fields.join(", "))))
    }
}

/// `!gpu.mma_matrix` 转成的 llvm 类型（同上游 `convertMMAToLLVMType`）
pub(in crate::passes::conversions) fn mma_llvm_type(ctx: &Context, ty: Ty) -> Option<Ty> {
    Mma::of(ctx, ty)?.llvm(ctx)
}

/// nvvm 支持的 load 形状里，按另两维推 a 的 n、b 的 m（同 `WMMALoadOp::inferNDimension` / `inferMDimension`）
fn infer_third(x: i64, k: i64, eltype: &str) -> Option<i64> {
    match (eltype, k, x) {
        ("f16" | "s8" | "u8", 16, 16) => Some(16),
        ("f16" | "s8" | "u8", 16, 32) => Some(8),
        ("f16" | "s8" | "u8", 16, 8) => Some(32),
        ("tf32", 8, 16) => Some(16),
        ("f64", 4, 8) => Some(8),
        _ => None,
    }
}

/// c 片段按 m、n 推 k（同 `inferKDimension`）
fn infer_k(m: i64, n: i64, eltype: &str) -> Option<i64> {
    match (eltype, m, n) {
        ("f16" | "f32" | "s32", 16, 16) | ("f16" | "f32" | "s32", 32, 8) | ("f16" | "f32" | "s32", 8, 32) => Some(16),
        ("f64", 8, 8) => Some(4),
        _ => None,
    }
}

/// (m, n, k)
fn mnk(t: &Mma) -> Option<(i64, i64, i64)> {
    match t.frag {
        "a" => Some((t.rows, infer_third(t.rows, t.cols, t.eltype)?, t.cols)),
        "b" => Some((infer_third(t.cols, t.rows, t.eltype)?, t.cols, t.rows)),
        _ => Some((t.rows, t.cols, infer_k(t.rows, t.cols, t.eltype)?)),
    }
}

fn nvvm_attr(ctx: &Context, name: &str, v: &str) -> Attr {
    crate::consts::raw_attr(ctx, &format!("nvvm.{name}"), &format!("<{v}>"))
}

fn i32_attr(ctx: &Context, v: i64) -> Attr {
    ctx.attr(AttrData::int(v.into(), Some(I32)))
}

fn layout(ctx: &Context, transpose: bool) -> Attr {
    nvvm_attr(ctx, "mma_layout", if transpose { "col" } else { "row" })
}

/// 结构体的字段个数（不是结构体：`None`）
fn field_count(ctx: &Context, ty: Ty) -> Option<usize> {
    literal_struct_fields(ctx, ty).map(|f| f.len())
}

/// 字面、不 packed 的 `!llvm.struct<(..)>` 的字段类型
fn literal_struct_fields(ctx: &Context, ty: Ty) -> Option<Vec<Ty>> {
    LlvmStruct::of(ty, ctx).filter(|s| s.name.is_none() && !s.packed)?.fields
}

/// 结构体的字段类型
fn field_type(ctx: &Context, ty: Ty) -> Ty {
    literal_struct_fields(ctx, ty).and_then(|f| f.into_iter().next()).unwrap_or(Ty::NONE)
}

/// 把转换后的片段 `v`（结构体）拆成标量；不是结构体就是它自己
fn unpack(rw: &mut Rewriter<'_, '_>, v: ValueId, op: OpId, out: &mut Vec<ValueId>) {
    let ctx = rw.ctx();
    let ty = rw.ty_of(v);
    let Some(n) = field_count(ctx, ty) else {
        out.push(v);
        return;
    };
    let ft = field_type(ctx, ty);
    for i in 0..n {
        let h_res = ft;
        out.push(Cast::make(rw, op, &llvm::ExtractValueOp { container: v, position: positions(ctx, &[i as i64]), res: h_res, ..Default::default() }));
    }
}

struct Load(LlvmTypes);

impl<'a> Rule<'a> for Load {
    type Root = gpu::SubgroupMmaLoadMatrixOp;

    fn rewrite(&self, r: &gpu::SubgroupMmaLoadMatrixOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(t) = Mma::of(ctx, r.res) else { return false };
        let (Some((m, n, k)), Some(res)) = (mnk(&t), t.llvm(ctx)) else { return false };
        let Some(ptr) = element_ptr(rw, &self.0, r.src_memref, &r.indices, 0, op) else { return false };
        let stride = Cast::make(rw, op, &llvm::ConstantOp { value: r.lead_dimension.clone(), res: I32, ..Default::default() });
        let v = Cast::make(
            rw,
            op,
            &nvvm::WMMALoadOp {
                ptr,
                stride,
                m: i32_attr(ctx, m),
                n: i32_attr(ctx, n),
                k: i32_attr(ctx, k),
                layout: layout(ctx, r.transpose),
                eltype: nvvm_attr(ctx, "mma_type", t.eltype),
                frag: nvvm_attr(ctx, "mma_frag", t.frag),
                res: res,
                ..Default::default()
            },
        );
        Cast::replace(rw, op, &[v]);
        true
    }
}

struct Store(LlvmTypes);

impl<'a> Rule<'a> for Store {
    type Root = gpu::SubgroupMmaStoreMatrixOp;

    fn rewrite(&self, r: &gpu::SubgroupMmaStoreMatrixOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let src_ty = rw.ty_of(r.src);
        let Some(t) = Mma::of(ctx, src_ty) else { return false };
        let Some(k) = infer_k(t.rows, t.cols, t.eltype) else { return false };
        let src = Cast::operand(rw, &self.0, r.src, op);
        let mut args = Vec::new();
        unpack(rw, src, op, &mut args);
        let Some(ptr) = element_ptr(rw, &self.0, r.dst_memref, &r.indices, 0, op) else { return false };
        let stride = Cast::make(rw, op, &llvm::ConstantOp { value: r.lead_dimension.clone(), res: I32, ..Default::default() });
        rw.create(
            &nvvm::WMMAStoreOp {
                ptr,
                m: i32_attr(ctx, t.rows),
                n: i32_attr(ctx, t.cols),
                k: i32_attr(ctx, k),
                layout: layout(ctx, r.transpose),
                eltype: nvvm_attr(ctx, "mma_type", t.eltype),
                args,
                stride,
                ..Default::default()
            },
            op,
        );
        rw.erase(op);
        true
    }
}

struct Compute(LlvmTypes);

impl<'a> Rule<'a> for Compute {
    type Root = gpu::SubgroupMmaComputeOp;

    fn rewrite(&self, r: &gpu::SubgroupMmaComputeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let (at, bt, ct) = (rw.ty_of(r.op_a), rw.ty_of(r.op_b), rw.ty_of(r.op_c));
        let (Some(a), Some(b), Some(c)) = (Mma::of(ctx, at), Mma::of(ctx, bt), Mma::of(ctx, ct)) else { return false };
        if a.eltype != b.eltype {
            return false;
        }
        let mut args = Vec::new();
        for v in [r.op_a, r.op_b, r.op_c] {
            let v = Cast::operand(rw, &self.0, v, op);
            unpack(rw, v, op, &mut args);
        }
        let Some(res) = c.llvm(ctx) else { return false };
        let v = Cast::make(
            rw,
            op,
            &nvvm::WMMAMmaOp {
                m: i32_attr(ctx, c.rows),
                n: i32_attr(ctx, c.cols),
                k: i32_attr(ctx, a.cols),
                layout_a: layout(ctx, r.a_transpose),
                layout_b: layout(ctx, r.b_transpose),
                eltype_a: nvvm_attr(ctx, "mma_type", a.eltype),
                eltype_b: nvvm_attr(ctx, "mma_type", c.eltype),
                args,
                res: res,
                ..Default::default()
            },
        );
        Cast::replace(rw, op, &[v]);
        true
    }
}

struct Constant(LlvmTypes);

impl<'a> Rule<'a> for Constant {
    type Root = gpu::SubgroupMmaConstantMatrixOp;

    fn rewrite(&self, r: &gpu::SubgroupMmaConstantMatrixOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(st) = Mma::of(ctx, r.res).and_then(|t| t.llvm(ctx)) else { return false };
        let mut cst = Cast::operand(rw, &self.0, r.value, op);
        let Some(n) = field_count(ctx, st) else {
            Cast::replace(rw, op, &[cst]);
            return true;
        };
        let ft = field_type(ctx, st);
        if let Some(lanes) = Shaped::vector(ft, ctx).and_then(|_| ctx.static_shape(ft)?.first().copied()) {
            let mut v = Cast::make(rw, op, &llvm::PoisonOp { res: ft, ..Default::default() });
            for i in 0..lanes {
                let idx = Cast::make(rw, op, &llvm::ConstantOp { value: i32_attr(ctx, i), res: I32, ..Default::default() });
                let h_res = ft;
                v = Cast::make(rw, op, &llvm::InsertElementOp { vector: v, value: cst, position: idx, res: h_res, ..Default::default() });
            }
            cst = v;
        }
        let mut m = Cast::make(rw, op, &llvm::PoisonOp { res: st, ..Default::default() });
        for i in 0..n {
            let h_res = st;
            m = Cast::make(rw, op, &llvm::InsertValueOp { container: m, value: cst, position: positions(ctx, &[i as i64]), res: h_res, ..Default::default() });
        }
        Cast::replace(rw, op, &[m]);
        true
    }
}

/// 标量（或向量）上的逐元素运算（同上游 `createScalarOp`）
fn scalar_op(rw: &mut Rewriter<'_, '_>, kind: &str, a: ValueId, b: ValueId, op: OpId) -> Option<ValueId> {
    let ctx = rw.ctx();
    let ty = rw.ty_of(a);
    Some(match kind {
        "addf" => {
            let h_res = ty;
            Cast::make(rw, op, &llvm::FAddOp { lhs: a, rhs: b, res: h_res, ..Default::default() })
        }
        "mulf" => {
            let h_res = ty;
            Cast::make(rw, op, &llvm::FMulOp { lhs: a, rhs: b, res: h_res, ..Default::default() })
        }
        "divf" => {
            let h_res = ty;
            Cast::make(rw, op, &llvm::FDivOp { lhs: a, rhs: b, res: h_res, ..Default::default() })
        }
        "maxf" | "minf" => {
            // 向量时比较结果是同形状的 i1 向量
            let (i1, et) = match Shaped::of(ty, ctx).and_then(|s| s.shape) {
                Some(_) => (Shaped::with_elem(ty, Ty::I1, ctx), ctx.elem(ty).clone()),
                None => (Ty::I1, ty.clone()),
            };
            let pred = if kind == "minf" { FCmpPredicate::Olt } else { FCmpPredicate::Ogt };
            let h_res = i1;
            let cmp = Cast::make(rw, op, &llvm::FCmpOp { lhs: a, rhs: b, predicate: pred, res: h_res, ..Default::default() });
            let h_res = ty;
            let sel = Cast::make(rw, op, &llvm::SelectOp { condition: cmp, true_value: a, false_value: b, res: h_res, ..Default::default() });
            let h_res = i1;
            let uno = Cast::make(rw, op, &llvm::FCmpOp { lhs: a, rhs: b, predicate: FCmpPredicate::Uno, res: h_res, ..Default::default() });
            let TypeData::Float(kind @ (FloatKind::F16 | FloatKind::BF16 | FloatKind::F32 | FloatKind::F64)) = ctx.ty_data(et) else { return None };
            let nan = Cast::make(rw, op, &llvm::ConstantOp { value: Const::scalar(Scalar::Float(ApFloat::nan(*kind)), et).into_attr(ctx), res: ty, ..Default::default() });
            let h_res = ty;
            Cast::make(rw, op, &llvm::SelectOp { condition: uno, true_value: nan, false_value: sel, res: h_res, ..Default::default() })
        }
        _ => return None,
    })
}

struct Elementwise(LlvmTypes);

impl<'a> Rule<'a> for Elementwise {
    type Root = gpu::SubgroupMmaElementwiseOp;

    fn rewrite(&self, r: &gpu::SubgroupMmaElementwiseOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let kind = r.op_type.inner().and_then(|s| s.rsplit(' ').next()).unwrap_or("").to_owned();
        if !matches!(kind.as_str(), "addf" | "mulf" | "divf" | "maxf" | "minf") || r.args.len() != 2 {
            return false;
        }
        let Some(st) = Mma::of(ctx, r.res).and_then(|t| t.llvm(ctx)) else { return false };
        let args: Vec<ValueId> = r.args.iter().map(|&v| Cast::operand(rw, &self.0, v, op)).collect();
        let Some(n) = field_count(ctx, st) else {
            let Some(v) = scalar_op(rw, &kind, args[0], args[1], op) else { return false };
            Cast::replace(rw, op, &[v]);
            return true;
        };
        let ft = field_type(ctx, st);
        let mut m = Cast::make(rw, op, &llvm::PoisonOp { res: st, ..Default::default() });
        for i in 0..n {
            let h_res = ft;
            let parts: Vec<ValueId> = args.iter().map(|&a| Cast::make(rw, op, &llvm::ExtractValueOp { container: a, position: positions(ctx, &[i as i64]), res: h_res, ..Default::default() })).collect();
            let Some(v) = scalar_op(rw, &kind, parts[0], parts[1], op) else { return false };
            let h_res = st;
            m = Cast::make(rw, op, &llvm::InsertValueOp { container: m, value: v, position: positions(ctx, &[i as i64]), res: h_res, ..Default::default() });
        }
        Cast::replace(rw, op, &[m]);
        true
    }
}
