//! gpu 方言自己的类型约束（`GPUBase.td` / `GPUOps.td`），写在各 op 的 `traits(..)` 里（SPEC 6.4）。summary 照上游。

use alloc::string::String;

use mlircontext::{MemRefType, ShapedType as _, Type};

/// 类型是 `!gpu.<name>`（`gpu.mma_matrix` 带参数，只看名字）
fn is_gpu(ty: &Type<'_>, name: &str) -> bool {
    matches!(ty, Type::Extended(e) if e.name.strip_prefix("gpu.") == Some(name))
}

/// 类型约束：名字、summary、判定
macro_rules! gpu_type {
    ($name:ident, $summary:literal, |$t:ident| $holds:expr) => {
        #[allow(non_camel_case_types)]
        pub struct $name;

        impl crate::TypeConstraint for $name {
            fn holds($t: &Type<'_>) -> bool {
                $holds
            }

            fn summary() -> String {
                String::from($summary)
            }
        }
    };
}

/// 元素是 i8 / i32 / f16 / f32 / f64（`GPU_MMAMemRef` 与 `gpu.subgroup_mma_store_matrix` 的源用）
fn mma_scalar(t: &Type<'_>) -> bool {
    matches!(t, Type::Integer { width: 8 | 32, signedness: mlircontext::Signedness::Signless })
        || matches!(t, Type::Float(mlircontext::FloatKind::F16 | mlircontext::FloatKind::F32 | mlircontext::FloatKind::F64))
}

gpu_type!(GPU_AsyncToken, "async token type", |t| is_gpu(t, "async.token"));
gpu_type!(GPU_SparseSpMatHandle, "sparse matrix handle type", |t| is_gpu(t, "sparse.spmat_handle"));
gpu_type!(GPU_SparseDnTensorHandle, "dense tensor handle type", |t| is_gpu(t, "sparse.dntensor_handle"));
gpu_type!(GPU_SparseSpGEMMOpHandle, "SpGEMM operation handle type", |t| is_gpu(t, "sparse.spgemmop_handle"));
gpu_type!(GPU_MMAMatrix, "MMAMatrix type", |t| is_gpu(t, "mma_matrix"));
gpu_type!(GPU_NamedBarrier, "named barrier type", |t| is_gpu(t, "named_barrier"));
gpu_type!(
    GPU_MMAMemRef,
    "memref of 8-bit signless integer or 32-bit signless integer or 16-bit float or 32-bit float or 64-bit float or vector of 8-bit signless integer or 32-bit signless integer or 16-bit float or 32-bit float or 64-bit float values of ranks 1 values",
    |t| MemRefType::try_from(t).is_ok_and(|m| {
        let e = m.elem();
        mma_scalar(e) || mlircontext::VectorType::try_from(e).is_ok_and(|v| v.rank() == Some(1) && mma_scalar(v.elem()))
    })
);
gpu_type!(AnyUnrankedMemRef, "unranked.memref of any non-token type values", |t| MemRefType::try_from(t).is_ok_and(|m| m.rank().is_none()));
gpu_type!(AnyIntegerOrFloat, "Integer or Float", |t| matches!(t, Type::Integer { .. } | Type::Float(_)));
gpu_type!(GPU_DynamicSharedMemRef, "1D memref of 8-bit signless integer values", |t| MemRefType::try_from(t)
    .is_ok_and(|m| m.rank() == Some(1) && matches!(m.elem(), Type::Integer { width: 8, signedness: mlircontext::Signedness::Signless })));
gpu_type!(GPU_PrintfArg, "integer or index or floating-point", |t| matches!(t, Type::Integer { .. } | Type::Index | Type::Float(_)));
gpu_type!(
    GPU_MMAStoreSrc,
    "gpu.mma_matrix of 8-bit signed integer or 8-bit unsigned integer or 32-bit signless integer or 16-bit float or 32-bit float or 64-bit float values",
    |t| is_gpu(t, "mma_matrix")
);

