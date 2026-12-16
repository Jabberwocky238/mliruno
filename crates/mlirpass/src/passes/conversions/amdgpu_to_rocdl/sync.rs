//! 同步：`amdgpu.memory_counter_wait`、`lds_barrier`、`sched_barrier`

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Extended, NamedAttr, Op, OpId, Str, Type};
use mlirformat::At;
use mlirformat::dialects::{amdgpu, llvm, rocdl};

use super::{i32_attr};
use crate::{Chipset, Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable, chipset: Chipset) {
    t.add(MemoryCounterWait(chipset)).add(LdsBarrier(chipset)).add(SchedBarrier);
}

fn i16_attr(v: i64) -> Attribute<'static> {
    Attribute::integer(i128::from(v), Type::int(16))
}

/// 老芯片的 `s_waitcnt` 立即数：vmcnt / expcnt / lgkmcnt 按各代的位段打包，超出上限的截到上限（MLIR `encodeWaitcnt`）
fn encode_waitcnt(c: Chipset, vm: u32, exp: u32, lgkm: u32) -> Option<u32> {
    let exp = exp.min(7);
    match c.major {
        0..=8 => Some(vm.min(15) | (exp << 4) | (lgkm.min(15) << 8)),
        9 | 10 => {
            let vm = vm.min(63);
            let lgkm = lgkm.min(if c.major == 9 { 15 } else { 63 });
            Some((vm & 0xF) | ((vm >> 4) << 14) | (exp << 4) | (lgkm << 8))
        }
        11 => Some((vm.min(63) << 10) | exp | (lgkm.min(63) << 4)),
        _ => None,
    }
}

/// `amdgpu.memory_counter_wait` → gfx12+ 逐个 `rocdl.s.wait.*cnt`，更老的合成一条 `rocdl.s.waitcnt`
struct MemoryCounterWait(Chipset);

impl<'a> Rule<'a> for MemoryCounterWait {
    type Root = amdgpu::MemoryCounterWaitOp;

    fn rewrite(&self, r: &amdgpu::MemoryCounterWaitOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if self.0.major >= 12 {
            if let Some(a) = &r.ds {
                rw.create(&rocdl::WaitDscntOp { count: i16_attr(a.as_i64().unwrap_or(0)), ..Default::default() }, op);
            }
            if let Some(a) = &r.load {
                rw.create(&rocdl::WaitLoadcntOp { count: i16_attr(a.as_i64().unwrap_or(0)), ..Default::default() }, op);
            }
            if let Some(a) = &r.store {
                rw.create(&rocdl::WaitStorecntOp { count: i16_attr(a.as_i64().unwrap_or(0)), ..Default::default() }, op);
            }
            if let Some(a) = &r.exp {
                rw.create(&rocdl::WaitExpcntOp { count: i16_attr(a.as_i64().unwrap_or(0)), ..Default::default() }, op);
            }
            if let Some(a) = &r.tensor {
                rw.create(&rocdl::WaitTensorcntOp { count: i16_attr(a.as_i64().unwrap_or(0)), ..Default::default() }, op);
            }
            rw.erase(op);
            return true;
        }
        if r.tensor.is_some() {
            return false;
        }
        // 没给的计数器按 1024：编码时截到该代的上限
        let get = |a: &Option<Attribute<'_>>| a.as_ref().map_or(1024, |a| a.as_i64().unwrap_or(0) as u32);
        let vm = match (&r.load, &r.store) {
            (Some(_), Some(_)) => get(&r.load) + get(&r.store),
            (Some(_), None) => get(&r.load),
            (None, Some(_)) => get(&r.store),
            (None, None) => 1024,
        };
        let Some(w) = encode_waitcnt(self.0, vm, get(&r.exp), get(&r.ds)) else { return false };
        rw.create(&rocdl::SWaitcntOp { bitfield: i32_attr(i64::from(w)), ..Default::default() }, op);
        rw.erase(op);
        true
    }
}

/// 带 `llvm.mmra = #llvm.mmra_tag<"amdgpu-synchronize-as":"local">` 的 workgroup 栅栏
fn lds_fence(rw: &mut Rewriter<'_, '_>, ordering: llvm::AtomicOrdering, before: OpId) {
    let fence = llvm::FenceOp { ordering, syncscope: Some(Attribute::Str { lit: Str::from("workgroup"), ty: None }), ..Default::default() };
    let mut st = fence.state(rw.ctx().interners());
    let tag = Extended { name: Str::from("llvm.mmra_tag"), body: Some(Str::from("<\"amdgpu-synchronize-as\":\"local\">")), params: Vec::new() };
    st.push_attr(rw.ctx().interners(), NamedAttr { name: Str::from("llvm.mmra"), value: Some(Attribute::Extended { ext: Box::new(tag), ty: None }) });
    rw.create_state(String::from("llvm.fence"), st, At::Before(before));
}

/// `amdgpu.lds_barrier` → release 栅栏、屏障、acquire 栅栏（gfx90a 之前屏障用内联汇编）
struct LdsBarrier(Chipset);

impl<'a> Rule<'a> for LdsBarrier {
    type Root = amdgpu::LDSBarrierOp;

    fn rewrite(&self, _: &amdgpu::LDSBarrierOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        lds_fence(rw, llvm::AtomicOrdering::Release, op);
        if self.0 < Chipset::new(9, 0, 0xa) {
            let asm = llvm::InlineAsmOp {
                asm_string: Attribute::Str { lit: Str::from(";;;WARNING: BREAKS DEBUG WATCHES\ns_barrier"), ty: None },
                constraints: Attribute::Str { lit: Str::from(""), ty: None },
                has_side_effects: true,
                asm_dialect: Some(llvm::AsmDialect::Att),
                ..Default::default()
            };
            rw.create(&asm, op);
        } else if self.0.major < 12 {
            rw.create(&rocdl::SBarrierOp::default(), op);
        } else {
            rw.create(&rocdl::BarrierSignalOp { id: i32_attr(-1), ..Default::default() }, op);
            rw.create(&rocdl::BarrierWaitOp { id: i16_attr(-1), ..Default::default() }, op);
        }
        lds_fence(rw, llvm::AtomicOrdering::Acquire, op);
        rw.erase(op);
        true
    }
}

/// `amdgpu.sched_barrier` → `rocdl.sched.barrier`（掩码照搬）
struct SchedBarrier;

impl<'a> Rule<'a> for SchedBarrier {
    type Root = amdgpu::SchedBarrierOp;

    fn rewrite(&self, r: &amdgpu::SchedBarrierOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        rw.create(&rocdl::SchedBarrierOp { mask: r.opts.clone(), ..Default::default() }, op);
        rw.erase(op);
        true
    }
}
