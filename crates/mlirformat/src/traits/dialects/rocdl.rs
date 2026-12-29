//! rocdl 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `ROCDLOps.td`。报错同上游。

#![allow(non_camel_case_types)]

use alloc::string::String;

use mlircontext::{Attr, AttrData, AttrTrait, Context, Ty, TypeTrait};

use crate::dialects::llvm::LlvmStruct;

use crate::{AttrConstraint, AttrField, TypeConstraint};
use crate::dialects::rocdl::{CachePolicy, Gfx12AtomicCachePolicy, Gfx12CachePolicy, Gfx942CachePolicy, PreGfx12CachePolicy};

/// `permlane16.swap` / `permlane32.swap` 的结果：`!llvm.struct<(i32, i32)>`（summary 逐字同上游，少两个空格）
#[allow(non_camel_case_types)]
pub struct ROCDL_I32PairStruct;

impl TypeConstraint for ROCDL_I32PairStruct {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        LlvmStruct::of(ty, ctx).is_some_and(|s| s.name.is_none() && !s.packed && s.fields.as_deref() == Some(&[Ty::I32, Ty::I32]))
    }

    fn summary() -> String {
        String::from("LLVM dialect-compatible struct of 32-bit signless integerand32-bit signless integer")
    }
}

/// 缓存策略属性字段：要查的就是包着的属性
impl AttrField for CachePolicy {
    fn attr(&self) -> Option<Attr> {
        Some(self.0)
    }
}

/// 32 位整数形式的缓存策略（ODS `ROCDL_CachePolicyAttrOf` 总是收）
fn raw_policy(ctx: &Context, a: Attr) -> bool {
    matches!(ctx.attr_data(a), AttrData::Int { ty, .. } | AttrData::WideInt { ty, .. } if ty.is_none_or(|t| t == Ty::I32))
}

/// `ROCDL_PreGfx12CachePolicyCompatAttr`
#[allow(non_camel_case_types)]
pub struct ROCDL_PreGfx12CachePolicyCompatAttr;

impl AttrConstraint for ROCDL_PreGfx12CachePolicyCompatAttr {
    fn holds(ctx: &Context, a: Attr) -> bool {
        raw_policy(ctx, a) || PreGfx12CachePolicy::of(a, ctx).is_some() || Gfx942CachePolicy::of(a, ctx).is_some()
    }

    fn summary() -> String {
        String::from("pre-gfx12 or gfx942 AMDGPU cache policy attribute")
    }
}

/// `ROCDL_Gfx12NonAtomicCachePolicyCompatAttr`
#[allow(non_camel_case_types)]
pub struct ROCDL_Gfx12NonAtomicCachePolicyCompatAttr;

impl AttrConstraint for ROCDL_Gfx12NonAtomicCachePolicyCompatAttr {
    fn holds(ctx: &Context, a: Attr) -> bool {
        raw_policy(ctx, a) || Gfx12CachePolicy::of(a, ctx).is_some()
    }

    fn summary() -> String {
        String::from("gfx12 non-atomic AMDGPU cache policy attribute")
    }
}

/// `ROCDL_NonAtomicBufferCachePolicyCompatAttr`
#[allow(non_camel_case_types)]
pub struct ROCDL_NonAtomicBufferCachePolicyCompatAttr;

impl AttrConstraint for ROCDL_NonAtomicBufferCachePolicyCompatAttr {
    fn holds(ctx: &Context, a: Attr) -> bool {
        raw_policy(ctx, a) || PreGfx12CachePolicy::of(a, ctx).is_some() || Gfx942CachePolicy::of(a, ctx).is_some() || Gfx12CachePolicy::of(a, ctx).is_some()
    }

    fn summary() -> String {
        String::from("non-atomic AMDGPU buffer cache policy attribute")
    }
}

/// `ROCDL_AtomicBufferCachePolicyCompatAttr`
#[allow(non_camel_case_types)]
pub struct ROCDL_AtomicBufferCachePolicyCompatAttr;

impl AttrConstraint for ROCDL_AtomicBufferCachePolicyCompatAttr {
    fn holds(ctx: &Context, a: Attr) -> bool {
        raw_policy(ctx, a) || PreGfx12CachePolicy::of(a, ctx).is_some() || Gfx942CachePolicy::of(a, ctx).is_some() || Gfx12AtomicCachePolicy::of(a, ctx).is_some()
    }

    fn summary() -> String {
        String::from("atomic AMDGPU buffer cache policy attribute")
    }
}
