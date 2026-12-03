//! A plugin from outside the crates, registered statically into a `Host`: it brings a dialect
//! (mlirformat), a pass declared with `#[mlirpass::pass]` (mlirpass), a lowering into llvm
//! (mlirllvm), a format (mlirbytecode) and a backend (mlirtarget), and a pipeline run as the
//! command line runs one uses them.

use mlirformat::{Error, Operation, Type, Value, mlir};
use mlirpass::{Body, DialectInterfaces, Exec, Invocation, OpId, OptLevel, Run};

#[mlir::op("tplug.id", format = "$input attr-dict `:` type($result)", results(result))]
pub struct Id<'a> {
    #[slot(result)]
    pub input: Value<'a>,
    pub result: Type<'a>,
}

#[mlir::dialect("tplug", ops = [Id])]
pub struct TplugDialect;

/// Marks the module it runs on with the attribute its `name` option says (`plugin.seen`).
#[mlirpass::pass("plugin-mark", on = "builtin.module")]
struct Mark {
    #[opt("name", default = String::from("plugin.seen"), from_str)]
    name: String,
}

impl Run for Mark {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &Exec<'_>) -> Result<(), Error> {
        body[op].set(self.name.as_str(), mlirformat::Attribute::Unit);
        Ok(())
    }
}

/// A backend for `tplug-*` triples: its object file lists the module's functions.
struct Listing;

impl mlirtarget::Backend for Listing {
    fn name(&self) -> &str {
        "tplug-listing"
    }

    fn handles(&self, triple: &str) -> bool {
        triple.starts_with("tplug-")
    }

    fn compile(&self, body: &Body<'_>, _: OpId, _: &str, _: OptLevel, x: &Exec<'_>) -> Result<Vec<u8>, Error> {
        let printed = body.show(body.ctx.opt, false, |_| true, x);
        Ok(printed.lines().filter(|l| l.contains("llvm.func")).collect::<Vec<_>>().join("\n").into_bytes())
    }
}

/// A format writing an op's name.
struct Names;

impl mlirbytecode::Write for Names {
    fn name(&self) -> &'static str {
        "tplug-name"
    }

    fn write(&self, op: &Operation<'_>, _: &dyn mlirbytecode::Pool) -> Result<Vec<u8>, Error> {
        Ok(op.name.as_bytes().to_vec())
    }
}

fn no_patterns<'p>(_: &mut mlirpass::ConversionPatterns<'p>, _: usize, _: &mlirllvm::LlvmEnv<'p>) {}

struct Tplug;

impl mlirtarget::Plugin for Tplug {
    fn name(&self) -> &str {
        "tplug"
    }

    fn register<'i>(&'i self, r: &mut mlirtarget::Registry<'_, 'i>) {
        r.llvm.pass.format.load(TplugDialect);
        r.llvm.pass.passes.register::<Mark>();
        r.llvm.to_llvm().register("tplug", no_patterns);
        r.binaries.writes(Names);
        r.backends.register(Listing);
    }
}

static TPLUG: Tplug = Tplug;

const SRC: &str = "func.func @f(%a: i32) -> i32 {
  %0 = tplug.id %a : i32
  return %0 : i32
}
";

#[test]
fn a_plugin_reaches_every_crate() {
    let x = moremath::ThreadSingle;
    let mut host = mlirtarget::Host::upstream();
    assert!(Body::parse(host.ctx(), SRC, &x).is_err(), "tplug is not known before the plugin");
    assert!(Invocation::parse(&host.passes, &["-p", "builtin.module(plugin-mark)"]).is_err());

    host.plugin(&TPLUG);

    let inv = Invocation::parse(&host.passes, &["-p", "builtin.module(plugin-mark)"]).unwrap_or_else(|e| panic!("{e}"));
    let out = inv.run(host.ctx(), SRC, &x).unwrap_or_else(|e| panic!("{e}"));
    assert!(out.contains("plugin.seen"), "{out}");
    let inv = Invocation::parse(&host.passes, &["-p", "builtin.module(plugin-mark{name=other.mark})"]).unwrap_or_else(|e| panic!("{e}"));
    let out = inv.run(host.ctx(), SRC, &x).unwrap_or_else(|e| panic!("{e}"));
    assert!(out.contains("other.mark") && !out.contains("plugin.seen"), "the macro's option: {out}");
    assert!(Invocation::parse(&host.passes, &["-p", "builtin.module(plugin-mark{bogus=1})"]).is_err(), "an unknown option is refused");
    assert!(out.contains("tplug.id %arg0 : i32"), "{out}");

    let built_in = mlirllvm::ToLlvmInterfaces::default();
    let lowerings = mlirllvm::ToLlvmInterfaces::of(host.ctx(), &built_in);
    assert!(lowerings.knows("tplug") && lowerings.knows("arith"), "the plugin's lowering joins the built-in ones");

    let op = host.opt.parse_op("%0 = \"tplug.id\"(%a) : (i32) -> i32").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(host.binaries.write("tplug-name", &op, &x).unwrap_or_else(|e| panic!("{e}")), b"tplug.id");
}

const LLVM: &str = "llvm.func @g(%a: i32) -> i32 {
  llvm.return %a : i32
}
";

#[test]
fn a_plugin_backend_takes_its_triples() {
    let x = moremath::ThreadSingle;
    let exec = Exec::from(&x);
    let mut host = mlirtarget::Host::upstream();
    host.plugin(&TPLUG);
    let body = Body::parse(host.ctx(), LLVM, &x).unwrap_or_else(|e| panic!("{e}"));
    let obj = host.backends.compile(&body, body.root, "tplug-none-elf", OptLevel::O0, &exec).unwrap_or_else(|e| panic!("{e}"));
    assert!(String::from_utf8_lossy(&obj).contains("llvm.func @g"), "{}", String::from_utf8_lossy(&obj));
    let elf = host.backends.compile(&body, body.root, "x86_64-linux-gnu", OptLevel::O0, &exec).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(&elf[..4], b"\x7fELF", "other triples stay with the built-in backends");
    assert!(host.backends.compile(&body, body.root, "nonesuch-unknown-elf", OptLevel::O0, &exec).is_err());
}