// ---- 上游手写的 verify()（`GPUDialect.cpp`） ----

use alloc::format;
use alloc::vec::Vec;

use mlircontext::{Attribute, Context, OpId, Traits, ValueId};

use crate::{Constraint, SsaCfg};

/// `GpuAllocSymbols(symbol_operands, memref)`：符号操作数个数等于布局的符号数（`AllocOp::verify`；报错同上游，不带个数）
pub struct GpuAllocSymbols;

impl Constraint<(&Vec<ValueId>, &Type<'static>)> for GpuAllocSymbols {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (symbols, ty): (&Vec<ValueId>, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let Ok(m) = MemRefType::try_from(ty) else { return Ok(()) };
        let want = m.layout().filter(|l| !l.is_identity_map()).and_then(|l| mlircontext::AffineMap::try_from(l).ok()).map_or(0, |map| map.syms as usize);
        if symbols.len() != want {
            return Err(String::from("symbol operand count does not equal memref symbol count").into());
        }
        Ok(())
    }
}

/// `NamedBarrierScope(named_barrier, scope)`：带命名屏障时作用域须是 workgroup（缺省即 workgroup；`BarrierOp::verify`）
pub struct NamedBarrierScope;

impl Constraint<(&Vec<ValueId>, &Option<Attribute<'static>>)> for NamedBarrierScope {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (named, scope): (&Vec<ValueId>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        if !named.is_empty() && scope.as_ref().is_some_and(|s| !format!("{s}").contains("workgroup")) {
            return Err(String::from("named barriers require workgroup scope").into());
        }
        Ok(())
    }
}

/// `DynamicSharedMemory(result_memref)`：在有符号表的 op 里；地址空间 workgroup；形状不是静态的（`DynamicSharedMemoryOp::verify`）
pub struct DynamicSharedMemory;

impl Constraint<(&Type<'static>,)> for DynamicSharedMemory {
    fn check(ctx: &Context, ssa: &SsaCfg<'_>, op: OpId, (ty,): (&Type<'static>,)) -> Result<(), crate::VerifyMsg> {
        let mut at = ssa.op(op).parent_op();
        let mut in_table = false;
        while let Some(p) = at {
            if ctx.has_trait(ssa.op(p).data(), Traits::SYMBOL_TABLE) {
                in_table = true;
                break;
            }
            at = ssa.op(p).parent_op();
        }
        if !in_table {
            return Err(String::from("must be inside an op with symbol table").into());
        }
        let Ok(m) = MemRefType::try_from(ty) else { return Ok(()) };
        if !m.memory_space().is_some_and(|s| format!("{s}").contains("workgroup")) {
            return Err(String::from("address space must be address_space<workgroup>").into());
        }
        if m.shape().is_some_and(|d| d.iter().all(|x| !matches!(x, mlircontext::Dim::Dynamic))) {
            return Err(String::from("result memref type must be memref<?xi8, #gpu.address_space<workgroup>>").into());
        }
        Ok(())
    }
}

/// `MemcpyCompatible(dst, src)`：元素类型相同、形状相容（`MemcpyOp::verify`）
pub struct MemcpyCompatible;

impl Constraint<(&ValueId, &ValueId)> for MemcpyCompatible {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (dst, src): (&ValueId, &ValueId)) -> Result<(), crate::VerifyMsg> {
        let (Ok(d), Ok(s)) = (MemRefType::try_from(ssa.value(*dst).ty()), MemRefType::try_from(ssa.value(*src).ty())) else { return Ok(()) };
        if d.elem() != s.elem() {
            return Err(String::from("arguments have incompatible element type").into());
        }
        if let (Some(a), Some(b)) = (d.shape(), s.shape())
            && (a.len() != b.len() || a.iter().zip(b).any(|(x, y)| !matches!(x, mlircontext::Dim::Dynamic) && !matches!(y, mlircontext::Dim::Dynamic) && x != y))
        {
            return Err(String::from("arguments have incompatible shape").into());
        }
        Ok(())
    }
}

