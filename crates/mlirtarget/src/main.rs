use std::io::Read;
use std::process::ExitCode;

use mlirtarget::mlirpass::{Ctx, Interfaces, Invocation};
use mlirtarget::mlirpass::mlirformat::MlirOpt;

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

fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let (passes, opt, interfaces) = (mlirtarget::passes(), MlirOpt::upstream(), Interfaces::upstream());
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
    match inv.output.as_deref() {
        None | Some("-") => print!("{out}"),
        Some(path) => std::fs::write(path, out)?,
    }
    Ok(())
}
