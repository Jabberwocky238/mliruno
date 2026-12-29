//! `NvvmToLlvm`：nvvm 里没有 LLVM intrinsic 的 op → `llvm.inline_asm`（MLIR 的 `-convert-nvvm-to-llvm`，
//! `NVVMToLLVM/NVVMToLLVM.cpp` 与 `BasicPtxBuilderInterface.cpp`）。
//!
//! 只改写走 PTX 的 op（`inline_ptx`、`wgmma.mma_async`、`mbarrier.try_wait.parity`，以及带谓词的
//! `mbarrier.init` / `arrive.expect_tx`、`cp.async.bulk.tensor.*`、`prefetch tensormap`），其余 nvvm op 原样保留。
//! 生成细节（寄存器约束、读写值打包、占位符改写）在 `ptx`。

mod ptx;

use functable::MultiThreadExecutor;
use mlirformat::dialects::llvm::LlvmType;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use mlirformat::dialects::{llvm, nvvm};
use mlircontext::{At, StaticSingleAssignment};
use mlirformat::StructParams;

use self::ptx::{Mod, Ptx};
use super::Build;
use crate::{Pass, PassCx, PassError};

/// convert-nvvm-to-llvm
#[derive(Default)]
pub struct NvvmToLlvm;

impl NvvmToLlvm {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for NvvmToLlvm {
    fn name(&self) -> &str {
        "convert-nvvm-to-llvm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ops: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).name().starts_with("nvvm.")).collect();
        let mut b = Build::new(ssa, cx.dialects());
        for o in ops {
            if b.ssa.op(o).exists() {
                lower(&mut b, o);
            }
        }
        Ok(())
    }
}

/// 要交给生成器的值：已有的值，或还不存在的写出值（只知类型）
enum Arg {
    Val(ValueId, Mod),
    Out(Ty),
}

/// 一个 op 的 PTX 描述
struct Spec {
    ptx: String,
    args: Vec<Arg>,
    results: Vec<Ty>,
    predicate: bool,
    manual: bool,
}

fn lower(b: &mut Build<'_, '_>, o: OpId) {
    let Some(s) = spec(b, o) else { return };
    let at = At::Before(o);
    let mut g = Ptx::new();
    for a in s.args {
        let ok = match a {
            Arg::Val(v, m) => {
                let t = b.ty(v);
                g.insert(b, Some(v), &t, m, at)
            }
            Arg::Out(t) => g.insert(b, None, &t, Mod::Write, at),
        };
        if ok.is_none() {
            return;
        }
    }
    g.build(b, o, &s.ptx, &s.results, s.predicate, true, s.manual);
}

/// 默认的读值（同接口的缺省 `getAsmValues`：操作数依次只读）
fn reads(vals: impl IntoIterator<Item = ValueId>) -> Vec<Arg> {
    vals.into_iter().map(|v| Arg::Val(v, Mod::Read)).collect()
}

fn shared(b: &Build<'_, '_>, v: ValueId) -> bool {
    b.ty(v).llvm_ptr_space() == Some(3)
}

fn spec(b: &mut Build<'_, '_>, o: OpId) -> Option<Spec> {
    let plain = |ptx: String, args: Vec<Arg>, predicate: bool| Spec { ptx, args, results: Vec::new(), predicate, manual: false };
    if let Some(r) = b.ssa.op(o).get::<nvvm::MBarrierInitOp>() {
        let p = r.predicate?;
        let sp = if shared(b, r.addr) { ".shared" } else { "" };
        return Some(plain(format!("mbarrier.init{sp}.b64 [%0], %1;"), reads([r.addr, r.count, p]), true));
    }
    if let Some(r) = b.ssa.op(o).get::<nvvm::MBarrierArriveExpectTxOp>() {
        let p = r.predicate?;
        let sp = if shared(b, r.addr) { ".shared" } else { "" };
        return Some(plain(format!("mbarrier.arrive.expect_tx{sp}.b64 _, [%0], %1;"), reads([r.addr, r.txcount, p]), true));
    }
    if let Some(r) = b.ssa.op(o).get::<nvvm::MBarrierTryWaitParityOp>() {
        let sp = if shared(b, r.addr) { ".shared" } else { "" };
        let ptx = format!(
            "{{\n\t.reg .pred       P1; \n\tLAB_WAIT: \n\tmbarrier.try_wait.parity{sp}.b64 P1, [%0], %1, %2; \n\t@P1 bra.uni DONE; \n\tbra.uni     LAB_WAIT; \n\tDONE: \n\t}}"
        );
        return Some(plain(ptx, reads([r.addr, r.phase, r.ticks]), false));
    }
    if let Some(r) = b.ssa.op(o).get::<nvvm::CpAsyncBulkTensorGlobalToSharedClusterOp>() {
        let p = r.predicate?;
        let dim = r.coordinates.len();
        let im2col = r.im2col_offsets.len();
        let mut ptx = format!("cp.async.bulk.tensor.{dim}d.shared::cluster.global.mbarrier::complete_tx::bytes");
        if im2col > 0 {
            ptx.push_str(".im2col");
        }
        if r.multicast_mask.is_some() {
            ptx.push_str(".multicast::cluster");
        }
        if r.l2_cache_hint.is_some() {
            ptx.push_str(".L2::cache_hint");
        }
        let regs = |from: usize, n: usize| (from..from + n).map(|i| format!("%{i}")).collect::<Vec<_>>().join(",");
        let mut k = 2;
        ptx.push_str(&format!(" [%0], [%1, {{{}}} ], [%{}]", regs(k, dim), k + dim));
        k += dim + 1;
        if im2col > 0 {
            ptx.push_str(&format!(",{{{}}}", regs(k, im2col)));
            k += im2col;
        }
        if r.multicast_mask.is_some() {
            ptx.push_str(&format!(", %{k}"));
            k += 1;
        }
        if r.l2_cache_hint.is_some() {
            ptx.push_str(&format!(", %{k}"));
        }
        ptx.push(';');
        let mut vals = alloc::vec![r.dst_mem, r.tma_descriptor];
        vals.extend(r.coordinates.iter().copied());
        vals.push(r.mbar);
        vals.extend(r.im2col_offsets.iter().copied());
        vals.extend(r.multicast_mask);
        vals.extend(r.l2_cache_hint);
        vals.push(p);
        return Some(plain(ptx, reads(vals), true));
    }
    if let Some(r) = b.ssa.op(o).get::<nvvm::CpAsyncBulkTensorSharedCTAToGlobalOp>() {
        let p = r.predicate?;
        let dim = r.coordinates.len();
        let coords = (2..2 + dim).map(|i| format!("%{i}")).collect::<Vec<_>>().join(", ");
        let ptx = format!("cp.async.bulk.tensor.{dim}d.global.shared::cta.bulk_group [%0, {{{coords}}} ], [%1];");
        let mut vals = alloc::vec![r.tma_descriptor, r.src_mem];
        vals.extend(r.coordinates.iter().copied());
        vals.extend(r.l2_cache_hint);
        vals.push(p);
        return Some(plain(ptx, reads(vals), true));
    }
    if let Some(r) = b.ssa.op(o).get::<nvvm::PrefetchOp>() {
        let p = r.predicate.filter(|_| r.tensormap)?;
        return Some(plain(String::from("prefetch.tensormap [%0];"), reads([r.addr, p]), true));
    }
    if let Some(r) = b.ssa.op(o).get::<nvvm::InlinePtxOp>() {
        let mut args: Vec<Arg> = r.read_write_args.iter().map(|&v| Arg::Val(v, Mod::ReadWrite)).collect();
        args.extend(r.write_only_args.iter().map(|&t| Arg::Out(b.ssa.cfg().interners().legacy_type(t).clone())));
        args.extend(reads(r.read_only_args.iter().copied()));
        args.extend(reads(r.predicate));
        return Some(Spec { ptx: r.ptx_code.clone(), args, results: r.write_only_args.iter().map(|&t| b.ssa.cfg().interners().legacy_type(t).clone()).collect(), predicate: r.predicate.is_some(), manual: false });
    }
    if let Some(r) = b.ssa.op(o).get::<nvvm::WgmmaMmaAsyncOp>() {
        return Some(wgmma(b, o, &r));
    }
    None
}

/// 枚举属性 `#nvvm.x<v>` 的 `v`
fn word<'t>(a: Attr) -> &'t str {
    a.enum_word().unwrap_or("")
}

/// `#nvvm.shape<m = 64, n = 32, k = 16>` 的某一维
fn shape_dim(a: Attr, key: &str) -> i64 {
    a.struct_param(key).and_then(|v| v.parse().ok()).unwrap_or(0)
}

fn const_i32(b: &mut Build<'_, '_>, o: OpId, v: i64) -> ValueId {
    b.value(&llvm::ConstantOp { value: Attribute::of_int(v.into(), Ty::I32), res: mlircontext::Ty::I32, ..Default::default() }, At::Before(o))
}

/// wgmma.mma_async：自己编号占位符（同上游 `WgmmaMmaAsyncOp::getPtx` / `getAsmValues`）
fn wgmma(b: &mut Build<'_, '_>, o: OpId, r: &nvvm::WgmmaMmaAsyncOp) -> Spec {
    let (m, n, k) = (shape_dim(&r.shape, "m"), shape_dim(&r.shape, "n"), shape_dim(&r.shape, "k"));
    let (ta, tb, td) = (word(&r.type_a), word(&r.type_b), word(&r.type_d));
    let f16 = ta == "f16" || ta == "bf16";
    let outs = if td == "f16" { n / 4 } else { n / 2 };
    let sat = r.satfinite.as_ref().is_some_and(|a| word(a) == "satfinite");
    let mut ptx = format!("{{\n.reg .pred p;\nsetp.ne.b32 p, ${}, 0;\nwgmma.mma_async.sync.aligned.m{m}n{n}k{k}.{td}.{ta}.{tb}", outs * 2 + 2);
    if sat {
        ptx.push_str(".satfinite");
    }
    let regs: Vec<String> = (0..outs).map(|i| format!("${i}")).collect();
    ptx.push_str(&format!(" {{{}}},", regs.join(", ")));
    let c = outs * 2;
    ptx.push_str(&format!(" ${c}, ${}, p", c + 1));
    if td != "s32" {
        ptx.push_str(&format!(", ${},  ${}", c + 3, c + 4));
    }
    if f16 {
        ptx.push_str(&format!(", ${},  ${}", c + 5, c + 6));
    }
    ptx.push_str(";\n}\n");
    let mut args = alloc::vec![Arg::Out(b.ssa.cfg().interners().legacy_type(r.results).clone()), Arg::Val(r.inouts, Mod::ReadWrite), Arg::Val(r.descriptor_a, Mod::Read), Arg::Val(r.descriptor_b, Mod::Read)];
    let scale_d = i64::from(word(&r.scale_d) == "one");
    args.push(Arg::Val(const_i32(b, o, scale_d), Mod::Read));
    if td != "s32" {
        for s in [&r.scale_a, &r.scale_b] {
            let v = if word(s) == "neg" { -1 } else { 1 };
            args.push(Arg::Val(const_i32(b, o, v), Mod::Read));
        }
    }
    if f16 {
        let col = |a: Attr| i64::from(word(a) == "col");
        let la = col(&r.layout_a);
        let lb = 1 - col(&r.layout_b);
        args.push(Arg::Val(const_i32(b, o, la), Mod::Read));
        args.push(Arg::Val(const_i32(b, o, lb), Mod::Read));
    }
    Spec { ptx, args, results: alloc::vec![b.ssa.cfg().interners().legacy_type(r.results).clone()], predicate: false, manual: true }
}
