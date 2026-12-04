//! P3A-2's extension: an intrinsic mlirllvm does not have, registered through `Plugin`; a `.ll`
//! calling it compiles to an object file for this machine, which `cc` links and runs. Skipped
//! (with a note) where there is no `cc` or no backend for this machine.

use std::process::Command;

use mlirllvm::{BinOp, Error, Expand, Intrinsic, Lowering, OptLevel, Plugin, Prop, Registry, Sig, Target};

/// `llvm.test.twice`: `a + a`.
struct Twice;

impl Intrinsic for Twice {
    fn name(&self) -> &str {
        "llvm.test.twice"
    }
    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyInt]
    }
    fn params(&self) -> Vec<Sig> {
        vec![Sig::Match(0)]
    }
    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem]
    }
    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let a = x.arg(0);
        let r = x.bin(BinOp::Add, a.clone(), a);
        x.replace(r);
        Ok(Lowering::Expanded)
    }
}

struct TestPlugin;

impl Plugin for TestPlugin {
    fn register(&self, r: &mut Registry<'_>) {
        r.intrinsic(Box::new(Twice));
    }
}

const SRC: &str = "declare i32 @llvm.test.twice.i32(i32)

define i32 @twice_plus_one(i32 %a) {
  %1 = call i32 @llvm.test.twice.i32(i32 %a)
  %2 = add i32 %1, 1
  ret i32 %2
}
";

const DRIVER: &str = "int twice_plus_one(int);
int main(void) { return twice_plus_one(20) == 41 && twice_plus_one(-3) == -5 ? 0 : 1; }
";

/// This machine's triple, if mlirllvm has a backend for it.
fn host() -> Option<&'static str> {
    match (std::env::consts::ARCH, std::env::consts::OS) {
        ("aarch64", "macos") => Some("arm64-apple-macosx14.0"),
        ("x86_64", "macos") => Some("x86_64-apple-macosx14.0"),
        ("aarch64", "linux") => Some("aarch64-linux-gnu"),
        ("x86_64", "linux") => Some("x86_64-linux-gnu"),
        _ => None,
    }
}

#[test]
fn an_unregistered_intrinsic_is_refused() {
    let m = mlirllvm::parse(SRC).unwrap();
    let target = Target::parse(host().unwrap_or("x86_64-linux-gnu")).unwrap();
    let r = Registry::builtin();
    let e = mlirllvm::compile(&m, r.intrinsics(), target, OptLevel::O0, &moremath::ThreadSingle).err().expect("an error");
    assert!(e.0.contains("not a registered intrinsic"), "{}", e.0);
}

#[test]
fn a_plugin_intrinsic_compiles_links_and_runs() {
    let Some(triple) = host() else {
        eprintln!("no backend for this machine, skipped");
        return;
    };
    let mut r = Registry::builtin();
    r.load(&TestPlugin);
    let m = mlirllvm::parse(SRC).unwrap();
    let target = Target::parse(triple).unwrap();
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("plugin");
    std::fs::create_dir_all(&dir).unwrap();
    for level in [OptLevel::O0, OptLevel::O2] {
        let compiled = mlirllvm::compile(&m, r.intrinsics(), target, level, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("{level:?}: {}", e.0));
        let obj = dir.join(format!("twice-{level:?}.o"));
        std::fs::write(&obj, mlirllvm::write(target, &compiled).unwrap()).unwrap();
        let driver = dir.join("driver.c");
        std::fs::write(&driver, DRIVER).unwrap();
        let exe = dir.join(format!("twice-{level:?}"));
        let Ok(out) = Command::new("cc").arg(&driver).arg(&obj).arg("-o").arg(&exe).output() else {
            eprintln!("no cc, skipped");
            return;
        };
        assert!(out.status.success(), "{level:?}: link: {}", String::from_utf8_lossy(&out.stderr));
        let st = Command::new(&exe).status().unwrap();
        assert!(st.success(), "{level:?}: twice_plus_one gave the wrong answers");
    }
}
