use std::io::Read;
use std::process::ExitCode;

use mlirpass::{Ctx, Interfaces, Invocation};
use mlirformat::MlirOpt;

#[cfg(not(target_env = "msvc"))]
#[global_allocator]
static JEMALLOC: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// What `llc` would be asked, taken out of the arguments before `mlir-opt`'s are parsed:
/// `--emit=obj` writes an object file of the (llvm dialect) module after its passes, for
/// `--target=<triple>` at `-O0`..`-O3`; `--emit=llvm` / `--emit=bc` write it as LLVM IR / bitcode.
struct Llc {
    emit: Option<String>,
    triple: Option<String>,
    level: mlirpass::OptLevel,
}

impl Llc {
    fn take(args: &[String]) -> Result<(Llc, Vec<String>), String> {
        let mut llc = Llc { emit: None, triple: None, level: mlirpass::OptLevel::O0 };
        let mut rest = Vec::new();
        for a in args {
            if let Some(v) = a.strip_prefix("--emit=") {
                llc.emit = Some(v.to_string());
            } else if let Some(v) = a.strip_prefix("--target=").or_else(|| a.strip_prefix("--mtriple=")) {
                llc.triple = Some(v.to_string());
            } else if let Some(n) = a.strip_prefix("-O").filter(|n| n.len() == 1) {
                llc.level = match n {
                    "0" => mlirpass::OptLevel::O0,
                    "1" => mlirpass::OptLevel::O1,
                    "2" => mlirpass::OptLevel::O2,
                    "3" => mlirpass::OptLevel::O3,
                    _ => return Err(format!("unknown optimization level {a}")),
                };
            } else {
                rest.push(a.clone());
            }
        }
        Ok((llc, rest))
    }
}

fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let (passes, opt, interfaces) = (mlirtarget::passes(), MlirOpt::upstream(), Interfaces::upstream());
    let (llc, args) = Llc::take(args)?;
    let args = &args[..];
    let inv = Invocation::parse(&passes, args)?;
    let bytes = match inv.input.as_deref() {
        None | Some("-") => {
            let mut b = Vec::new();
            std::io::stdin().read_to_end(&mut b)?;
            b
        }
        Some(path) => std::fs::read(path)?,
    };
    // LLVM IR (`.ll`) and bitcode (`.bc`) come in as the llvm dialect, as `mlir-translate --import-llvm`
    let src = if mlirbytecode::Read::recognizes(&mlirbytecode::LlvmBitcodeFormat::default(), &bytes) {
        mlirbytecode::LlvmBitcodeFormat::to_mlir(&bytes)?
    } else {
        let text = String::from_utf8(bytes).map_err(|_| "the input is not text, LLVM IR or bitcode")?;
        if mlirbytecode::Read::recognizes(&mlirbytecode::LlvmIrFormat::default(), text.as_bytes()) { mlirbytecode::LlvmIrFormat::to_mlir(&text)? } else { text }
    };
    // The one thread pool everything below runs on (one thread under `--mlir-disable-threading`).
    let pool = moremath::ThreadMulti::default();
    let x = inv.executor(&pool);
    let out = inv.run(Ctx::new(&opt, &interfaces), &src, &x)?;
    match llc.emit.as_deref() {
        None => {}
        Some("obj") => {
            let triple = llc.triple.as_deref().ok_or("--emit=obj needs --target=<triple>")?;
            let target = mlirtarget::object::Target::parse(triple)?;
            let mut body = mlirpass::Body::parse(Ctx::new(&opt, &interfaces), &out, &x)?;
            let root = body.root;
            llc.level.pipeline()?.run(&mut body, root, &x)?;
            let code = mlirtarget::object::compile(&body, root, target, llc.level, &x)?;
            let bytes = mlirtarget::object::write(target, &code)?;
            match inv.output.as_deref() {
                None | Some("-") => std::io::Write::write_all(&mut std::io::stdout(), &bytes)?,
                Some(path) => std::fs::write(path, bytes)?,
            }
            return Ok(());
        }
        // the module after its passes as LLVM IR or bitcode, as `mlir-translate --mlir-to-llvmir`
        Some(kind @ ("llvm" | "bc")) => {
            let op = opt.parse_op(&out)?;
            let bytes = if kind == "llvm" { mlirbytecode::LlvmIrFormat::source(&op)?.into_bytes() } else { mlirbytecode::LlvmBitcodeFormat::bitcode(&op)? };
            match inv.output.as_deref() {
                None | Some("-") => std::io::Write::write_all(&mut std::io::stdout(), &bytes)?,
                Some(path) => std::fs::write(path, bytes)?,
            }
            return Ok(());
        }
        Some(other) => return Err(format!("--emit={other}: obj, llvm and bc are written (asm comes with the assembly printer)").into()),
    }
    match inv.output.as_deref() {
        None | Some("-") => print!("{out}"),
        Some(path) => std::fs::write(path, out)?,
    }
    Ok(())
}
