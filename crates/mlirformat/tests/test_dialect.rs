//! MLIR's `test` dialect (mlir/test/lib/Dialect/Test), `test_dialect/`, composed with the upstream
//! dialects in a registry (P4-4): every chunk of the corpus that holds a `test.*` op read with it, in
//! the generic form, the custom form mlir-opt prints and the upstream source.

mod common;

/// The dialect: the files of `tests/test_dialect/`
mod test_dialect {
    mod plugin;
    mod rules;
    mod test;
    mod test_ops;

    pub use test::TestDialect;
}

use std::fs;
use std::path::{Path, PathBuf};

use common::Fixtures;
use mlircontext::SSA;
use mlirformat::mlir;

/// The upstream dialects and `test`, composed statically (SPEC phase 4, P4-4)
#[mlir::registry]
enum WithTest<'a> {
    Builtin(mlirformat::builtin::BuiltinDialect<'a>),
    #[cfg(feature = "dialect.acc")]
    Acc(mlirformat::acc::AccDialect<'a>),
    #[cfg(feature = "dialect.affine")]
    Affine(mlirformat::affine::AffineDialect<'a>),
    #[cfg(feature = "dialect.amdgpu")]
    Amdgpu(mlirformat::amdgpu::AmdgpuDialect<'a>),
    #[cfg(feature = "dialect.arith")]
    Arith(mlirformat::arith::ArithDialect<'a>),
    #[cfg(feature = "dialect.arm_neon")]
    ArmNeon(mlirformat::arm_neon::ArmNeonDialect<'a>),
    #[cfg(feature = "dialect.arm_sme")]
    ArmSme(mlirformat::arm_sme::ArmSmeDialect<'a>),
    #[cfg(feature = "dialect.arm_sve")]
    ArmSve(mlirformat::arm_sve::ArmSveDialect<'a>),
    #[cfg(feature = "dialect.async")]
    Async(mlirformat::r#async::AsyncDialect<'a>),
    #[cfg(feature = "dialect.bufferization")]
    Bufferization(mlirformat::bufferization::BufferizationDialect<'a>),
    #[cfg(feature = "dialect.cf")]
    Cf(mlirformat::cf::CfDialect<'a>),
    #[cfg(feature = "dialect.complex")]
    Complex(mlirformat::complex::ComplexDialect<'a>),
    #[cfg(feature = "dialect.emitc")]
    Emitc(mlirformat::emitc::EmitcDialect<'a>),
    #[cfg(feature = "dialect.func")]
    Func(mlirformat::func::FuncDialect<'a>),
    #[cfg(feature = "dialect.gpu")]
    Gpu(mlirformat::gpu::GpuDialect<'a>),
    #[cfg(feature = "dialect.index")]
    Index(mlirformat::index::IndexDialect<'a>),
    #[cfg(feature = "dialect.irdl")]
    Irdl(mlirformat::irdl::IrdlDialect<'a>),
    #[cfg(feature = "dialect.linalg")]
    Linalg(mlirformat::linalg::LinalgDialect<'a>),
    #[cfg(feature = "dialect.llvm")]
    Llvm(mlirformat::llvm::LlvmDialect<'a>),
    #[cfg(feature = "dialect.math")]
    Math(mlirformat::math::MathDialect<'a>),
    #[cfg(feature = "dialect.memref")]
    Memref(mlirformat::memref::MemrefDialect<'a>),
    #[cfg(feature = "dialect.ml_program")]
    MlProgram(mlirformat::ml_program::MlProgramDialect<'a>),
    #[cfg(feature = "dialect.mpi")]
    Mpi(mlirformat::mpi::MpiDialect<'a>),
    #[cfg(feature = "dialect.nvgpu")]
    Nvgpu(mlirformat::nvgpu::NvgpuDialect<'a>),
    #[cfg(feature = "dialect.nvvm")]
    Nvvm(mlirformat::nvvm::NvvmDialect<'a>),
    #[cfg(feature = "dialect.omp")]
    Omp(mlirformat::omp::OmpDialect<'a>),
    #[cfg(feature = "dialect.pdl")]
    Pdl(mlirformat::pdl::PdlDialect<'a>),
    #[cfg(feature = "dialect.pdl_interp")]
    PdlInterp(mlirformat::pdl_interp::PdlInterpDialect<'a>),
    #[cfg(feature = "dialect.ptr")]
    Ptr(mlirformat::ptr::PtrDialect<'a>),
    #[cfg(feature = "dialect.quant")]
    Quant(mlirformat::quant::QuantDialect<'a>),
    #[cfg(feature = "dialect.rocdl")]
    Rocdl(mlirformat::rocdl::RocdlDialect<'a>),
    #[cfg(feature = "dialect.scf")]
    Scf(mlirformat::scf::ScfDialect<'a>),
    #[cfg(feature = "dialect.shape")]
    Shape(mlirformat::shape::ShapeDialect<'a>),
    #[cfg(feature = "dialect.shard")]
    Shard(mlirformat::shard::ShardDialect<'a>),
    #[cfg(feature = "dialect.smt")]
    Smt(mlirformat::smt::SmtDialect<'a>),
    #[cfg(feature = "dialect.sparse_tensor")]
    SparseTensor(mlirformat::sparse_tensor::SparseTensorDialect<'a>),
    #[cfg(feature = "dialect.spirv")]
    Spirv(mlirformat::spirv::SpirvDialect<'a>),
    #[cfg(feature = "dialect.tensor")]
    Tensor(mlirformat::tensor::TensorDialect<'a>),
    #[cfg(feature = "dialect.tosa")]
    Tosa(mlirformat::tosa::TosaDialect<'a>),
    #[cfg(feature = "dialect.transform")]
    Transform(mlirformat::transform::TransformDialect<'a>),
    #[cfg(feature = "dialect.ub")]
    Ub(mlirformat::ub::UbDialect<'a>),
    #[cfg(feature = "dialect.vcix")]
    Vcix(mlirformat::vcix::VcixDialect<'a>),
    #[cfg(feature = "dialect.vector")]
    Vector(mlirformat::vector::VectorDialect<'a>),
    #[cfg(feature = "dialect.wasmssa")]
    Wasmssa(mlirformat::wasmssa::WasmssaDialect<'a>),
    #[cfg(feature = "dialect.x86")]
    X86(mlirformat::x86::X86Dialect<'a>),
    #[cfg(feature = "dialect.xegpu")]
    Xegpu(mlirformat::xegpu::XegpuDialect<'a>),
    #[cfg(feature = "dialect.xevm")]
    Xevm(mlirformat::xevm::XevmDialect<'a>),
    Test(test_dialect::TestDialect<'a>),
}

/// A text read with [`WithTest`], and the attribute aliases it defines
type Read<'a> = (SSA<'a, WithTest<'a>>, Vec<(String, String)>);

/// Whether `src` holds a `test.*` op, in either form
fn has_test_op(src: &str) -> bool {
    src.contains("\"test.") || src.split(|c: char| c.is_whitespace() || c == '=').any(|w| w.starts_with("test.") && w.len() > 5)
}

/// The files of `sub` (`generic`, `upstream` or `custom`) with a `test.*` op: all, not a sample
fn files(sub: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(Fixtures::at(sub)).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "mlir")).filter(|p| has_test_op(&fs::read_to_string(p).unwrap())).collect();
    files.sort();
    files
}

fn read(src: &str) -> Result<Read<'_>, String> {
    mlirformat::parse::<WithTest<'_>>(src).map_err(|e| at_line(&e.to_string(), src))
}

/// `msg` (`line:col: ..`) with the line of `src` it is at
fn at_line(msg: &str, src: &str) -> String {
    let line = msg.split(':').next().and_then(|l| l.parse::<usize>().ok()).and_then(|l| src.lines().nth(l.saturating_sub(1)));
    match line {
        Some(l) => format!("{msg}\n    | {}", l.trim()),
        None => msg.to_string(),
    }
}

/// Printed in the custom form and read back, the same ops: the same generic form
fn roundtrip(src: &str) -> Result<(), String> {
    let (ssa, aliases) = read(src)?;
    let text = mlirformat::print(&ssa, &aliases, false).unwrap();
    let (again, again_aliases) = mlirformat::parse::<WithTest<'_>>(&text).map_err(|e| format!("reparse: {}", at_line(&e.to_string(), &text)))?;
    let (was, back) = (mlirformat::print(&ssa, &aliases, true).unwrap(), mlirformat::print(&again, &again_aliases, true).unwrap());
    if was == back {
        return Ok(());
    }
    let at = was.lines().zip(back.lines()).position(|(a, b)| a != b).unwrap_or(0);
    let near = |t: &str| t.lines().skip(at.saturating_sub(1)).take(3).map(str::trim).collect::<Vec<_>>().join(" ");
    Err(format!("print/parse mismatch: read `{}` / reread `{}`\n{text}", near(&was), near(&back)))
}

/// The chunks mlir-opt refuses (`fixtures/rejected/<name>.txt`): `<chunk>\t<parse|verify>\t..`
fn rejected(path: &Path, i: usize) -> bool {
    let list = fs::read_to_string(Fixtures::dir().join("rejected").join(path.with_extension("txt").file_name().unwrap())).unwrap_or_default();
    list.lines().any(|l| l.split('\t').next().and_then(|k| k.parse::<usize>().ok()) == Some(i))
}

/// Whether mlir-opt refuses chunk `i` of `path` as it reads it (`<chunk>\tparse\t..`)
fn rejected_on_parse(path: &Path, i: usize) -> bool {
    let list = fs::read_to_string(Fixtures::dir().join("rejected").join(path.with_extension("txt").file_name().unwrap())).unwrap_or_default();
    list.lines().any(|l| {
        let mut f = l.split('\t');
        f.next().and_then(|k| k.parse::<usize>().ok()) == Some(i) && f.next() == Some("parse")
    })
}

/// `check` on each chunk of each file of `sub` with a `test.*` op, the failures together; the
/// chunks P1-7 excludes (`fixtures/excluded.txt`: ops of no dialect, the `test.*` ops `TestOps.td`
/// does not define) left out
fn each_chunk(sub: &str, check: impl Fn(&Path, usize, &str) -> Result<(), String>) {
    let excluded = Fixtures::excluded();
    let key = if sub == "custom" { "generic" } else { sub };
    let (mut total, mut failures) = (0, Vec::new());
    for path in files(sub) {
        let src = fs::read_to_string(&path).unwrap();
        let skip = excluded.get(&format!("{key}/{}", path.file_name().unwrap().to_string_lossy()));
        for (i, chunk) in src.split("// -----").enumerate() {
            if !has_test_op(chunk) || skip.is_some_and(|s| s.contains(&i)) {
                continue;
            }
            total += 1;
            if let Err(e) = check(&path, i, chunk.trim_start_matches('-')) {
                failures.push(format!("{}#{i}: {e}", path.file_name().unwrap().to_string_lossy()));
            }
        }
    }
    assert!(total > 0, "no chunk of `{sub}` has a test op");
    assert!(failures.is_empty(), "{}/{total} chunks failed:\n{}", failures.len(), failures.join("\n\n"));
}

#[test]
fn every_test_op_is_registered() {
    let names: Vec<_> = <WithTest<'_> as mlircontext::Registry>::specs().into_iter().map(|s| s.name).filter(|n| n.starts_with("test.")).collect();
    assert!(names.len() > 500, "{} test ops", names.len());
}

#[test]
fn generic_form_roundtrips() {
    each_chunk("generic", |_, _, src| roundtrip(src));
}

#[test]
fn custom_form_roundtrips() {
    each_chunk("custom", |_, _, src| roundtrip(src));
}

#[test]
fn upstream_sources_roundtrip() {
    each_chunk("upstream", |path, i, src| if rejected(path, i) { Ok(()) } else { roundtrip(src) });
}

/// The chunks with a test op printed in the custom form as mlir-opt prints them (`fixtures/custom`)
#[test]
fn custom_form_matches_mlir_opt() {
    Fixtures::check_dialect_with("test", |chunk| {
        let (ssa, aliases) = mlirformat::parse::<WithTest<'_>>(chunk).map_err(|e| format!("parse: {e}"))?;
        mlirformat::print(&ssa, &aliases, false).map_err(|_| "the printer failed".to_string())
    });
}

/// The chunks of the test dialect's attributes and types mlir-opt does not read: this crate reads
/// (and verifies) them not either
#[test]
fn rejections_match_mlir_opt() {
    let (mut total, mut failures) = (0, Vec::new());
    for path in fs::read_dir(Fixtures::at("upstream")).unwrap().map(|e| e.unwrap().path()) {
        let src = fs::read_to_string(&path).unwrap();
        for (i, chunk) in src.split("// -----").enumerate() {
            if !(chunk.contains("#test.") || chunk.contains("!test.")) || !rejected_on_parse(&path, i) {
                continue;
            }
            total += 1;
            if mlirformat::parse::<WithTest<'_>>(chunk.trim_start_matches('-')).is_ok_and(|(ssa, _)| mlirformat::verify(&ssa).is_ok()) {
                failures.push(format!("{}#{i}", path.file_name().unwrap().to_string_lossy()));
            }
        }
    }
    assert!(total > 0, "no rejected chunk of the test dialect's attributes or types");
    assert!(failures.is_empty(), "read although mlir-opt does not: {}", failures.join(", "));
}

/// A text of `TEST_DIALECT_SRC` read, printed and read back: for looking into one failure
/// (`TEST_DIALECT_SRC=... cargo test --test test_dialect -- --ignored one_text`)
#[test]
#[ignore]
fn one_text() {
    let src = std::env::var("TEST_DIALECT_SRC").expect("TEST_DIALECT_SRC");
    match roundtrip(&src) {
        Ok(()) => {
            let (ssa, aliases) = read(&src).unwrap();
            println!("ok:\n{}", mlirformat::print(&ssa, &aliases, false).unwrap());
        }
        Err(e) => panic!("{e}"),
    }
}
