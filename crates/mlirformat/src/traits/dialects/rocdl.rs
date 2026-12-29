//! rocdl 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `ROCDLOps.td`。报错同上游。

#![allow(non_camel_case_types)]

use alloc::string::String;

use mlircontext::{Attr, AttrData, Interners, Ty};

use crate::{AttrConstraint, AttrField, Body, TypeConstraint};
use crate::dialects::rocdl::CachePolicy;

/// `permlane16.swap` / `permlane32.swap` 的结果：`!llvm.struct<(i32, i32)>`（summary 逐字同上游，少两个空格）
#[allow(non_camel_case_types)]
pub struct ROCDL_I32PairStruct;

impl TypeConstraint for ROCDL_I32PairStruct {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        Body::of_ty(itn, ty, "llvm.struct").is_some_and(|b| b.chars().filter(|c| !c.is_whitespace()).eq("<(i32,i32)>".chars()))
    }

    fn summary() -> String {
        String::from("LLVM dialect-compatible struct of 32-bit signless integerand32-bit signless integer")
    }
}

/// `RocdlSchedGroupMaskAttr`（`#rocdl<sched_group_mask ..>`）
#[allow(non_camel_case_types)]
pub struct RocdlSchedGroupMaskAttr;

impl AttrConstraint for RocdlSchedGroupMaskAttr {
    fn holds(itn: &Interners, a: Attr) -> bool {
        Body::name(itn, a) == Some("rocdl.sched_group_mask") || Body::text(itn, a).is_some_and(|b| b.starts_with("<sched_group_mask"))
    }

    fn summary() -> String {
        String::from("instruction type mask for scheduling barriers")
    }
}

/// 缓存策略属性字段：要查的就是包着的属性
impl AttrField for CachePolicy {
    fn attr(&self) -> Option<Attr> {
        Some(self.0)
    }
}

/// 缓存策略属性（ODS `ROCDL_CachePolicyAttrOf`）：`I32Attr`，或助记符在 `allowed` 里的 `#rocdl<族 标志>`
fn policy(itn: &Interners, allowed: &[&str], a: Attr) -> bool {
    match itn.attr_data(a) {
        AttrData::Int { ty, .. } | AttrData::WideInt { ty, .. } => ty.is_none_or(|t| t == Ty::I32),
        AttrData::Extended { ty: None, .. } => Body::of(itn, a, "rocdl").is_some_and(|body| {
            let inner = body.strip_prefix('<').unwrap_or(body);
            allowed.iter().any(|m| inner.split(' ').next() == Some(m))
        }),
        _ => false,
    }
}

/// `ROCDL_PreGfx12CachePolicyCompatAttr`
#[allow(non_camel_case_types)]
pub struct ROCDL_PreGfx12CachePolicyCompatAttr;

impl AttrConstraint for ROCDL_PreGfx12CachePolicyCompatAttr {
    fn holds(itn: &Interners, a: Attr) -> bool {
        policy(itn, &["pre_gfx12_cache_policy", "gfx942_cache_policy"], a)
    }

    fn summary() -> String {
        String::from("pre-gfx12 or gfx942 AMDGPU cache policy attribute")
    }
}

/// `ROCDL_Gfx12NonAtomicCachePolicyCompatAttr`
#[allow(non_camel_case_types)]
pub struct ROCDL_Gfx12NonAtomicCachePolicyCompatAttr;

impl AttrConstraint for ROCDL_Gfx12NonAtomicCachePolicyCompatAttr {
    fn holds(itn: &Interners, a: Attr) -> bool {
        policy(itn, &["gfx12_cache_policy"], a)
    }

    fn summary() -> String {
        String::from("gfx12 non-atomic AMDGPU cache policy attribute")
    }
}

/// `ROCDL_NonAtomicBufferCachePolicyCompatAttr`
#[allow(non_camel_case_types)]
pub struct ROCDL_NonAtomicBufferCachePolicyCompatAttr;

impl AttrConstraint for ROCDL_NonAtomicBufferCachePolicyCompatAttr {
    fn holds(itn: &Interners, a: Attr) -> bool {
        policy(itn, &["pre_gfx12_cache_policy", "gfx942_cache_policy", "gfx12_cache_policy"], a)
    }

    fn summary() -> String {
        String::from("non-atomic AMDGPU buffer cache policy attribute")
    }
}

/// `ROCDL_AtomicBufferCachePolicyCompatAttr`
#[allow(non_camel_case_types)]
pub struct ROCDL_AtomicBufferCachePolicyCompatAttr;

impl AttrConstraint for ROCDL_AtomicBufferCachePolicyCompatAttr {
    fn holds(itn: &Interners, a: Attr) -> bool {
        policy(itn, &["pre_gfx12_cache_policy", "gfx942_cache_policy", "gfx12_atomic_cache_policy"], a)
    }

    fn summary() -> String {
        String::from("atomic AMDGPU buffer cache policy attribute")
    }
}
