//! gpu 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `GPUBase.td`、`GPUOps.td`。报错同上游。

#![allow(non_camel_case_types)]

use alloc::string::String;

use mlircontext::{Attr, AttrData, AttrTrait, Interners, Ty, TypeData};

use crate::{AffineMap, Body, Constraint, Printer};
use crate::shaped::Shaped;
use crate::traits::type_constraint;

/// 类型是 `!gpu.<name>`（`gpu.mma_matrix` 带参数，只看名字）
fn is_gpu(itn: &Interners, ty: Ty, name: &str) -> bool {
    Body::name_ty(itn, ty).and_then(|n| n.strip_prefix("gpu.")) == Some(name)
}

/// 元素是 i8 / i32 / f16 / f32 / f64（`GPU_MMAMemRef` 与 `gpu.subgroup_mma_store_matrix` 的源用）
fn mma_scalar(itn: &Interners, t: Ty) -> bool {
    matches!(itn.ty_data(t), TypeData::Integer { width: 8 | 32, signedness: mlircontext::Signedness::Signless })
        || matches!(itn.ty_data(t), TypeData::Float(mlircontext::FloatKind::F16 | mlircontext::FloatKind::F32 | mlircontext::FloatKind::F64))
}

type_constraint!(GPU_AsyncToken, "async token type", |itn, t| is_gpu(itn, t, "async.token"));

type_constraint!(GPU_SparseSpMatHandle, "sparse matrix handle type", |itn, t| is_gpu(itn, t, "sparse.spmat_handle"));

type_constraint!(GPU_SparseDnTensorHandle, "dense tensor handle type", |itn, t| is_gpu(itn, t, "sparse.dntensor_handle"));

type_constraint!(GPU_SparseSpGEMMOpHandle, "SpGEMM operation handle type", |itn, t| is_gpu(itn, t, "sparse.spgemmop_handle"));

type_constraint!(GPU_MMAMatrix, "MMAMatrix type", |itn, t| is_gpu(itn, t, "mma_matrix"));

type_constraint!(GPU_NamedBarrier, "named barrier type", |itn, t| is_gpu(itn, t, "named_barrier"));

type_constraint!(
    GPU_MMAMemRef,
    "memref of 8-bit signless integer or 32-bit signless integer or 16-bit float or 32-bit float or 64-bit float or vector of 8-bit signless integer or 32-bit signless integer or 16-bit float or 32-bit float or 64-bit float values of ranks 1 values",
    |itn, t| Shaped::memref(t, itn).is_some_and(|m| {
        let e = m.elem;
        mma_scalar(itn, e) || Shaped::vector(e, itn).is_some_and(|v| v.rank() == Some(1) && mma_scalar(itn, v.elem))
    })
);

type_constraint!(AnyIntegerOrFloat, "Integer or Float", |itn, t| matches!(itn.ty_data(t), TypeData::Integer { .. } | TypeData::Float(_)));

type_constraint!(GPU_DynamicSharedMemRef, "1D memref of 8-bit signless integer values", |itn, t| Shaped::memref(t, itn)
    .is_some_and(|m| m.rank() == Some(1) && matches!(itn.ty_data(m.elem), TypeData::Integer { width: 8, signedness: mlircontext::Signedness::Signless })));

type_constraint!(GPU_PrintfArg, "integer or index or floating-point", |itn, t| matches!(itn.ty_data(t), TypeData::Integer { .. } | TypeData::Index | TypeData::Float(_)));

type_constraint!(
    GPU_MMAStoreSrc,
    "gpu.mma_matrix of 8-bit signed integer or 8-bit unsigned integer or 32-bit signless integer or 16-bit float or 32-bit float or 64-bit float values",
    |itn, t| is_gpu(itn, t, "mma_matrix")
);

/// `GpuAllocSymbols(symbol_operands, memref)`：符号操作数个数等于布局的符号数（`AllocOp::verify`；报错同上游，不带个数）
pub struct GpuAllocSymbols;

impl Constraint<(&[Ty], Ty)> for GpuAllocSymbols {
    fn check(itn: &Interners, (symbols, ty): (&[Ty], Ty)) -> Result<(), crate::VerifyMsg> {
        let Some(m) = Shaped::memref(ty, itn) else { return Ok(()) };
        let want = m.layout(itn).filter(|&l| !Body::is_identity_map(itn, l)).and_then(|l| AffineMap::of(l, itn)).map_or(0, |map| map.syms as usize);
        if symbols.len() != want {
            return Err(String::from("symbol operand count does not equal memref symbol count").into());
        }
        Ok(())
    }
}

