//! `gpu.barrier` → 栅栏 + 屏障 + 栅栏（上游 `GPUBarrierOpLowering`、`emitFences`）。
//!
//! 栅栏按 `memfence` 列出的地址空间：没写为 global + workgroup；只有 workgroup 时带
//! `llvm.mmra = #llvm.mmra_tag<"amdgpu-synchronize-as":"local">`，只有 global 时带 `"global"`，都没有则不加栅栏。
//! 屏障：subgroup 范围为 `rocdl.wave.barrier`；cluster（gfx1250+）为 `s.barrier.signal id = -3` + `wait`；
//! workgroup 有具名屏障（gfx12+）为 join + signal.var + `wait 1`，否则 gfx12 之前 `rocdl.s.barrier`、之后
//! `s.barrier.signal id = -1` + `wait`。

use alloc::boxed::Box;
use alloc::vec::Vec;

use mlircontext::{Attribute, Extended, NamedAttr, OpId, Str, Type};
use mlirformat::dialects::{gpu, llvm, rocdl};

use crate::{Chipset, Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable, chipset: Chipset) {
    t.add(Barrier(chipset));
}

const WHOLE_CLUSTER: i64 = -3;
const WHOLE_WORKGROUP: i64 = -1;

/// 扩展属性 `#name<..>` 正文的最后一个词（`<workgroup>` → `workgroup`）
fn word<'s>(a: &'s Attribute<'_>) -> Option<&'s str> {
    let Attribute::Extended { ext, .. } = a else { return None };
    ext.body.as_deref()?.trim_matches(|c| c == '<' || c == '>' || c == ' ').rsplit(' ').next()
}

fn int_attr(v: i64, bits: u32) -> Attribute<'static> {
    Attribute::of_int(v.into(), Type::int(bits))
}

fn fences(rw: &mut Rewriter<'_, '_>, spaces: &Option<Attribute<'_>>, scope: &str, before: bool, op: OpId) {
    let (global, lds) = match spaces {
        Some(Attribute::Array(xs)) => (xs.iter().any(|a| word(a) == Some("global")), xs.iter().any(|a| word(a) == Some("workgroup"))),
        _ => (true, true),
    };
    if !global && !lds {
        return;
    }
    let tag = match (global, lds) {
        (false, true) => Some("local"),
        (true, false) => Some("global"),
        _ => None,
    };
    let attrs: Vec<NamedAttr<'static>> = tag
        .map(|t| {
            let ext = Extended { name: Str::from("llvm.mmra_tag"), body: Some(Str::from(alloc::format!("<\"amdgpu-synchronize-as\":\"{t}\">"))), params: Vec::new() };
            NamedAttr { name: Str::from("llvm.mmra"), value: Some(Attribute::Extended { ext: Box::new(ext), ty: None }) }
        })
        .into_iter()
        .collect();
    let ordering = if before { llvm::AtomicOrdering::Release } else { llvm::AtomicOrdering::Acquire };
    let syncscope = Some(Attribute::Str { lit: Str::from(alloc::string::String::from(scope)), ty: None });
    rw.create(&llvm::FenceOp { ordering, syncscope, attrs, ..Default::default() }, op);
}

struct Barrier(Chipset);

impl<'a> Rule<'a> for Barrier {
    type Root = gpu::BarrierOp;

    fn rewrite(&self, r: &gpu::BarrierOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let scope = r.scope.as_ref().and_then(word).unwrap_or("workgroup");
        let sp = &r.address_spaces;
        match scope {
            "subgroup" => {
                fences(rw, sp, "wavefront", true, op);
                rw.create(&rocdl::WaveBarrierOp::default(), op);
                fences(rw, sp, "wavefront", false, op);
            }
            "cluster" => {
                if self.0 < Chipset::new(12, 5, 0) {
                    return false;
                }
                fences(rw, sp, "cluster", true, op);
                rw.create(&rocdl::BarrierSignalOp { id: int_attr(WHOLE_CLUSTER, 32), ..Default::default() }, op);
                rw.create(&rocdl::BarrierWaitOp { id: int_attr(WHOLE_CLUSTER, 16), ..Default::default() }, op);
                fences(rw, sp, "cluster", false, op);
            }
            _ => {
                if let [named] = r.named_barrier[..] {
                    if self.0.major < 12 {
                        return false;
                    }
                    fences(rw, sp, "workgroup", true, op);
                    rw.create(&rocdl::BarrierJoinOp { ptr: named, ..Default::default() }, op);
                    rw.create(&rocdl::BarrierSignalVarOp { ptr: named, member_cnt: int_attr(0, 32), ..Default::default() }, op);
                    rw.create(&rocdl::BarrierWaitOp { id: int_attr(1, 16), ..Default::default() }, op);
                } else {
                    fences(rw, sp, "workgroup", true, op);
                    if self.0.major < 12 {
                        rw.create(&rocdl::SBarrierOp::default(), op);
                    } else {
                        rw.create(&rocdl::BarrierSignalOp { id: int_attr(WHOLE_WORKGROUP, 32), ..Default::default() }, op);
                        rw.create(&rocdl::BarrierWaitOp { id: int_attr(WHOLE_WORKGROUP, 16), ..Default::default() }, op);
                    }
                }
                fences(rw, sp, "workgroup", false, op);
            }
        }
        rw.erase(op);
        true
    }
}
