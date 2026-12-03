//! `.ll` → llvm-dialect MLIR text: `cargo run -p mlirbytecode --example ll2mlir -- x.ll`; with
//! `--bc out.bc`, written as bitcode; with `--from-bc` (a .bc file), read and printed as LLVM IR;
//! with `--ll`, read and written back as LLVM IR; with `--dump`, each op of the parsed module with its attributes (what the exporter reads).
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out_at = args.iter().position(|a| a == "--bc").map(|i| i + 1);
    let path = args.iter().enumerate().find(|(i, a)| !a.starts_with("--") && Some(*i) != out_at).map(|(_, a)| a).expect("a .ll file");
    if args.iter().any(|a| a == "--from-bc") {
        // bitcode → our LLVM IR
        let bytes = std::fs::read(path).unwrap();
        let fmt = mlirbytecode::LlvmBitcodeFormat::default();
        let op = fmt.read_bitcode(&bytes).unwrap_or_else(|e| {
            eprintln!("error: {}", e.0);
            std::process::exit(1)
        });
        match mlirbytecode::LlvmIrFormat::source(&op.ir, op.first_op().expect("an op")) {
            Ok(t) => print!("{t}"),
            Err(e) => {
                eprintln!("error: {}", e.0);
                std::process::exit(1)
            }
        }
        return;
    }
    let src = std::fs::read_to_string(path).unwrap();
    if let Some(out) = args.iter().position(|a| a == "--bc").and_then(|i| args.get(i + 1)) {
        // LLVM IR → llvm dialect → bitcode
        let op = mlirbytecode::LlvmIrFormat::default().read_source(&src).unwrap_or_else(|e| {
            eprintln!("error: {}", e.0);
            std::process::exit(1)
        });
        match mlirbytecode::LlvmBitcodeFormat::bitcode(&op.ir, op.first_op().expect("an op")) {
            Ok(b) => std::fs::write(out, b).unwrap(),
            Err(e) => {
                eprintln!("error: {}", e.0);
                std::process::exit(1)
            }
        }
        return;
    }
    if args.iter().any(|a| a == "--ll") {
        let op = mlirbytecode::LlvmIrFormat::default().read_source(&src).unwrap_or_else(|e| {
            eprintln!("error: {}", e.0);
            std::process::exit(1)
        });
        match mlirbytecode::LlvmIrFormat::source(&op.ir, op.first_op().expect("an op")) {
            Ok(t) => print!("{t}"),
            Err(e) => {
                eprintln!("error: {}", e.0);
                std::process::exit(1)
            }
        }
        return;
    }
    if args.iter().any(|a| a == "--dump") {
        let op = mlirbytecode::LlvmIrFormat::default().read_source(&src).unwrap_or_else(|e| panic!("{}", e.0));
        let ir = mlirformat::Index::new(&op.ir, op.first_op().expect("an op")).unwrap();
        let (n, ..) = ir.counts();
        for i in 0..n {
            let o = &ir[mlirformat::numbering::OpId(i as u32)];
            println!("{} {:?}", o.name, o.all_attrs().iter().map(|a| format!("{} = {:?}", a.name, a.value)).collect::<Vec<_>>());
            for r in &o.results {
                println!("    -> {:?} / {}", ir[*r].ty, ir[*r].ty);
            }
        }
        return;
    }
    match mlirbytecode::LlvmIrFormat::to_mlir(&src) {
        Ok(t) => print!("{t}"),
        Err(e) => {
            eprintln!("error: {}", e.0);
            std::process::exit(1)
        }
    }
}
