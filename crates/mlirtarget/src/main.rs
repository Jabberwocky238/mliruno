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
/// `--target=<triple>` at `-O0`..`-O3`.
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
    let src = match inv.input.as_deref() {
        None | Some("-") => {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s)?;
            s
        }
        Some(path) => std::fs::read_to_string(path)?,
    };
    let out = inv.run(Ctx::new(&opt, &interfaces), &src)?;
    match llc.emit.as_deref() {
        None => {}
        Some("obj") => {
            let triple = llc.triple.as_deref().ok_or("--emit=obj needs --target=<triple>")?;
            let target = mlirtarget::object::Target::parse(triple)?;
            let mut body = mlirpass::Body::parse(Ctx::new(&opt, &interfaces), &out)?;
            let root = body.root;
            llc.level.pipeline()?.run(&mut body, root)?;
            let code = mlirtarget::object::compile(&body, root, target, llc.level)?;
            let bytes = mlirtarget::object::write(target, &code)?;
            match inv.output.as_deref() {
                None | Some("-") => std::io::Write::write_all(&mut std::io::stdout(), &bytes)?,
                Some(path) => std::fs::write(path, bytes)?,
            }
            return Ok(());
        }
        Some(other) => return Err(format!("--emit={other}: only obj is written (asm comes with the assembly printer)").into()),
    }
    match inv.output.as_deref() {
        None | Some("-") => print!("{out}"),
        Some(path) => std::fs::write(path, out)?,
    }
    Ok(())
}
