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

use alloc::format;
use alloc::vec::Vec;

use mlircontext::{ApFloat, Attribute, Extended, FloatKind, OpId, Str, Type, ValueId, VectorType};
use mlirformat::dialects::{gpu, llvm, nvvm};
use mlirformat::dialects::llvm::{FCmpPredicate, LlvmType};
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
    fn of(ty: &Type<'_>) -> Option<Self> {
        use mlircontext::Signedness::{Signed, Signless, Unsigned};
        let m = gpu::MmaMatrix::of(ty)?;
        let [rows, cols] = m.shape[..] else { return None };
        let frag = match m.operand.as_str() {
            "AOp" => "a",
            "BOp" => "b",
            "COp" => "c",
            _ => return None,
        };
        let eltype = match m.elem {
            Type::Float(FloatKind::F16) => "f16",
            Type::Float(FloatKind::F32) if frag == "c" => "f32",
            Type::Float(FloatKind::F32) => "tf32",
            Type::Float(FloatKind::F64) => "f64",
            Type::Integer { signedness: Signed, width: 8 } => "s8",
            Type::Integer { signedness: Unsigned, width: 8 } => "u8",
            Type::Integer { signedness: Signless, width: 32 } => "s32",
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
    fn llvm(&self) -> Option<Type<'static>> {
        let (e, n) = self.parts()?;
        if e == "f64" && n == 1 {
            return Some(Type::Float(mlircontext::FloatKind::F64));
        }
        let fields: Vec<&str> = core::iter::repeat_n(e, n).collect();
        Some(Cursor::fixed_type(&format!("!llvm.struct<({})>", fields.join(", "))))
    }
}

/// `!gpu.mma_matrix` 转成的 llvm 类型（同上游 `convertMMAToLLVMType`）
pub(in crate::passes::conversions) fn mma_llvm_type(ty: &Type<'_>) -> Option<Type<'static>> {
    Mma::of(ty)?.llvm()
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

fn nvvm_attr(name: &str, v: &str) -> Attribute<'static> {
    Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::from(format!("nvvm.{name}")), body: Some(Str::from(format!("<{v}>"))), params: Vec::new() }), ty: None }
}

fn i32_attr(v: i64) -> Attribute<'static> {
    Attribute::of_int(v.into(), I32)
}

fn layout(transpose: bool) -> Attribute<'static> {
    nvvm_attr("mma_layout", if transpose { "col" } else { "row" })
}

/// 结构体的字段个数（不是结构体：`None`）
fn field_count(ty: &Type<'_>) -> Option<usize> {
    literal_struct_fields(ty).map(|f| f.len())
}

