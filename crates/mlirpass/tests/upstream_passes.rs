//! Upstream's pass tests (`tests/fixtures/<file>.<k>.args`, mlir-opt's arguments of a RUN line; the
//! output `<file>.<k>.generic.mlir`, mlir-opt's generic form): each chunk read with every upstream
//! dialect, the pipeline of the arguments run with every pass mlirpass has
//! ([`mlirpass::UpstreamPasses`]), printed generic and compared byte for byte.
//!
//! Each fixture's input is its own `<file>.<k>.in.mlir` or the workspace corpus's generic form of its
//! file (`tests/corpus/generic/`). Tallies by group: exact, mismatch, error, unsupported (a pass not
//! migrated, an argument not understood). `FILTER=<part of a name>` runs some; `SHOW=1` prints each
//! mismatch's first differing line and each error; `DUMP=<dir>` writes each mismatch's text and
//! mlir-opt's whole (`<stem>#<k>.got`, `.want`).

mod test_dialect;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use mlircontext::{OpId, SSA};
use mlirformat::mlir;
use mlirpass::{NoVerify, PassManager, UpstreamPasses};
use moremath::ThreadSingle;

/// Every upstream dialect and `test` (P4-4): what mlir-opt knows
#[mlir::registry]
enum Upstream<'a> {
    Builtin(mlirformat::builtin::BuiltinDialect<'a>),
    Acc(mlirformat::acc::AccDialect<'a>),
    Affine(mlirformat::affine::AffineDialect<'a>),
    Amdgpu(mlirformat::amdgpu::AmdgpuDialect<'a>),
    Arith(mlirformat::arith::ArithDialect<'a>),
    ArmNeon(mlirformat::arm_neon::ArmNeonDialect<'a>),
    ArmSme(mlirformat::arm_sme::ArmSmeDialect<'a>),
    ArmSve(mlirformat::arm_sve::ArmSveDialect<'a>),
    Async(mlirformat::r#async::AsyncDialect<'a>),
    Bufferization(mlirformat::bufferization::BufferizationDialect<'a>),
    Cf(mlirformat::cf::CfDialect<'a>),
    Complex(mlirformat::complex::ComplexDialect<'a>),
    Emitc(mlirformat::emitc::EmitcDialect<'a>),
    Func(mlirformat::func::FuncDialect<'a>),
    Gpu(mlirformat::gpu::GpuDialect<'a>),
    Index(mlirformat::index::IndexDialect<'a>),
    Irdl(mlirformat::irdl::IrdlDialect<'a>),
    Linalg(mlirformat::linalg::LinalgDialect<'a>),
    Llvm(mlirformat::llvm::LlvmDialect<'a>),
    Math(mlirformat::math::MathDialect<'a>),
    Memref(mlirformat::memref::MemrefDialect<'a>),
    MlProgram(mlirformat::ml_program::MlProgramDialect<'a>),
    Mpi(mlirformat::mpi::MpiDialect<'a>),
    Nvgpu(mlirformat::nvgpu::NvgpuDialect<'a>),
    Nvvm(mlirformat::nvvm::NvvmDialect<'a>),
    Omp(mlirformat::omp::OmpDialect<'a>),
    Pdl(mlirformat::pdl::PdlDialect<'a>),
    PdlInterp(mlirformat::pdl_interp::PdlInterpDialect<'a>),
    Ptr(mlirformat::ptr::PtrDialect<'a>),
    Quant(mlirformat::quant::QuantDialect<'a>),
    Rocdl(mlirformat::rocdl::RocdlDialect<'a>),
    Scf(mlirformat::scf::ScfDialect<'a>),
    Shape(mlirformat::shape::ShapeDialect<'a>),
    Shard(mlirformat::shard::ShardDialect<'a>),
    Smt(mlirformat::smt::SmtDialect<'a>),
    SparseTensor(mlirformat::sparse_tensor::SparseTensorDialect<'a>),
    Spirv(mlirformat::spirv::SpirvDialect<'a>),
    Tensor(mlirformat::tensor::TensorDialect<'a>),
    Tosa(mlirformat::tosa::TosaDialect<'a>),
    Transform(mlirformat::transform::TransformDialect<'a>),
    Ub(mlirformat::ub::UbDialect<'a>),
    Vcix(mlirformat::vcix::VcixDialect<'a>),
    Vector(mlirformat::vector::VectorDialect<'a>),
    Wasmssa(mlirformat::wasmssa::WasmssaDialect<'a>),
    X86(mlirformat::x86::X86Dialect<'a>),
    Xegpu(mlirformat::xegpu::XegpuDialect<'a>),
    Xevm(mlirformat::xevm::XevmDialect<'a>),
    Test(test_dialect::TestDialect<'a>),
}

type Pm<'a> = PassManager<'a, Upstream<'a>, ThreadSingle, UpstreamPasses, NoVerify>;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

/// The input of run `stem` (`<file>.<k>`): its own `.in.mlir`, else the corpus's generic form of its
/// file (which names a file without its leading `Dialect__`)
fn input(stem: &str) -> Option<String> {
    let own = fixtures().join(format!("{stem}.in.mlir"));
    if own.exists() {
        return fs::read_to_string(own).ok();
    }
    let name = stem.rsplit_once('.').map_or(stem, |(n, _)| n);
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus/generic");
    fs::read_to_string(corpus.join(format!("{}.mlir", name.strip_prefix("Dialect__").unwrap_or(name)))).ok()
}

/// The group of a fixture: its directory, two levels (`Conversion/ArithToEmitC`)
fn group(stem: &str) -> String {
    let parts: Vec<_> = stem.split("__").collect();
    match parts.as_slice() {
        [a, b, ..] => format!("{a}/{b}"),
        _ => stem.into(),
    }
}

/// What mlir-opt's arguments ask: the pipeline, whether the input is split into chunks, whether
/// the output is thrown away; `Err`: an argument this driver does not understand
struct Args {
    pipeline: String,
    split: bool,
    discard: bool,
}

fn args(lines: &[String]) -> Result<Args, String> {
    let (mut passes, mut nested, mut split, mut discard) = (Vec::new(), None, false, false);
    let mut it = lines.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).peekable();
    while let Some(a) = it.next() {
        match a {
            "-split-input-file" | "--split-input-file" => split = true,
            "-o" => {
                discard = it.next() == Some("/dev/null");
            }
            "-allow-unregistered-dialect" | "--allow-unregistered-dialect" => return Err("unregistered dialects".into()),
            a if a.starts_with("-verify-diagnostics") || a.starts_with("--verify-diagnostics") => return Err("diagnostics".into()),
            a if a.starts_with("-mlir-") || a.starts_with("--mlir-") => {}
            a if a.starts_with("--pass-pipeline=") || a.starts_with("-pass-pipeline=") => {
                let p = a.split_once('=').map(|(_, p)| p.trim_matches(|c| c == '"' || c == '\'')).unwrap_or("");
                nested = Some(p.to_string());
            }
            a if a.starts_with('-') => {
                let a = a.trim_start_matches('-');
                // `-pass="a=1 b=2"` is `pass{a=1 b=2}`
                passes.push(match a.split_once('=') {
                    Some((name, opts)) => format!("{name}{{{}}}", opts.trim_matches(|c| c == '"' || c == '\'')),
                    None => a.to_string(),
                });
            }
            other => return Err(format!("argument `{other}`")),
        }
    }
    let pipeline = match (nested, passes.is_empty()) {
        (Some(p), true) => p,
        (None, _) => format!("builtin.module({})", passes.join(", ")),
        (Some(_), false) => return Err("a pipeline and passes both".into()),
    };
    Ok(Args { pipeline, split, discard })
}

fn chunks(text: &str, split: bool) -> Vec<&str> {
    if split { text.split("// -----").map(|c| c.trim_start_matches('\n')).collect() } else { vec![text] }
}

#[derive(Default, Clone, Copy)]
struct Tally {
    exact: usize,
    mismatch: usize,
    error: usize,
    unsupported: usize,
}

/// One chunk: read, run, printed generic; `Err((unsupported, why))`
fn run_chunk(pm: &Pm<'_>, src: &str) -> Result<String, (bool, String)> {
    let (mut ssa, aliases) = mlirformat::parse::<Upstream<'_>>(src).map_err(|e| (e.msg.starts_with("unregistered op"), format!("read: {e}")))?;
    let top: Vec<OpId> = ssa.block_ops(ssa.top()).collect();
    let [op] = top[..] else { return Err((true, "not one top op".into())) };
    pm.run(&mut ssa, op, &ThreadSingle).map_err(|e| (false, format!("run: {e}")))?;
    let out: &SSA<'_, Upstream<'_>> = &ssa;
    mlirformat::print(out, &aliases, true).map_err(|_| (false, "the printer failed".to_string()))
}

#[test]
fn upstream_passes() {
    let filter = std::env::var("FILTER").ok();
    let show = std::env::var_os("SHOW").is_some();
    let mut groups: BTreeMap<String, Tally> = BTreeMap::new();
    let mut why: BTreeMap<String, usize> = BTreeMap::new();
    let mut stems: Vec<String> = fs::read_dir(fixtures()).unwrap().filter_map(|e| e.ok()?.file_name().into_string().ok()?.strip_suffix(".args").map(String::from)).collect();
    stems.sort();
    for stem in stems.iter().filter(|s| filter.as_deref().is_none_or(|f| s.contains(f))) {
        let t = groups.entry(group(stem)).or_default();
        let lines: Vec<String> = fs::read_to_string(fixtures().join(format!("{stem}.args"))).unwrap().lines().map(String::from).collect();
        let (Some(input), Ok(expected)) = (input(stem), fs::read_to_string(fixtures().join(format!("{stem}.generic.mlir")))) else { continue };
        let unsupported = |t: &mut Tally, why: &mut BTreeMap<String, usize>, n: usize, w: String| {
            t.unsupported += n;
            *why.entry(w).or_default() += n;
        };
        let a = match args(&lines) {
            Ok(a) => a,
            Err(w) => {
                unsupported(t, &mut why, 1, w);
                continue;
            }
        };
        let pm: Pm<'_> = match mlirpass::parse(&a.pipeline) {
            Ok(pm) => pm,
            Err(e) => {
                let n = chunks(&input, a.split).len();
                unsupported(t, &mut why, n, e.0.split_once('`').map_or(e.0.clone(), |(_, r)| r.split('`').next().unwrap_or("").to_string()));
                continue;
            }
        };
        let (ins, outs) = (chunks(&input, a.split), chunks(&expected, a.split));
        for (i, src) in ins.iter().enumerate() {
            if src.trim().is_empty() {
                continue;
            }
            let want = outs.get(i).copied().unwrap_or("");
            // a chunk only mlir-opt's test build reads (pass_fixtures.py): no reference
            if let Some(reason) = want.trim_start().strip_prefix("// UNSUPPORTED: ") {
                unsupported(t, &mut why, 1, reason.trim().to_string());
                continue;
            }
            let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_chunk(&pm, src)));
            match ran {
                Err(_) => {
                    t.error += 1;
                    eprintln!("  panic {stem} #{i}");
                }
                Ok(Ok(_)) if a.discard => t.exact += 1,
                Ok(Ok(got)) if got.trim_end() == want.trim_end() => t.exact += 1,
                Ok(Err(_)) if want.trim().is_empty() => t.exact += 1,
                Ok(Ok(got)) => {
                    t.mismatch += 1;
                    // `DUMP=<dir>`: each mismatch's text and mlir-opt's, whole
                    if let Some(dir) = std::env::var_os("DUMP") {
                        let dir = Path::new(&dir);
                        let _ = fs::create_dir_all(dir);
                        let _ = fs::write(dir.join(format!("{stem}#{i}.got")), &got);
                        let _ = fs::write(dir.join(format!("{stem}#{i}.want")), want);
                    }
                    if show {
                        let d = want.lines().zip(got.lines()).find(|(x, y)| x != y);
                        eprintln!("  mismatch {stem} #{i}: {d:?}");
                    }
                }
                Ok(Err((true, w))) => unsupported(t, &mut why, 1, w.split(": ").last().unwrap_or("").to_string()),
                Ok(Err((false, w))) => {
                    t.error += 1;
                    if show {
                        eprintln!("  error {stem} #{i}: {w}");
                    }
                }
            }
        }
    }
    let mut total = Tally::default();
    eprintln!("{:<44} {:>6} {:>8} {:>6} {:>11}", "", "exact", "mismatch", "error", "unsupported");
    for (g, t) in &groups {
        (total.exact, total.mismatch, total.error, total.unsupported) = (total.exact + t.exact, total.mismatch + t.mismatch, total.error + t.error, total.unsupported + t.unsupported);
        if t.exact + t.mismatch + t.error > 0 {
            eprintln!("{g:<44} {:>6} {:>8} {:>6} {:>11}", t.exact, t.mismatch, t.error, t.unsupported);
        }
    }
    eprintln!("{:<44} {:>6} {:>8} {:>6} {:>11}", "total", total.exact, total.mismatch, total.error, total.unsupported);
    let mut wanted: Vec<_> = why.into_iter().collect();
    wanted.sort_by(|a, b| b.1.cmp(&a.1));
    eprintln!("most wanted: {}", wanted.iter().take(15).map(|(e, n)| format!("{e} ({n})")).collect::<Vec<_>>().join(", "));
}
