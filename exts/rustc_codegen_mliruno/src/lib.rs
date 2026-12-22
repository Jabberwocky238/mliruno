//! rustc 的代码生成后端：把 rustc 的 MIR 翻成 mliruno 的 llvm 方言 IR。
//!
//! rustc 负责解析、宏展开、类型检查、借用检查与单态化；这里从每个代码生成单元（CGU）的单态项出发，
//! 逐个函数把 MIR 翻成 llvm 方言文本，再用 mliruno 解析校验、按各 op 的 custom 形式重新打印。
//!
//! 用法：`rustc -Zcodegen-backend=<本 crate 的 dylib> --target <三元组> ...`：
//! - 要目标文件（`--emit=obj`，或链接 / 打包 rlib）时，每个 CGU 在进程内跑完 mliruno 的流水线（见 `target.rs`：
//!   mem2reg、规范化、CSE、选指令、寄存器分配），经 mlirtarget 的 `ElfObject` + `OsFile` 直接写出 ELF `.o`；链接由 rustc 驱动（调它配置的链接器）。
//!   目标与扩展取 `--target` / `-Ctarget-feature`，现有 riscv32、riscv64、aarch64、x86_64。
//! - `--emit=llvm-ir` 时每个 CGU 得到一个 `.ll` 文件（内容是 mliruno 的 llvm 方言 IR）。
#![feature(rustc_private)]

extern crate rustc_abi;
extern crate rustc_ast;
extern crate rustc_codegen_ssa;
extern crate rustc_data_structures;
extern crate rustc_attr_ir;
extern crate rustc_index;
extern crate rustc_middle;
extern crate rustc_session;
extern crate rustc_span;
extern crate rustc_symbol_mangling;
extern crate rustc_target;

// 与宿主 rustc 进程共用一份 rustc 的函数与静态量，避免重复
#[allow(unused_extern_crates)]
extern crate rustc_driver;

mod allocator;
mod build;
mod cx;
mod fnbuild;
mod function;
mod globals;
mod module;
mod queue;
mod target;

use crate::build::ModuleIr;
use crate::queue::Workers;

use std::any::Any;
use std::path::PathBuf;
use std::sync::Arc;

use rustc_codegen_ssa::back::write::produce_final_output_artifacts;
use rustc_codegen_ssa::traits::CodegenBackend;
use rustc_codegen_ssa::{CompiledModule, CompiledModules, CrateInfo, ModuleKind, TargetConfig};
use rustc_data_structures::marker::IntoDynSyncSend;
use rustc_data_structures::sync::par_for_each_in;
use rustc_data_structures::unord::UnordSet;
use rustc_middle::dep_graph::IncrCompSession;
use rustc_middle::mono::{CodegenUnit, MonoItemPartitions};
use rustc_middle::ty::TyCtxt;
use rustc_session::{CodegenBackendInit, EarlySession, Session};
use rustc_span::Symbol;
use rustc_target::spec::{Arch, RelocModel};
use rustc_session::config::OutputFilenames;
use rustc_session::output::OutputType;

use mliruno::format::Dialects;
use functable::{Executor, MultiThreadExecutor};

/// `codegen_crate` 交给 `join_codegen` 的结果：代码生成是同步做完的
struct Ongoing {
    modules: CompiledModules,
    outputs: Arc<OutputFilenames>,
}

/// 一个要出目标文件 / `.ll` 的模块：CGU 或分配器垫片直接建好的 IR 与输出路径（不含 `TyCtxt` 的东西，可交给别的线程）
struct Job<'s> {
    name: String,
    kind: ModuleKind,
    /// 建好的模块；发射时取走
    module: Option<ModuleIr<'s>>,
    ir: Option<PathBuf>,
    obj: Option<PathBuf>,
}

impl Job<'_> {
    /// pass → 发射；`--emit=llvm-ir` 时先按 custom 形式打印
    /// `machine`：目标机器与它的方言（整个后端建一次）；只出 `.ll` 时为 `None`
    fn run(&mut self, machine: Option<(&target::Machine, &Dialects)>, exec: &MultiThreadExecutor, own_sections: bool, pic: bool, optimize: bool) -> Result<(), String> {
        let Some(mut m) = self.module.take() else { return Ok(()) };
        if let Some(path) = &self.ir {
            let printed = m.print(exec);
            std::fs::write(path, printed).map_err(|e| format!("写 {} 失败: {e}", path.display()))?;
        }
        if let (Some((machine, dialects)), Some(path)) = (machine, &self.obj) {
            machine.object(dialects, m, path, exec, own_sections, pic, optimize)?;
        }
        Ok(())
    }
}