/// `NamedBarrierScope(named_barrier, scope)`：带命名屏障时作用域须是 workgroup（缺省即 workgroup；`BarrierOp::verify`）
pub struct NamedBarrierScope;

impl Constraint<(&[Ty], &Option<Attr>)> for NamedBarrierScope {
    fn check(itn: &Interners, (named, &scope): (&[Ty], &Option<Attr>)) -> Result<(), crate::VerifyMsg> {
        if !named.is_empty() && scope.is_some_and(|s| !Printer::attr_text(itn, s).contains("workgroup")) {
            return Err(String::from("named barriers require workgroup scope").into());
        }
        Ok(())
    }
}

/// `MemcpyCompatible(dst, src)`：元素类型相同、形状相容（`MemcpyOp::verify`）
pub struct MemcpyCompatible;

impl Constraint<(Ty, Ty)> for MemcpyCompatible {
    fn check(itn: &Interners, (dst, src): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let (Some(d), Some(s)) = (Shaped::memref(dst, itn), Shaped::memref(src, itn)) else { return Ok(()) };
        if d.elem != s.elem {
            return Err(String::from("arguments have incompatible element type").into());
        }
        if let (Some(a), Some(b)) = (d.shape, s.shape)
            && (a.len() != b.len() || a.iter().zip(b).any(|(x, y)| !matches!(x, mlircontext::Dim::Dynamic) && !matches!(y, mlircontext::Dim::Dynamic) && x != y))
        {
            return Err(String::from("arguments have incompatible shape").into());
        }
        Ok(())
    }
}

/// `!gpu.mma_matrix<.., "XOp">` 的操作数种类
fn mma_operand(itn: &Interners, t: Ty) -> Option<String> {
    crate::dialects::gpu::MmaMatrix::of(t, itn).map(|m| m.operand)
}

/// 最内维步长为 1（上游 `isLastDimUnitStride`；无秩、取不到步长的不算）
fn last_dim_unit_stride(itn: &Interners, t: Ty) -> bool {
    Shaped::memref(t, itn).and_then(|m| m.strides_and_offset(itn)).is_some_and(|(s, _)| s.last().is_none_or(|&x| x == 1))
}

/// `MmaLoad(src_memref, res)`（`SubgroupMmaLoadMatrixOp::verify`）
pub struct MmaLoad;

impl Constraint<(Ty, Ty)> for MmaLoad {
    fn check(itn: &Interners, (src, res): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        if !last_dim_unit_stride(itn, src) {
            return Err(crate::VerifyMsg::plain("expected source memref most minor dim must have unit stride"));
        }
        if !matches!(mma_operand(itn, res).as_deref(), Some("AOp" | "BOp" | "COp")) {
            return Err(crate::VerifyMsg::plain("only AOp, BOp and COp can be loaded"));
        }
        Ok(())
    }
}

/// `MmaStore(src, dst_memref)`（`SubgroupMmaStoreMatrixOp::verify`）
pub struct MmaStore;

impl Constraint<(Ty, Ty)> for MmaStore {
    fn check(itn: &Interners, (src, dst): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        if !last_dim_unit_stride(itn, dst) {
            return Err(crate::VerifyMsg::plain("expected destination memref most minor dim must have unit stride"));
        }
        if mma_operand(itn, src).as_deref() != Some("COp") {
            return Err(crate::VerifyMsg::plain("expected the operand matrix being stored to have 'COp' operand type"));
        }
        Ok(())
    }
}

/// `GPUObjectArrayAttr`：`#gpu.object<..>` 的数组（`CompilationAttrs.td`，`TypedArrayAttrBase<GPU_ObjectAttr, ..>`）
pub struct GPUObjectArrayAttr;

impl crate::AttrConstraint for GPUObjectArrayAttr {
    fn holds(itn: &Interners, a: Attr) -> bool {
        let AttrData::Array(xs) = itn.attr_data(a) else { return false };
        xs.iter().all(|&x| Body::name(itn, x) == Some("gpu.object"))
    }

    fn summary() -> String {
        String::from("an array of GPU object attributes")
    }
}
