//! rocdl 方言自己的约束（`ROCDLOps.td` 的匿名类型约束与属性约束），写在各 op 的 `traits(..)` 里（SPEC 6.4、12.17.3）。
//! 报错文字同上游（不带 op 名，由宏加）。

use alloc::format;
use alloc::string::String;

use mlircontext::{Attribute, Context, OpId, Signedness, Type};

use super::CachePolicy;
use crate::{Constraint, SsaCfg, TypeConstraint};

/// `permlane16.swap` / `permlane32.swap` 的结果：`!llvm.struct<(i32, i32)>`（summary 逐字同上游，少两个空格）
#[allow(non_camel_case_types)]
pub struct ROCDL_I32PairStruct;

impl TypeConstraint for ROCDL_I32PairStruct {
    fn holds(ty: &Type<'_>) -> bool {
        let Some(e) = ty.extended() else { return false };
        let body: String = e.body.as_deref().unwrap_or("").chars().filter(|c| !c.is_whitespace()).collect();
        e.name == "llvm.struct" && body == "<(i32,i32)>"
    }

    fn summary() -> String {
        String::from("LLVM dialect-compatible struct of 32-bit signless integerand32-bit signless integer")
    }
}

/// 属性 `name` 是 `w` 位无符号性整数属性（ODS `I16Attr` / `I32Attr`）
fn int_attr(name: &str, w: u32, a: &Attribute<'_>) -> Result<(), String> {
    match a {
        Attribute::Int { ty, .. } if ty.as_ref().is_none_or(|t| t.int_width() == Some((w, Signedness::Signless)) && *t != Type::Index) => Ok(()),
        _ => Err(format!("attribute '{name}' failed to satisfy constraint: {w}-bit signless integer attribute")),
    }
}

/// `count` 是 `I16Attr`（`s.nop`、`s.wait.*cnt`、`wait.asyncmark`）
pub struct CountI16;

impl Constraint<(&Attribute<'static>,)> for CountI16 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (a,): (&Attribute<'static>,)) -> Result<(), String> {
        int_attr("count", 16, a)
    }
}

/// `count` 是 `I32Attr`（`s.sleep`）
pub struct CountI32;

impl Constraint<(&Attribute<'static>,)> for CountI32 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (a,): (&Attribute<'static>,)) -> Result<(), String> {
        int_attr("count", 32, a)
    }
}

/// `id` 是 `I16Attr`（`s.barrier.leave` / `s.barrier.wait`）
pub struct IdI16;

impl Constraint<(&Attribute<'static>,)> for IdI16 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (a,): (&Attribute<'static>,)) -> Result<(), String> {
        int_attr("id", 16, a)
    }
}

/// `id` 是 `I32Attr`（`s.barrier.signal`）
pub struct IdI32;

impl Constraint<(&Attribute<'static>,)> for IdI32 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (a,): (&Attribute<'static>,)) -> Result<(), String> {
        int_attr("id", 32, a)
    }
}

/// `iglp.opt` 的 `variant` 是 `I32Attr`
pub struct IglpOpt;

impl Constraint<(&Attribute<'static>,)> for IglpOpt {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (a,): (&Attribute<'static>,)) -> Result<(), String> {
        int_attr("variant", 32, a)
    }
}

/// `s.waitcnt` 的 `bitfield` 是 `I32Attr`
pub struct Waitcnt;

impl Constraint<(&Attribute<'static>,)> for Waitcnt {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (a,): (&Attribute<'static>,)) -> Result<(), String> {
        int_attr("bitfield", 32, a)
    }
}

/// `s.setprio` 的 `priority` 是 `I16Attr`
pub struct Setprio;

impl Constraint<(&Attribute<'static>,)> for Setprio {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (a,): (&Attribute<'static>,)) -> Result<(), String> {
        int_attr("priority", 16, a)
    }
}

/// `mask` 是 `ROCDL_SchedGroupMaskAttr`（`#rocdl<sched_group_mask ..>`）
fn sched_mask(a: &Attribute<'_>) -> Result<(), String> {
    match a {
        Attribute::Extended { ext, .. } if ext.name == "rocdl.sched_group_mask" || ext.body.as_deref().is_some_and(|b| b.starts_with("<sched_group_mask")) => Ok(()),
        _ => Err(String::from("attribute 'mask' failed to satisfy constraint: instruction type mask for scheduling barriers")),
    }
}

/// `sched.barrier` 的 `mask`
pub struct SchedBarrier;

impl Constraint<(&Attribute<'static>,)> for SchedBarrier {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (mask,): (&Attribute<'static>,)) -> Result<(), String> {
        sched_mask(mask)
    }
}