/// 后端本体：无状态，一次编译一个实例
struct MlirunoBackend;

impl CodegenBackend for MlirunoBackend {
    fn name(&self) -> &'static str {
        "mliruno"
    }

    fn init(&mut self, sess: &EarlySession) -> (CodegenBackendInit, TargetConfig) {
        // 目标默认开启的特性（目标描述里的 `+xxx`），外加 -Ctarget-feature 里的 `+xxx`；
        // aarch64 的 neon 是 ABI 必需的，目标描述里写的是 LLVM 的名字，这里补上 rust 的名字
        let mut features = UnordSet::default();
        let explicit = sess.opts.cg.target_feature.clone();
        for f in sess.target.features.split(',').chain(explicit.split(',')) {
            if let Some(name) = f.strip_prefix('+') {
                features.insert(Symbol::intern(name));
            }
        }
        if sess.target.arch == Arch::AArch64 {
            features.insert(Symbol::intern("neon"));
            features.insert(Symbol::intern("fp-armv8"));
        }
        // x86-64 的基线 CPU（`x86-64`）自带 x87、fxsr、sse、sse2（目标描述里不写），浮点与 SIMD 的 ABI 要它们
        if sess.target.arch == Arch::X86_64 {
            for f in ["x87", "fxsr", "sse", "sse2"] {
                features.insert(Symbol::intern(f));
            }
        }
        let config = TargetConfig {
            rust_target_features: features,
            has_reliable_f16: false,
            has_reliable_f16_math: false,
            has_reliable_f16b: false,
            has_reliable_f128: false,
            has_reliable_f128_math: false,
        };
        (CodegenBackendInit::default(), config)
    }

    fn target_cpu(&self, sess: &Session) -> String {
        match sess.opts.cg.target_cpu {
            Some(ref name) => name.clone(),
            None => sess.target.cpu.to_string(),
        }
    }

    fn codegen_crate(&self, tcx: TyCtxt<'_>) -> Box<dyn Any> {
        let MonoItemPartitions { codegen_units, .. } = tcx.collect_and_partition_mono_items(());
        let outputs = tcx.output_filenames(());
        let types = &tcx.sess.opts.output_types;
        let want_ir = types.contains_key(&OutputType::LlvmAssembly);
        let want_obj = types.contains_key(&OutputType::Object) || types.contains_key(&OutputType::Exe);
        let machine = if want_obj {
            match target::Machine::new(tcx.sess) {
                Ok(m) => Some(m),
                Err(e) => tcx.dcx().fatal(format!("mliruno: {e}")),
            }
        } else {
            None
        };
        // 目标机器的方言：整个后端建一次，各 CGU 共用
        let dialects = machine.as_ref().map(target::Machine::dialects);
        // 每个函数、每个全局量各自成节（同 rustc 的 `function_sections`：-Zfunction-sections，缺省按目标）
        let own_sections = tcx.sess.opts.unstable_opts.function_sections.unwrap_or(tcx.sess.target.function_sections);
        // 位置无关（同 rustc 的 `-Crelocation-model`，缺省按目标）：带地址的只读数据放 `.data.rel.ro`
        let pic = !matches!(tcx.sess.relocation_model(), RelocModel::Static);
        // `-Copt-level=0` 走短流水线（见 target::Machine::passes_debug）；1 / 2 / 3 / s / z 都是整条流水线
        let optimize = tcx.sess.opts.optimize != rustc_session::config::OptLevel::No;
        // 整个后端共用的线程池：缺省按 CPU 数；`MLIRUNO_THREADS=n` 指定线程数（对比单 / 多线程的产物与编译时间用）
        let exec = std::env::var("MLIRUNO_THREADS").ok().and_then(|s| s.parse::<usize>().ok()).and_then(core::num::NonZeroUsize::new).map_or_else(MultiThreadExecutor::default, MultiThreadExecutor::from);
        let job = |name: String, kind: ModuleKind, module: ModuleIr<'static>| Job {
            ir: (want_ir && kind == ModuleKind::Regular).then(|| outputs.temp_path_for_cgu(OutputType::LlvmAssembly, &name)),
            obj: machine.is_some().then(|| outputs.temp_path_for_cgu(OutputType::Object, &name)),
            name,
            kind,
            module: Some(module),
        };
        // 本线程（rustc 多线程模式下是 rustc 的线程池）用 `TyCtxt` 逐个生成 CGU，生成一个就交出一个；同时最多 `exec.threads()` 个
        // 线程取走去做 pass → 发射（不碰 `TyCtxt`，内部用同一个池），两边重叠。结果按 CGU 的序号排
        let allocator_kind = rustc_codegen_ssa::base::allocator_kind_for_codegen(tcx).filter(|_| machine.is_some());
        let units: Vec<(usize, &CodegenUnit<'_>)> = codegen_units.iter().enumerate().collect();
        let on = machine.as_ref().zip(dialects.as_ref());
        let workers = Workers::new(units.len() + usize::from(allocator_kind.is_some()), exec.threads(), |mut job: Job<'static>| {
            let result = job.run(on, &exec, own_sections, pic, optimize);
            (job, result)
        });
        std::thread::scope(|s| {
            // rustc 多线程模式下各 CGU 在 rustc 的线程池里并行生成，否则在本线程依次生成
            let put = IntoDynSyncSend(|idx: usize, job| workers.put(s, idx, job));
            // 生成展开（invoke / landingpad）：后端认得、且 panic 策略是展开（SPEC 12.22）
            let unwind = machine.as_ref().is_some_and(target::Machine::unwinds) && tcx.sess.panic_strategy() == rustc_target::spec::PanicStrategy::Unwind;
            par_for_each_in(&units[..], |&(idx, cgu)| {
                // 整个捕获：只捕获 `.0` 就丢了包装上的 DynSync
                let put = &put;
                if let Some(m) = module::codegen_cgu(tcx, cgu.name(), unwind) {
                    (put.0)(idx, job(cgu.name().to_string(), ModuleKind::Regular, m));
                }
            });
            if let Some(kind) = allocator_kind {
                // 分配器垫片（同 rustc_codegen_ssa::base::codegen_crate 的 `allocator_kind_for_codegen`）
                let methods = rustc_codegen_ssa::base::allocator_shim_contents(tcx, kind);
                let name = format!("{}.allocator", tcx.crate_name(rustc_span::def_id::LOCAL_CRATE));
                (put.0)(units.len(), job(name, ModuleKind::Allocator, allocator::module_ir(tcx, &methods)));
            }
        });
        let mut modules = Vec::new();
        let mut allocator_module = None;
        for (Job { name, kind, ir, obj, .. }, result) in workers.into_results() {
            // 出错时的 IR 由发射端写在目标文件旁的 `.failed.mlir`（见 Machine::object）
            if let Err(e) = result {
                tcx.dcx().fatal(format!("mliruno: `{name}`: {e}"));
            }
            let module = CompiledModule {
                name,
                kind,
                object: obj,
                global_asm_object: None,
                dwarf_object: None,
                bytecode: None,
                assembly: None,
                llvm_ir: ir,
            };
            match kind {
                ModuleKind::Allocator => allocator_module = Some(module),
                _ => modules.push(module),
            }
        }
        tcx.dcx().abort_if_errors();
        Box::new(Ongoing { modules: CompiledModules { modules, allocator_module }, outputs: outputs.clone() })
    }

    fn join_codegen(
        &self,
        ongoing_codegen: Box<dyn Any>,
        sess: &Session,
        _incr_comp_session: Option<&mut IncrCompSession>,
        _crate_info: &CrateInfo,
    ) -> CompiledModules {
        let ongoing = *ongoing_codegen.downcast::<Ongoing>().expect("codegen_crate 返回的不是 Ongoing");
        // 把各 CGU 的临时文件按 --emit / -o 复制到最终位置
        produce_final_output_artifacts(sess, &ongoing.modules, &ongoing.outputs);
        ongoing.modules
    }
}

/// rustc 用 `-Zcodegen-backend=<dylib>` 加载后端时找的入口
#[unsafe(no_mangle)]
pub fn __rustc_codegen_backend() -> Box<dyn CodegenBackend> {
    Box::new(MlirunoBackend)
}
