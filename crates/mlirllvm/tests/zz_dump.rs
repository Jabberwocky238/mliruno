//! TEMPORARY (verification only): each slot backend's code for the test modules at O0 and O1 as
//! JSON in `$DUMP_DIR/<target>[-o1]-<module>.json`, for an emulator to run.
#![cfg(feature = "std")]

use mlirllvm::Optimism;
use mlirpass::{Body, Ctx, Emit, Interfaces, OptLevel};
use std::fmt::Write as _;

fn dump(target: &str, module: &str, codes: Result<Vec<mlirllvm::MachineCode>, mlirformat::Error>) {
    let dir = std::env::var("DUMP_DIR").expect("DUMP_DIR");
    let path = format!("{dir}/{target}-{module}.json");
    let codes = match codes {
        Ok(c) => c,
        Err(e) => {
            std::fs::write(path, format!("{{\"error\": {:?}}}", e.0)).unwrap();
            return;
        }
    };
    let mut out = String::from("{\"functions\": [");
    for (i, c) in codes.iter().enumerate() {
        let hex: String = c.bytes.iter().map(|b| format!("{b:02x}")).collect();
        let relocs: Vec<String> = c.relocs.iter().map(|r| format!("[{}, {:?}, {:?}]", r.offset, r.symbol, format!("{:?}", r.kind))).collect();
        let _ = write!(out, "{}{{\"name\": {:?}, \"code\": {:?}, \"relocs\": [{}]}}", if i > 0 { ", " } else { "" }, c.name, hex, relocs.join(", "));
    }
    out.push_str("]}");
    std::fs::write(path, out).unwrap();
}

#[test]
fn zz_dump() {
    if std::env::var("DUMP_DIR").is_err() {
        return;
    }
    let opt = mlirformat::MlirOpt::upstream();
    let interfaces = Interfaces::upstream();
    for (module, src) in [("run32", include_str!("machine_code/run32.mlir")), ("run32f", include_str!("machine_code/run32f.mlir")), ("run", include_str!("machine_code/run.mlir"))] {
        let mut b = Body::parse(Ctx::new(&opt, &interfaces), src).unwrap();
        let root = b.root;
        OptLevel::O0.pipeline().unwrap().run(&mut b, root).unwrap();
        for (suffix, optimism) in [("", Optimism::O0), ("-o1", Optimism::O1)] {
            #[cfg(feature = "target.riscv32")]
            dump(&format!("riscv32{suffix}"), module, mlirllvm::Riscv32Emit { optimism }.emit(&b, b.root));
            #[cfg(feature = "target.x86")]
            dump(&format!("x86{suffix}"), module, mlirllvm::X86Emit { optimism }.emit(&b, b.root));
            #[cfg(feature = "target.mips32")]
            dump(&format!("mips32{suffix}"), module, mlirllvm::Mips32Emit { optimism }.emit(&b, b.root));
            #[cfg(feature = "target.mips64")]
            dump(&format!("mips64{suffix}"), module, mlirllvm::Mips64Emit { optimism }.emit(&b, b.root));
        }
    }
}
