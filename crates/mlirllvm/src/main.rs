//! `mlirllvm`: LLVM IR (`.ll`) to an object file, as `llc -filetype=obj` does; with `-S`, the
//! module after the passes of the level written back as LLVM IR, as `opt -O<n> -S` does.
//!
//! ```text
//! mlirllvm [-O0|-O1|-O2|-O3] [-mtriple=<triple>] [-filetype=obj] [-S] [-o <out>] [<in.ll>|-]
//! ```
//!
//! The triple is `-mtriple`'s, else the module's `target triple`. With no `-o` the object is
//! written beside the input as `<stem>.o` (to standard output when the input is); the LLVM IR of
//! `-S`, with no `-o`, to standard output. The functions
//! are compiled on a thread pool (`moremath::ThreadMulti`), `--threads=1` on one thread.

use std::io::{Read, Write};
use std::path::Path;
use std::process::ExitCode;

use mlirllvm::{OptLevel, Registry, Target, compile, write};

/// What the command line asks for.
struct Args {
    input: Option<String>,
    output: Option<String>,
    triple: Option<String>,
    level: OptLevel,
    threads: Option<usize>,
    /// `-print-lir`: the legalized functions to standard error.
    print_lir: bool,
    /// `-S`: LLVM IR out, not an object.
    ir: bool,
}

impl Args {
    fn parse(args: impl IntoIterator<Item = String>) -> Result<Args, String> {
        let mut out = Args { input: None, output: None, triple: None, level: OptLevel::O2, threads: None, print_lir: false, ir: false };
        let mut args = args.into_iter();
        while let Some(a) = args.next() {
            // `-x=v`, `--x=v` and `-x v` alike
            let flag = a.trim_start_matches('-');
            let (name, inline) = match flag.split_once('=') {
                Some((n, v)) => (n, Some(v.to_string())),
                None => (flag, None),
            };
            let mut value = |what: &str| inline.clone().or_else(|| args.next()).ok_or_else(|| format!("{what} needs a value"));
            match name {
                _ if !a.starts_with('-') || a == "-" => {
                    if out.input.replace(a.clone()).is_some() {
                        return Err("more than one input".into());
                    }
                }
                "O0" => out.level = OptLevel::O0,
                "O1" => out.level = OptLevel::O1,
                "O2" => out.level = OptLevel::O2,
                "O3" => out.level = OptLevel::O3,
                "O" => {
                    out.level = match value("-O")?.as_str() {
                        "0" => OptLevel::O0,
                        "1" => OptLevel::O1,
                        "2" => OptLevel::O2,
                        "3" => OptLevel::O3,
                        v => return Err(format!("-O={v}: not 0 to 3")),
                    }
                }
                "o" => out.output = Some(value("-o")?),
                "mtriple" => out.triple = Some(value("-mtriple")?),
                "filetype" => {
                    let v = value("-filetype")?;
                    if v != "obj" {
                        return Err(format!("-filetype={v}: only obj is written"));
                    }
                }
                "threads" => out.threads = Some(value("--threads")?.parse().map_err(|_| "--threads takes a number")?),
                "print-lir" => out.print_lir = true,
                "S" => out.ir = true,
                "h" | "help" => return Err(USAGE.into()),
                _ => return Err(format!("unknown option {a}\n{USAGE}")),
            }
        }
        Ok(out)
    }
}

const USAGE: &str = "usage: mlirllvm [-O0|-O1|-O2|-O3] [-mtriple=<triple>] [-filetype=obj] [-S] [-o <out>] [--threads=<n>] [-print-lir] [<in.ll>|-]";

fn run(args: Args) -> Result<(), String> {
    let src = match args.input.as_deref() {
        None | Some("-") => {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s).map_err(|e| format!("<stdin>: {e}"))?;
            s
        }
        Some(path) => std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?,
    };
    let name = args.input.as_deref().unwrap_or("<stdin>");
    let m = mlirllvm::parse(&src).map_err(|e| format!("{name}: {e}"))?;
    let registry = Registry::builtin();
    if args.ir {
        let mut m = m;
        let passes = registry.passes();
        let pipeline = passes.level(args.level);
        match args.threads {
            Some(1) => pipeline.run(&mut m, &moremath::ThreadSingle),
            _ => pipeline.run(&mut m, &moremath::ThreadMulti::default()),
        }
        let text = m.to_string();
        return match args.output.as_deref() {
            None | Some("-") => std::io::stdout().write_all(text.as_bytes()).map_err(|e| format!("<stdout>: {e}")),
            Some(o) => std::fs::write(o, text).map_err(|e| format!("{o}: {e}")),
        };
    }
    let triple = args.triple.as_deref().or(m.triple.as_deref()).ok_or("no -mtriple and no target triple in the module")?;
    let target = Target::parse(triple).map_err(|e| e.0)?;
    let intrinsics = registry.intrinsics();
    if args.print_lir {
        let mut m = m.clone();
        let legal = target.legal();
        intrinsics.check(&mut m).and_then(|()| intrinsics.lower(&mut m, &legal)).map_err(|e| format!("{name}: {e}"))?;
        for f in mlirllvm::legalize(&m, &legal, intrinsics).map_err(|e| format!("{name}: {e}"))? {
            eprintln!("{f}");
        }
    }
    let compiled = match args.threads {
        Some(1) => compile(&m, &registry, target, args.level, &moremath::ThreadSingle),
        _ => compile(&m, &registry, target, args.level, &moremath::ThreadMulti::default()),
    }
    .map_err(|e| format!("{name}: {e}"))?;
    let bytes = write(target, &compiled).map_err(|e| format!("{name}: {e}"))?;
    let output = match (args.output, args.input.as_deref()) {
        (Some(o), _) => o,
        (None, None | Some("-")) => "-".into(),
        (None, Some(i)) => Path::new(i).with_extension("o").to_string_lossy().into_owned(),
    };
    if output == "-" {
        std::io::stdout().write_all(&bytes).map_err(|e| format!("<stdout>: {e}"))
    } else {
        std::fs::write(&output, bytes).map_err(|e| format!("{output}: {e}"))
    }
}

fn main() -> ExitCode {
    match Args::parse(std::env::args().skip(1)).and_then(run) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mlirllvm: {e}");
            ExitCode::FAILURE
        }
    }
}
