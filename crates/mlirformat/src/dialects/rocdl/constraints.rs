//! rocdl 方言自己的约束（`ROCDLOps.td` 的匿名类型约束与属性约束），写在各 op 的 `traits(..)` 里（SPEC 6.4、12.17.3）。
//! 报错文字同上游（不带 op 名，由宏加）。

use alloc::string::String;

use mlircontext::{Attribute, Interners, Signedness, Ty, Type, TypeData};

use super::CachePolicy;
use crate::{AttrConstraint, AttrField, TypeConstraint};

/// `permlane16.swap` / `permlane32.swap` 的结果：`!llvm.struct<(i32, i32)>`（summary 逐字同上游，少两个空格）
#[allow(non_camel_case_types)]
pub struct ROCDL_I32PairStruct;

impl TypeConstraint for ROCDL_I32PairStruct {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        let TypeData::Extended { name, body, .. } = itn.ty_data(ty) else { return false };
        let body: String = body.map_or("", |b| itn.sym_str(b)).chars().filter(|c| !c.is_whitespace()).collect();
        itn.sym_str(*name) == "llvm.struct" && body == "<(i32,i32)>"
    }

    fn summary() -> String {
        String::from("LLVM dialect-compatible struct of 32-bit signless integerand32-bit signless integer")
    }
}

/// `ROCDL_SchedGroupMaskAttr`（`#rocdl<sched_group_mask ..>`）
#[allow(non_camel_case_types)]
pub struct ROCDL_SchedGroupMaskAttr;

impl AttrConstraint for ROCDL_SchedGroupMaskAttr {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Extended { ext, .. } if ext.name == "rocdl.sched_group_mask" || ext.body.as_deref().is_some_and(|b| b.starts_with("<sched_group_mask")))
    }

    fn summary() -> String {
        String::from("instruction type mask for scheduling barriers")
    }
}

/// 缓存策略属性字段：要查的就是包着的属性
impl AttrField for CachePolicy {
    fn attr(&self) -> Option<&Attribute<'_>> {
        Some(&self.0)
    }
}

/// 缓存策略属性（ODS `ROCDL_CachePolicyAttrOf`）：`I32Attr`，或助记符在 `allowed` 里的 `#rocdl<族 标志>`
fn policy(allowed: &[&str], a: &Attribute<'_>) -> bool {
    match a {
        Attribute::Int { ty, .. } => ty.as_ref().is_none_or(|t| t.int_width() == Some((32, Signedness::Signless)) && *t != Type::Index),
        Attribute::Extended { ext, ty: None } if ext.name == "rocdl" => {
            let body = ext.body.as_deref().unwrap_or("");
            let inner = body.strip_prefix('<').unwrap_or(body);
            allowed.iter().any(|m| inner.split(' ').next() == Some(m))
        }
        _ => false,
    }
}

/// `ROCDL_PreGfx12CachePolicyCompatAttr`
#[allow(non_camel_case_types)]
pub struct ROCDL_PreGfx12CachePolicyCompatAttr;

impl AttrConstraint for ROCDL_PreGfx12CachePolicyCompatAttr {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        policy(&["pre_gfx12_cache_policy", "gfx942_cache_policy"], a)
    }

    fn summary() -> String {
        String::from("pre-gfx12 or gfx942 AMDGPU cache policy attribute")
    }
}

/// `ROCDL_Gfx12NonAtomicCachePolicyCompatAttr`
#[allow(non_camel_case_types)]
pub struct ROCDL_Gfx12NonAtomicCachePolicyCompatAttr;

impl AttrConstraint for ROCDL_Gfx12NonAtomicCachePolicyCompatAttr {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        policy(&["gfx12_cache_policy"], a)
    }

    fn summary() -> String {
        String::from("gfx12 non-atomic AMDGPU cache policy attribute")
    }
}

/// `ROCDL_NonAtomicBufferCachePolicyCompatAttr`
#[allow(non_camel_case_types)]
pub struct ROCDL_NonAtomicBufferCachePolicyCompatAttr;

impl AttrConstraint for ROCDL_NonAtomicBufferCachePolicyCompatAttr {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        policy(&["pre_gfx12_cache_policy", "gfx942_cache_policy", "gfx12_cache_policy"], a)
    }

    fn summary() -> String {
        String::from("non-atomic AMDGPU buffer cache policy attribute")
    }
}

/// `ROCDL_AtomicBufferCachePolicyCompatAttr`
#[allow(non_camel_case_types)]
pub struct ROCDL_AtomicBufferCachePolicyCompatAttr;

impl AttrConstraint for ROCDL_AtomicBufferCachePolicyCompatAttr {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        policy(&["pre_gfx12_cache_policy", "gfx942_cache_policy", "gfx12_atomic_cache_policy"], a)
    }

    fn summary() -> String {
        String::from("atomic AMDGPU buffer cache policy attribute")
    }
}