/// 字面、不 packed 的 `!llvm.struct<(..)>` 的字段类型
fn literal_struct_fields(ty: &Type<'_>) -> Option<Vec<Type<'static>>> {
    ty.llvm_struct_fields().filter(|s| s.name.is_none() && !s.packed)?.fields
}

/// 结构体的字段类型
fn field_type(ty: &Type<'_>) -> Type<'static> {
    literal_struct_fields(ty).and_then(|f| f.into_iter().next()).unwrap_or(Type::NoneType)
}

/// 把转换后的片段 `v`（结构体）拆成标量；不是结构体就是它自己
fn unpack(rw: &mut Rewriter<'_, '_>, v: ValueId, op: OpId, out: &mut Vec<ValueId>) {
    let ty = rw.ty_of(v);
    let Some(n) = field_count(&ty) else {
        out.push(v);
        return;
    };
    let ft = field_type(&ty);
    for i in 0..n {
        let h_res = rw.ssa().interners().legacy_ty(&ft);
        out.push(Cast::make(rw, op, &llvm::ExtractValueOp { container: v, position: positions(&[i as i64]), res: h_res, ..Default::default() }));
    }
}

struct Load(LlvmTypes);

impl<'a> Rule<'a> for Load {
    type Root = gpu::SubgroupMmaLoadMatrixOp;

    fn rewrite(&self, r: &gpu::SubgroupMmaLoadMatrixOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(t) = Mma::of(rw.ssa().interners().legacy_type(r.res)) else { return false };
        let (Some((m, n, k)), Some(res)) = (mnk(&t), t.llvm()) else { return false };
        let Some(ptr) = element_ptr(rw, &self.0, r.src_memref, &r.indices, 0, op) else { return false };
        let stride = Cast::make(rw, op, &llvm::ConstantOp { value: r.lead_dimension.clone(), res: rw.ssa().interners().legacy_ty(&I32), ..Default::default() });
        let v = Cast::make(
            rw,
            op,
            &nvvm::WMMALoadOp {
                ptr,
                stride,
                m: i32_attr(m),
                n: i32_attr(n),
                k: i32_attr(k),
                layout: layout(r.transpose),
                eltype: nvvm_attr("mma_type", t.eltype),
                frag: nvvm_attr("mma_frag", t.frag),
                res: rw.ssa().interners().legacy_ty(&res),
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
        let src_ty = rw.ty_of(r.src);
        let Some(t) = Mma::of(&src_ty) else { return false };
        let Some(k) = infer_k(t.rows, t.cols, t.eltype) else { return false };
        let src = Cast::operand(rw, &self.0, r.src, op);
        let mut args = Vec::new();
        unpack(rw, src, op, &mut args);
        let Some(ptr) = element_ptr(rw, &self.0, r.dst_memref, &r.indices, 0, op) else { return false };
        let stride = Cast::make(rw, op, &llvm::ConstantOp { value: r.lead_dimension.clone(), res: rw.ssa().interners().legacy_ty(&I32), ..Default::default() });
        rw.create(
            &nvvm::WMMAStoreOp {
                ptr,
                m: i32_attr(t.rows),
                n: i32_attr(t.cols),
                k: i32_attr(k),
                layout: layout(r.transpose),
                eltype: nvvm_attr("mma_type", t.eltype),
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
        let (at, bt, ct) = (rw.ty_of(r.op_a), rw.ty_of(r.op_b), rw.ty_of(r.op_c));
        let (Some(a), Some(b), Some(c)) = (Mma::of(&at), Mma::of(&bt), Mma::of(&ct)) else { return false };
        if a.eltype != b.eltype {
            return false;
        }
        let mut args = Vec::new();
        for v in [r.op_a, r.op_b, r.op_c] {
            let v = Cast::operand(rw, &self.0, v, op);
            unpack(rw, v, op, &mut args);
        }
        let Some(res) = c.llvm() else { return false };
        let v = Cast::make(
            rw,
            op,
            &nvvm::WMMAMmaOp {
                m: i32_attr(c.rows),
                n: i32_attr(c.cols),
                k: i32_attr(a.cols),
                layout_a: layout(r.a_transpose),
                layout_b: layout(r.b_transpose),
                eltype_a: nvvm_attr("mma_type", a.eltype),
                eltype_b: nvvm_attr("mma_type", c.eltype),
                args,
                res: rw.ssa().interners().legacy_ty(&res),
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
        let Some(st) = Mma::of(rw.ssa().interners().legacy_type(r.res)).and_then(|t| t.llvm()) else { return false };
        let mut cst = Cast::operand(rw, &self.0, r.value, op);
        let Some(n) = field_count(&st) else {
            Cast::replace(rw, op, &[cst]);
            return true;
        };
        let ft = field_type(&st);
        if let Some(lanes) = VectorType::try_from(&ft).ok().and_then(|_| ft.static_shape()?.first().copied()) {
            let mut v = Cast::make(rw, op, &llvm::PoisonOp { res: rw.ssa().interners().legacy_ty(&ft), ..Default::default() });
            for i in 0..lanes {
                let idx = Cast::make(rw, op, &llvm::ConstantOp { value: i32_attr(i), res: rw.ssa().interners().legacy_ty(&I32), ..Default::default() });
                let h_res = rw.ssa().interners().legacy_ty(&ft);
                v = Cast::make(rw, op, &llvm::InsertElementOp { vector: v, value: cst, position: idx, res: h_res, ..Default::default() });
            }
            cst = v;
        }
        let mut m = Cast::make(rw, op, &llvm::PoisonOp { res: rw.ssa().interners().legacy_ty(&st), ..Default::default() });
        for i in 0..n {
            let h_res = rw.ssa().interners().legacy_ty(&st);
            m = Cast::make(rw, op, &llvm::InsertValueOp { container: m, value: cst, position: positions(&[i as i64]), res: h_res, ..Default::default() });
        }
        Cast::replace(rw, op, &[m]);
        true
    }
}

/// 标量（或向量）上的逐元素运算（同上游 `createScalarOp`）
fn scalar_op(rw: &mut Rewriter<'_, '_>, kind: &str, a: ValueId, b: ValueId, op: OpId) -> Option<ValueId> {
    let ty = rw.ty_of(a);
    Some(match kind {
        "addf" => {
            let h_res = rw.ssa().interners().legacy_ty(&ty);
            Cast::make(rw, op, &llvm::FAddOp { lhs: a, rhs: b, res: h_res, ..Default::default() })
        }
        "mulf" => {
            let h_res = rw.ssa().interners().legacy_ty(&ty);
            Cast::make(rw, op, &llvm::FMulOp { lhs: a, rhs: b, res: h_res, ..Default::default() })
        }
        "divf" => {
            let h_res = rw.ssa().interners().legacy_ty(&ty);
            Cast::make(rw, op, &llvm::FDivOp { lhs: a, rhs: b, res: h_res, ..Default::default() })
        }
        "maxf" | "minf" => {
            // 向量时比较结果是同形状的 i1 向量
            let (i1, et) = match ty.shape() {
                Some(_) => (ty.with_element(Type::int(1)), ty.element_type().clone()),
                None => (Type::int(1), ty.clone()),
            };
            let pred = if kind == "minf" { FCmpPredicate::Olt } else { FCmpPredicate::Ogt };
            let h_res = rw.ssa().interners().legacy_ty(&i1);
            let cmp = Cast::make(rw, op, &llvm::FCmpOp { lhs: a, rhs: b, predicate: pred, res: h_res, ..Default::default() });
            let h_res = rw.ssa().interners().legacy_ty(&ty);
            let sel = Cast::make(rw, op, &llvm::SelectOp { condition: cmp, true_value: a, false_value: b, res: h_res, ..Default::default() });
            let h_res = rw.ssa().interners().legacy_ty(&i1);
            let uno = Cast::make(rw, op, &llvm::FCmpOp { lhs: a, rhs: b, predicate: FCmpPredicate::Uno, res: h_res, ..Default::default() });
            let Type::Float(kind @ (FloatKind::F16 | FloatKind::BF16 | FloatKind::F32 | FloatKind::F64)) = et else { return None };
            let nan = Cast::make(rw, op, &llvm::ConstantOp { value: Attribute::from_float(ApFloat::nan(kind), et), res: rw.ssa().interners().legacy_ty(&ty), ..Default::default() });
            let h_res = rw.ssa().interners().legacy_ty(&ty);
            Cast::make(rw, op, &llvm::SelectOp { condition: uno, true_value: nan, false_value: sel, res: h_res, ..Default::default() })
        }
        _ => return None,
    })
}

struct Elementwise(LlvmTypes);

impl<'a> Rule<'a> for Elementwise {
    type Root = gpu::SubgroupMmaElementwiseOp;

    fn rewrite(&self, r: &gpu::SubgroupMmaElementwiseOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let kind = r.op_type.inner().and_then(|s| s.rsplit(' ').next()).unwrap_or("").to_owned();
        if !matches!(kind.as_str(), "addf" | "mulf" | "divf" | "maxf" | "minf") || r.args.len() != 2 {
            return false;
        }
        let Some(st) = Mma::of(rw.ssa().interners().legacy_type(r.res)).and_then(|t| t.llvm()) else { return false };
        let args: Vec<ValueId> = r.args.iter().map(|&v| Cast::operand(rw, &self.0, v, op)).collect();
        let Some(n) = field_count(&st) else {
            let Some(v) = scalar_op(rw, &kind, args[0], args[1], op) else { return false };
            Cast::replace(rw, op, &[v]);
            return true;
        };
        let ft = field_type(&st);
        let mut m = Cast::make(rw, op, &llvm::PoisonOp { res: rw.ssa().interners().legacy_ty(&st), ..Default::default() });
        for i in 0..n {
            let h_res = rw.ssa().interners().legacy_ty(&ft);
            let parts: Vec<ValueId> = args.iter().map(|&a| Cast::make(rw, op, &llvm::ExtractValueOp { container: a, position: positions(&[i as i64]), res: h_res, ..Default::default() })).collect();
            let Some(v) = scalar_op(rw, &kind, parts[0], parts[1], op) else { return false };
            let h_res = rw.ssa().interners().legacy_ty(&st);
            m = Cast::make(rw, op, &llvm::InsertValueOp { container: m, value: v, position: positions(&[i as i64]), res: h_res, ..Default::default() });
        }
        Cast::replace(rw, op, &[m]);
        true
    }
}
