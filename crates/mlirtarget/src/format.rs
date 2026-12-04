use alloc::boxed::Box;
use alloc::format;
use alloc::vec::Vec;

use mlirformat::{Error, Ir, Operation};
use moremath::Executor;

/// The thread pool a format runs its work on: any moremath `Executor`, the same pools
/// mlirformat's `parse_in` / `print_in` take, seen through an
/// interface a `dyn Format` can take
pub trait Pool: Sync {
    /// How many tasks it may run at once
    fn threads(&self) -> usize;

    /// Runs `tasks`, returning once all are done
    fn run<'t>(&self, tasks: Vec<Box<dyn FnOnce() + Send + 't>>);
}

impl<X: Executor + Sync> Pool for X {
    fn threads(&self) -> usize {
        Executor::threads(self)
    }

    fn run<'t>(&self, tasks: Vec<Box<dyn FnOnce() + Send + 't>>) {
        self.execute(tasks);
    }
}

/// Writing a format: an op (the format's root op, a `spirv.module`, a GPU's kernel) as bytes
pub trait Write: Send + Sync {
    /// The format's name, the one `Writers::write` takes ("spirv")
    fn name(&self) -> &'static str;

    /// `op` (whose regions are `ir`'s) as bytes, work spread over `pool`
    fn write(&self, ir: &Ir<'_>, op: &Operation<'_>, pool: &dyn Pool) -> Result<Vec<u8>, Error>;
}

/// The formats a program writes, added one by one; nothing is global.
#[derive(Default)]
pub struct Writers {
    writers: Vec<Box<dyn Write>>,
}

impl Writers {
    pub fn new() -> Self {
        Self::default()
    }

    /// Every format this crate writes
    pub fn builtin() -> Self {
        let mut b = Self::new();
        #[cfg(feature = "target.spirv")]
        b.writes(crate::SpirvWriter::default()).writes(crate::SpirvGlsl);
        b.writes(crate::LlvmIrFormat);
        #[cfg(feature = "target.gpu")]
        b.writes(crate::binary::Apple9Writer).writes(crate::binary::AgxWriter).writes(crate::binary::Rdna2Writer);
        b
    }

    /// Adds `writer`, replacing one of the same name
    pub fn writes(&mut self, writer: impl Write + 'static) -> &mut Self {
        self.writers.retain(|f| f.name() != writer.name());
        self.writers.push(Box::new(writer));
        self
    }

    pub fn writer(&self, name: &str) -> Option<&dyn Write> {
        self.writers.iter().find(|f| f.name() == name).map(|f| &**f)
    }

    /// The formats written
    pub fn names(&self) -> Vec<&'static str> {
        self.writers.iter().map(|f| f.name()).collect()
    }

    /// `op` in format `name`, on the threads of `x`
    pub fn write<X: Executor + Sync>(&self, name: &str, ir: &Ir<'_>, op: &Operation<'_>, x: &X) -> Result<Vec<u8>, Error> {
        self.writer(name).ok_or_else(|| Error(format!("no writer for format {name}")))?.write(ir, op, x)
    }
}
