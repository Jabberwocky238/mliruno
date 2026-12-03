//! A plugin library: `mlirpass --load-plugin=<path to this cdylib>` gets the `sample` dialect
//! (`sample.twice`), the `sample-mark` pass, the `sample-name` format and a backend for
//! `sample-*` triples (`--emit=obj --target=sample-none-elf`).

use mlirformat::{Error, Operation, Type, Value, mlir};
use mlirpass::{Body, Exec, OpId, OptLevel};

/// `x + x`, as one op.
#[mlir::op("sample.twice", format = "$input attr-dict `:` type($result)", results(result))]
pub struct Twice<'a> {
    #[slot(result)]
    pub input: Value<'a>,
    pub result: Type<'a>,
}

#[mlir::dialect("sample", ops = [Twice])]
pub struct SampleDialect;

/// Marks the module it runs on with `sample.seen`.
#[mlirpass::pass("sample-mark", on = "builtin.module")]
pub fn sample_mark<'a>(body: &mut Body<'a>, op: OpId) -> Result<(), Error> {
    body[op].set("sample.seen", mlirformat::Attribute::Unit);
    Ok(())
}

/// The backend for `sample-*` triples: its "object file" is the module's function names, one per
/// line, after a `SAMPLE` magic.
pub struct Listing;

impl mlirtarget::Backend for Listing {
    fn name(&self) -> &str {
        "sample"
    }

    fn handles(&self, triple: &str) -> bool {
        triple.starts_with("sample-")
    }

    fn compile(&self, body: &Body<'_>, _: OpId, _: &str, _: OptLevel, x: &Exec<'_>) -> Result<Vec<u8>, Error> {
        let printed = body.show(body.ctx.opt, false, |_| true, x);
        let mut out = String::from("SAMPLE\n");
        for line in printed.lines().filter_map(|l| l.trim_start().strip_prefix("llvm.func @")) {
            out.push_str(line.split('(').next().unwrap_or(line));
            out.push('\n');
        }
        Ok(out.into_bytes())
    }
}

/// A format writing an op's name.
pub struct Names;

impl mlirbytecode::Write for Names {
    fn name(&self) -> &'static str {
        "sample-name"
    }

    fn write(&self, op: &Operation<'_>, _: &dyn mlirbytecode::Pool) -> Result<Vec<u8>, Error> {
        Ok(op.name.as_bytes().to_vec())
    }
}

pub struct SamplePlugin;

impl mlirtarget::Plugin for SamplePlugin {
    fn name(&self) -> &str {
        "sample"
    }

    fn register<'i>(&'i self, r: &mut mlirtarget::Registry<'_, 'i>) {
        r.llvm.pass.format.load(SampleDialect);
        r.llvm.pass.passes.register::<SampleMark>();
        r.binaries.writes(Names);
        r.backends.register(Listing);
    }
}

mlirtarget::plugin!(SamplePlugin);
