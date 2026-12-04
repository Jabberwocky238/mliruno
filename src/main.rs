//! The command line: `mliruno opt` is `mlir-opt` (MLIR text in, passes, MLIR text out) and
//! `mliruno translate` is `mlir-translate`'s export (MLIR text in, mlirtarget's bytes out). Their
//! arguments are the upstream tools' (23.1.5). `.ll` to an object file is mlirllvm's own binary.

use std::io::Read;
use std::process::ExitCode;

#[cfg(not(target_env = "msvc"))]
#[global_allocator]
static JEMALLOC: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let tool = args.next();
    let args: Vec<String> = args.collect();
    let done = match tool.as_deref() {
        Some("opt") => opt(&args),
        Some("translate") => translate(&args),
        _ => Err("usage: mliruno opt <mlir-opt arguments> | mliruno translate <mlir-translate arguments>".into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// `path`'s text, standard input for `-` or none
fn input(path: Option<&str>) -> Result<String> {
    match path {
        None | Some("-") => {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s)?;
            Ok(s)
        }
        Some(path) => Ok(std::fs::read_to_string(path)?),
    }
}

/// `bytes` to `path`, standard output for `-` or none
fn output(path: Option<&str>, bytes: &[u8]) -> Result<()> {
    match path {
        None | Some("-") => std::io::Write::write_all(&mut std::io::stdout(), bytes)?,
        Some(path) => std::fs::write(path, bytes)?,
    }
    Ok(())
}

/// `mlir-opt`: the passes `--pass-pipeline` (or the pass flags) names, run on MLIR text.
fn opt(args: &[String]) -> Result<()> {
    let passes = mlirpass::passes();
    let inv = mlirpass::Invocation::parse(&passes, args)?;
    let src = input(inv.input.as_deref())?;
    // The one thread pool everything runs on (one thread under `--mlir-disable-threading`).
    let pool = moremath::ThreadMulti::default();
    let x = inv.executor(&pool);
    let out = inv.run(&src, &x)?;
    output(inv.output.as_deref(), out.as_bytes())
}

/// `mlir-translate`'s export: the module (after no pass) in the format its flag names.
fn translate(args: &[String]) -> Result<()> {
    let (mut format, mut input_path, mut output_path) = (None, None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--mlir-to-llvmir" => format = Some("llvm-ir"),
            "--serialize-spirv" => format = Some("spirv"),
            "--spirv-to-glsl" => format = Some("glsl"),
            "-o" => output_path = it.next().cloned(),
            _ if a.starts_with("-o=") => output_path = Some(a[3..].to_owned()),
            _ if a.starts_with('-') && a != "-" => return Err(format!("translate: unknown argument {a}").into()),
            _ => input_path = Some(a.clone()),
        }
    }
    let format = format.ok_or("translate: one of --mlir-to-llvmir, --serialize-spirv, --spirv-to-glsl")?;
    let src = input(input_path.as_deref())?;
    let mlirformat::Module { items, ir } = mlirformat::MlirOpt::upstream().parse(&src)?;
    let ops: Vec<mlirformat::Operation<'_>> = items.into_iter().filter_map(|i| if let mlirformat::Item::Op(o) = i { Some(o) } else { None }).collect();
    // SPIR-V and GLSL take the `spirv.module`, wherever it is (as `mlir-translate` does); LLVM IR the top op
    let op = if format == "llvm-ir" { ops.first() } else { find(&ir, &ops, "spirv.module") }.ok_or("no op to write")?;
    let pool = moremath::ThreadMulti::default();
    let bytes = mlirtarget::Writers::builtin().write(format, &ir, op, &pool)?;
    output(output_path.as_deref(), &bytes)
}

/// The first op named `name` among `ops` and the ops nested in them
fn find<'o, 'a>(ir: &'o mlirformat::Ir<'a>, ops: &'o [mlirformat::Operation<'a>], name: &str) -> Option<&'o mlirformat::Operation<'a>> {
    ops.iter().find_map(|o| if o.name == name { Some(o) } else { o.regions.iter().flat_map(|r| ir.blocks(*r)).find_map(|b| find(ir, &ir.node(*b).ops, name)) })
}