/// `sched.group.barrier`：`mask`，`size` / `groupId` 是 `I32Attr`
pub struct SchedGroupBarrier;

impl Constraint<(&Attribute<'static>, &Attribute<'static>, &Attribute<'static>)> for SchedGroupBarrier {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (mask, size, group): (&Attribute<'static>, &Attribute<'static>, &Attribute<'static>)) -> Result<(), String> {
        sched_mask(mask)?;
        int_attr("size", 32, size)?;
        int_attr("groupId", 32, group)
    }
}

/// 缓存策略属性（ODS `ROCDL_CachePolicyAttrOf`）：`I32Attr`，或助记符在 `allowed` 里的 `#rocdl<族 标志>`
fn policy(name: &str, allowed: &[&str], summary: &str, p: &CachePolicy) -> Result<(), String> {
    let ok = match &p.0 {
        Attribute::Int { ty, .. } => ty.as_ref().is_none_or(|t| t.int_width() == Some((32, Signedness::Signless)) && *t != Type::Index),
        Attribute::Extended { ext, ty: None } if ext.name == "rocdl" => {
            let body = ext.body.as_deref().unwrap_or("");
            let inner = body.strip_prefix('<').unwrap_or(body);
            allowed.iter().any(|m| inner.split(' ').next() == Some(m))
        }
        _ => false,
    };
    if ok { Ok(()) } else { Err(format!("attribute '{name}' failed to satisfy constraint: {summary}")) }
}

const PRE_GFX12: (&[&str], &str) = (&["pre_gfx12_cache_policy", "gfx942_cache_policy"], "pre-gfx12 or gfx942 AMDGPU cache policy attribute");
const GFX12: (&[&str], &str) = (&["gfx12_cache_policy"], "gfx12 non-atomic AMDGPU cache policy attribute");
const NON_ATOMIC_BUFFER: (&[&str], &str) = (&["pre_gfx12_cache_policy", "gfx942_cache_policy", "gfx12_cache_policy"], "non-atomic AMDGPU buffer cache policy attribute");
const ATOMIC_BUFFER: (&[&str], &str) = (&["pre_gfx12_cache_policy", "gfx942_cache_policy", "gfx12_atomic_cache_policy"], "atomic AMDGPU buffer cache policy attribute");

/// `aux` 是 `ROCDL_PreGfx12CachePolicyCompatAttr`
pub struct PreGfx12Aux;

impl Constraint<(&CachePolicy,)> for PreGfx12Aux {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (p,): (&CachePolicy,)) -> Result<(), String> {
        policy("aux", PRE_GFX12.0, PRE_GFX12.1, p)
    }
}

/// `aux` 是 `ROCDL_Gfx12NonAtomicCachePolicyCompatAttr`
pub struct Gfx12Aux;

impl Constraint<(&CachePolicy,)> for Gfx12Aux {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (p,): (&CachePolicy,)) -> Result<(), String> {
        policy("aux", GFX12.0, GFX12.1, p)
    }
}

/// `cpol` 是 `ROCDL_Gfx12NonAtomicCachePolicyCompatAttr`
pub struct Gfx12Cpol;

impl Constraint<(&CachePolicy,)> for Gfx12Cpol {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (p,): (&CachePolicy,)) -> Result<(), String> {
        policy("cpol", GFX12.0, GFX12.1, p)
    }
}

/// `cachePolicy` 是 `ROCDL_Gfx12NonAtomicCachePolicyCompatAttr`
pub struct Gfx12CachePolicy;

impl Constraint<(&CachePolicy,)> for Gfx12CachePolicy {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (p,): (&CachePolicy,)) -> Result<(), String> {
        policy("cachePolicy", GFX12.0, GFX12.1, p)
    }
}

/// `aux` 是 `ROCDL_NonAtomicBufferCachePolicyCompatAttr`
pub struct NonAtomicBufferAux;

impl Constraint<(&CachePolicy,)> for NonAtomicBufferAux {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (p,): (&CachePolicy,)) -> Result<(), String> {
        policy("aux", NON_ATOMIC_BUFFER.0, NON_ATOMIC_BUFFER.1, p)
    }
}

/// `aux` 是 `ROCDL_AtomicBufferCachePolicyCompatAttr`
pub struct AtomicBufferAux;

impl Constraint<(&CachePolicy,)> for AtomicBufferAux {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (p,): (&CachePolicy,)) -> Result<(), String> {
        policy("aux", ATOMIC_BUFFER.0, ATOMIC_BUFFER.1, p)
    }
}
