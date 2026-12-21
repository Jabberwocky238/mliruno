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

use crate::passes::conversions::Cast;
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
                rw.create(&rocdl::BarrierSignalOp { id: Attribute::of_int(i128::from(WHOLE_CLUSTER), Type::int(32)), ..Default::default() }, op);
                rw.create(&rocdl::BarrierWaitOp { id: Attribute::of_int(i128::from(WHOLE_CLUSTER), Type::int(16)), ..Default::default() }, op);
                fences(rw, sp, "cluster", false, op);
            }
            _ => {
                if let [named] = r.named_barrier[..] {
                    if self.0.major < 12 {
                        return false;
                    }
                    let named = Cast::to(rw, named, &mlirformat::Cursor::fixed_type("!llvm.ptr<3>"), op);
                    fences(rw, sp, "workgroup", true, op);
                    rw.create(&rocdl::BarrierJoinOp { ptr: named, ..Default::default() }, op);
                    rw.create(&rocdl::BarrierSignalVarOp { ptr: named, member_cnt: Attribute::of_int(i128::from(0), Type::int(32)), ..Default::default() }, op);
                    rw.create(&rocdl::BarrierWaitOp { id: Attribute::of_int(i128::from(1), Type::int(16)), ..Default::default() }, op);
                } else {
                    fences(rw, sp, "workgroup", true, op);
                    if self.0.major < 12 {
                        rw.create(&rocdl::SBarrierOp::default(), op);
                    } else {
                        rw.create(&rocdl::BarrierSignalOp { id: Attribute::of_int(i128::from(WHOLE_WORKGROUP), Type::int(32)), ..Default::default() }, op);
                        rw.create(&rocdl::BarrierWaitOp { id: Attribute::of_int(i128::from(WHOLE_WORKGROUP), Type::int(16)), ..Default::default() }, op);
                    }
                }
                fences(rw, sp, "workgroup", false, op);
            }
        }
        rw.erase(op);
        true
    }
}

/// `gpu.initialize_named_barrier` → 共享内存里的 `@__named_barrier` 全局（`!llvm.target<"amdgcn.named.barrier", 0>`）+
/// `s.barrier.init`（上游 `GPUInitializeNamedBarrierOpLowering`；gfx12+，成员数须是常量）。全局要加到模块里，
/// 所以在模块一级先做（函数各自拆成独立任务时看不到外层模块）
pub(super) fn lower_named(cx: crate::PassCx<'_>, ssa: &mut mlirformat::SsaCfg<'_>, module: OpId, chipset: Chipset) {
    if chipset.major < 12 {
        return;
    }
    let ops: Vec<OpId> = ssa.op(module).preorder().filter(|&o| ssa.op(o).is::<gpu::InitializeNamedBarrierOp>()).collect();
    let behaviors = crate::Behaviors::upstream();
    let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &behaviors);
    for op in ops {
        let Some(r) = rw.ssa().op(op).get::<gpu::InitializeNamedBarrierOp>() else { continue };
        init_named(&mut rw, &r, op);
    }
}

fn init_named(rw: &mut Rewriter<'_, '_>, r: &gpu::InitializeNamedBarrierOp, op: OpId) -> bool {
    let ssa = rw.ssa();
    let Some(count) = ssa.value(r.member_count).defining_op().and_then(|d| {
        let o = ssa.op(d);
        o.get::<mlirformat::dialects::arith::Constant>().and_then(|c| c.value.as_i64()).or_else(|| o.get::<llvm::ConstantOp>().and_then(|c| c.value.as_i64()))
    }) else {
        return false;
    };
    // 最近的符号表（gpu.module / builtin.module）的体
    let Some(table) = ssa.op(op).ancestors().find(|&a| ssa.op(a).is::<gpu::GPUModuleOp>() || ssa.op(a).is::<mlirformat::dialects::builtin::ModuleOp>()) else { return false };
    let Some(&body) = ssa.op(table).regions().first().and_then(|&reg| ssa.region(reg).blocks().first()) else { return false };
    let taken: Vec<alloc::string::String> = ssa
        .block(body)
        .ops()
        .filter_map(|o| match ssa.op(o).get::<llvm::GlobalOp>() {
            Some(g) => Some(g.sym_name),
            None => ssa.op(o).get::<llvm::LLVMFuncOp>().and_then(|f| match f.sym_name {
                Attribute::Str { lit, .. } => Some(alloc::string::String::from(&*lit)),
                _ => None,
            }),
        })
        .collect();
    let mut name = alloc::string::String::from("__named_barrier");
    let mut k = 0;
    while taken.contains(&name) {
        name = alloc::format!("__named_barrier_{k}");
        k += 1;
    }
    let target = mlirformat::Cursor::fixed_type("!llvm.target<\"amdgcn.named.barrier\", 0>");
    let linkage = Attribute::Extended { ext: Box::new(Extended { name: Str::from("llvm.linkage"), body: Some(Str::from("<internal>")), params: Vec::new() }), ty: None };
    let g = rw.create_at(&llvm::GlobalOp { global_type: target.clone(), sym_name: name.clone(), linkage, addr_space: Some(Attribute::of_int(i128::from(3), Type::int(32))), ..Default::default() }, mlirformat::At::End(body));
    let init = rw.ssa().op(g).get::<llvm::GlobalOp>().map(|x| x.initializer);
    if let Some(reg) = init {
        let b = rw.add_block(reg);
        let h_res = rw.ssa().interners().legacy_ty(&target);
        let p = rw.create_at(&llvm::PoisonOp { res: h_res, ..Default::default() }, mlirformat::At::End(b));
        let pv = rw.ssa().op(p).result(0);
        rw.create_at(&llvm::ReturnOp { arg: alloc::vec![pv], ..Default::default() }, mlirformat::At::End(b));
    }
    let ptr = mlirformat::Cursor::fixed_type("!llvm.ptr<3>");
    let h_res = rw.ssa().interners().legacy_ty(&ptr);
    let addr = rw.create_value(&llvm::AddressOfOp { global_name: Attribute::SymbolRef(alloc::vec![Str::from(name)]), res: h_res, ..Default::default() }, op);
    rw.create(&rocdl::BarrierInitOp { ptr: addr, member_cnt: Attribute::of_int(i128::from(count as i64), Type::int(32)), ..Default::default() }, op);
    rw.replace(op, &[addr]);
    true
}