/// `GpuReturn(operands)`：个数、类型同所在 `gpu.func` 的结果（`gpu::ReturnOp::verify`）
pub struct GpuReturn;

impl Constraint<(&Vec<ValueId>,)> for GpuReturn {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (operands,): (&Vec<ValueId>,)) -> Result<(), crate::VerifyMsg> {
        let Some(f) = ssa.op(op).parent_op().and_then(|p| ssa.op(p).get::<super::Func>()) else { return Ok(()) };
        let Type::Function(ft) = &f.function_type else { return Ok(()) };
        let results = &ft.results;
        if results.len() != operands.len() {
            return Err(format!("expected {} result operands", results.len()).into());
        }
        for (i, (t, &v)) in results.iter().zip(operands).enumerate() {
            if ssa.value(v).ty() != t {
                return Err(format!("unexpected type `{}' for operand #{i}", ssa.value(v).ty()).into());
            }
        }
        Ok(())
    }
}

/// `!gpu.mma_matrix<.., "XOp">` 的操作数种类
fn mma_operand(t: &Type<'_>) -> Option<String> {
    let Type::Extended(e) = t else { return None };
    let b = e.body.as_deref()?;
    let s = b.find('"')? + 1;
    let n = b[s..].find('"')?;
    Some(String::from(&b[s..s + n]))
}

/// 最内维步长为 1（上游 `isLastDimUnitStride`；无秩、取不到步长的不算）
fn last_dim_unit_stride(t: &Type<'_>) -> bool {
    MemRefType::try_from(t).ok().and_then(|m| m.strides_and_offset()).is_some_and(|(s, _)| s.last().is_none_or(|&x| x == 1))
}

/// `MmaLoad(src_memref, res)`（`SubgroupMmaLoadMatrixOp::verify`）
pub struct MmaLoad;

impl Constraint<(&ValueId, &Type<'static>)> for MmaLoad {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (src, res): (&ValueId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        if !last_dim_unit_stride(ssa.value(*src).ty()) {
            return Err(crate::VerifyMsg::plain("expected source memref most minor dim must have unit stride"));
        }
        if !matches!(mma_operand(res).as_deref(), Some("AOp" | "BOp" | "COp")) {
            return Err(crate::VerifyMsg::plain("only AOp, BOp and COp can be loaded"));
        }
        Ok(())
    }
}

/// `MmaStore(src, dst_memref)`（`SubgroupMmaStoreMatrixOp::verify`）
pub struct MmaStore;

impl Constraint<(&ValueId, &ValueId)> for MmaStore {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (src, dst): (&ValueId, &ValueId)) -> Result<(), crate::VerifyMsg> {
        if !last_dim_unit_stride(ssa.value(*dst).ty()) {
            return Err(crate::VerifyMsg::plain("expected destination memref most minor dim must have unit stride"));
        }
        if mma_operand(ssa.value(*src).ty()).as_deref() != Some("COp") {
            return Err(crate::VerifyMsg::plain("expected the operand matrix being stored to have 'COp' operand type"));
        }
        Ok(())
    }
}

/// `GPUObjectArrayAttr`：`#gpu.object<..>` 的数组（`CompilationAttrs.td`，`TypedArrayAttrBase<GPU_ObjectAttr, ..>`）
pub struct GPUObjectArrayAttr;

impl crate::AttrConstraint for GPUObjectArrayAttr {
    fn holds(a: &Attribute<'_>) -> bool {
        let Attribute::Array(xs) = a else { return false };
        xs.iter().all(|x| matches!(x, Attribute::Extended { ext, .. } if &*ext.name == "gpu.object"))
    }

    fn summary() -> String {
        String::from("an array of GPU object attributes")
    }
}
