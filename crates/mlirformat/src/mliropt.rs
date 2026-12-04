use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;

pub use crate::common::*;
#[cfg(feature = "dialect.affine")]
pub use crate::dialects::affine;
#[cfg(feature = "dialect.arith")]
pub use crate::dialects::arith;
#[cfg(feature = "dialect.bufferization")]
pub use crate::dialects::bufferization;
#[cfg(feature = "dialect.tosa")]
pub use crate::dialects::tosa;
#[cfg(feature = "dialect.transform")]
pub use crate::dialects::transform;
#[cfg(feature = "dialect.spirv")]
pub use crate::dialects::spirv;
#[cfg(feature = "dialect.wasmssa")]
pub use crate::dialects::wasmssa;
#[cfg(feature = "dialect.omp")]
pub use crate::dialects::omp;
#[cfg(feature = "dialect.scf")]
pub use crate::dialects::scf;
#[cfg(feature = "dialect.vector")]
pub use crate::dialects::vector;
#[cfg(feature = "dialect.gpu")]
pub use crate::dialects::gpu;
#[cfg(feature = "dialect.llvm")]
pub use crate::dialects::llvm;
#[cfg(feature = "dialect.linalg")]
pub use crate::dialects::linalg;
pub use crate::dialects::builtin;
#[cfg(feature = "dialect.cf")]
pub use crate::dialects::cf;
#[cfg(feature = "dialect.complex")]
pub use crate::dialects::complex;
#[cfg(feature = "dialect.emitc")]
pub use crate::dialects::emitc;
#[cfg(feature = "dialect.func")]
pub use crate::dialects::func;
#[cfg(feature = "dialect.index")]
pub use crate::dialects::index;
#[cfg(feature = "dialect.math")]
pub use crate::dialects::math;
#[cfg(feature = "dialect.memref")]
pub use crate::dialects::memref;
#[cfg(feature = "dialect.pdl")]
pub use crate::dialects::pdl;
#[cfg(feature = "dialect.async")]
pub use crate::dialects::r#async;
#[cfg(feature = "dialect.shape")]
pub use crate::dialects::shape;
#[cfg(feature = "dialect.tensor")]
pub use crate::dialects::tensor;
#[cfg(feature = "dialect.ub")]
pub use crate::dialects::ub;
#[cfg(feature = "dialect.x86")]
pub use crate::dialects::x86;
#[cfg(feature = "dialect.amdgpu")]
pub use crate::dialects::amdgpu;
#[cfg(feature = "dialect.arm_neon")]
pub use crate::dialects::arm_neon;
#[cfg(feature = "dialect.arm_sme")]
pub use crate::dialects::arm_sme;
#[cfg(feature = "dialect.arm_sve")]
pub use crate::dialects::arm_sve;
#[cfg(feature = "dialect.nvgpu")]
pub use crate::dialects::nvgpu;
#[cfg(feature = "dialect.nvvm")]
pub use crate::dialects::nvvm;
#[cfg(feature = "dialect.rocdl")]
pub use crate::dialects::rocdl;
#[cfg(feature = "dialect.xegpu")]
pub use crate::dialects::xegpu;
#[cfg(feature = "dialect.xevm")]
pub use crate::dialects::xevm;
#[cfg(feature = "dialect.acc")]
pub use crate::dialects::acc;
#[cfg(feature = "dialect.irdl")]
pub use crate::dialects::irdl;
#[cfg(feature = "dialect.ml_program")]
pub use crate::dialects::ml_program;
#[cfg(feature = "dialect.mpi")]
pub use crate::dialects::mpi;
#[cfg(feature = "dialect.pdl_interp")]
pub use crate::dialects::pdl_interp;
#[cfg(feature = "dialect.ptr")]
pub use crate::dialects::ptr;
#[cfg(feature = "dialect.quant")]
pub use crate::dialects::quant;
#[cfg(feature = "dialect.shard")]
pub use crate::dialects::shard;
#[cfg(feature = "dialect.smt")]
pub use crate::dialects::smt;
#[cfg(feature = "dialect.sparse_tensor")]
pub use crate::dialects::sparse_tensor;
#[cfg(feature = "dialect.vcix")]
pub use crate::dialects::vcix;
pub use crate::print::{Emit, IdText, Ids, IntoStatic, Printer, Reborrow, Sep, Signature, Spacer, Untyped};
use crate::Source;
pub use crate::parse::{Fields, Parser, R, Read};

#[derive(Clone)]
struct Loaded {
    dialect: Arc<dyn Dialect>,
    ops: Vec<&'static str>,
}

#[derive(Clone, Default)]
pub struct MlirOpt {
    dialects: BTreeMap<&'static str, Loaded>,
    ops: BTreeMap<&'static str, Template>,
    formats: BTreeMap<&'static str, Arc<Format<'static>>>,
    /// The `custom<..>` directives plugins brought, by name
    directives: BTreeMap<String, crate::directives::Directive>,
    /// The rules plugins brought for their dialects
    rules: Vec<Arc<dyn crate::verifier::DialectRules>>,
}

impl MlirOpt {
    #[inline]
    pub fn dialect(&self, ns: &str) -> Option<&dyn Dialect> {
        self.dialects.get(ns).map(|d| &*d.dialect)
    }

    /// The spec of the op struct registered for `name`: its fields, traits and effects
    #[inline]
    pub fn spec(&self, name: &str) -> Option<&'static crate::OpSpec> {
        self.ops.get(name).map(|t| (t.spec)())
    }

    /// The traits and effects `#[mlir::op]` declares for the op `name`
    #[inline]
    pub fn traits(&self, name: &str) -> Option<crate::Traits> {
        self.spec(name).map(|s| s.traits)
    }

    #[inline]
    pub fn knows_dialect(&self, ns: &str) -> bool {
        self.dialects.contains_key(ns)
    }

    #[inline]
    pub fn knows_dialect_of(&self, op: &str) -> bool {
        op.split_once('.').is_some_and(|(ns, _)| self.knows_dialect(ns))
    }

    #[inline]
    pub fn defaults(&self, op: &str) -> Vec<NamedAttr<'static>> {
        self.template(op).map_or_else(Vec::new, |t| (t.defaults)())
    }

    #[inline]
    pub const fn new() -> Self {
        Self { dialects: BTreeMap::new(), ops: BTreeMap::new(), formats: BTreeMap::new(), directives: BTreeMap::new(), rules: Vec::new() }
    }

    pub fn upstream() -> Self {
        let mut opt = Self::new();
        #[cfg(feature = "dialect.arith")]
        opt.load(arith::ArithDialect);
        #[cfg(feature = "dialect.func")]
        opt.load(func::FuncDialect);
        #[cfg(feature = "dialect.cf")]
        opt.load(cf::CfDialect);
        opt.load(builtin::BuiltinDialect);
        #[cfg(feature = "dialect.math")]
        opt.load(math::MathDialect);
        #[cfg(feature = "dialect.index")]
        opt.load(index::IndexDialect);
        #[cfg(feature = "dialect.ub")]
        opt.load(ub::UbDialect);
        #[cfg(feature = "dialect.complex")]
        opt.load(complex::ComplexDialect);
        #[cfg(feature = "dialect.affine")]
        opt.load(affine::AffineDialect);
        #[cfg(feature = "dialect.async")]
        opt.load(r#async::AsyncDialect);
        #[cfg(feature = "dialect.bufferization")]
        opt.load(bufferization::BufferizationDialect);
        #[cfg(feature = "dialect.emitc")]
        opt.load(emitc::EmitcDialect);
        #[cfg(feature = "dialect.gpu")]
        opt.load(gpu::GpuDialect);
        #[cfg(feature = "dialect.linalg")]
        opt.load(linalg::LinalgDialect);
        #[cfg(feature = "dialect.llvm")]
        opt.load(llvm::LlvmDialect);
        #[cfg(feature = "dialect.llvm")]
        opt.rules(crate::dialects::llvm::Rules);
        #[cfg(feature = "dialect.memref")]
        opt.load(memref::MemrefDialect);
        #[cfg(feature = "dialect.pdl")]
        opt.load(pdl::PdlDialect);
        #[cfg(feature = "dialect.scf")]
        opt.load(scf::ScfDialect);
        #[cfg(feature = "dialect.shape")]
        opt.load(shape::ShapeDialect);
        #[cfg(feature = "dialect.tensor")]
        opt.load(tensor::TensorDialect);
        #[cfg(feature = "dialect.spirv")]
        opt.load(spirv::SpirvDialect);
        #[cfg(feature = "dialect.spirv")]
        opt.rules(crate::dialects::spirv::Rules);
        #[cfg(feature = "dialect.tosa")]
        opt.load(tosa::TosaDialect);
        #[cfg(feature = "dialect.tosa")]
        opt.rules(crate::dialects::tosa::Rules);
        #[cfg(feature = "dialect.vector")]
        opt.load(vector::VectorDialect);
        #[cfg(feature = "dialect.x86")]
        opt.load(x86::X86Dialect);
        #[cfg(feature = "dialect.arm_neon")]
        opt.load(arm_neon::ArmNeonDialect);
        #[cfg(feature = "dialect.arm_sve")]
        opt.load(arm_sve::ArmSveDialect);
        #[cfg(feature = "dialect.arm_sve")]
        opt.rules(crate::dialects::arm_sve::Rules);
        #[cfg(feature = "dialect.arm_sme")]
        opt.load(arm_sme::ArmSmeDialect);
        #[cfg(feature = "dialect.nvgpu")]
        opt.load(nvgpu::NvgpuDialect);
        #[cfg(feature = "dialect.nvvm")]
        opt.load(nvvm::NvvmDialect);
        #[cfg(feature = "dialect.amdgpu")]
        opt.load(amdgpu::AmdgpuDialect);
        #[cfg(feature = "dialect.rocdl")]
        opt.load(rocdl::RocdlDialect);
        #[cfg(feature = "dialect.rocdl")]
        opt.rules(crate::dialects::rocdl::Rules);
        #[cfg(feature = "dialect.xegpu")]
        opt.load(xegpu::XegpuDialect);
        #[cfg(feature = "dialect.xegpu")]
        opt.rules(crate::dialects::xegpu::Rules);
        #[cfg(feature = "dialect.xevm")]
        opt.load(xevm::XevmDialect);
        #[cfg(feature = "dialect.acc")]
        opt.load(acc::AccDialect);
        #[cfg(feature = "dialect.acc")]
        opt.rules(crate::dialects::acc::Rules);
        #[cfg(feature = "dialect.irdl")]
        opt.load(irdl::IrdlDialect);
        #[cfg(feature = "dialect.ml_program")]
        opt.load(ml_program::MlProgramDialect);
        #[cfg(feature = "dialect.mpi")]
        opt.load(mpi::MpiDialect);
        #[cfg(feature = "dialect.omp")]
        opt.load(omp::OmpDialect);
        #[cfg(feature = "dialect.pdl_interp")]
        opt.load(pdl_interp::PdlInterpDialect);
        #[cfg(feature = "dialect.ptr")]
        opt.load(ptr::PtrDialect);
        #[cfg(feature = "dialect.ptr")]
        opt.rules(crate::dialects::ptr::Rules);
        #[cfg(feature = "dialect.quant")]
        opt.load(quant::QuantDialect);
        #[cfg(feature = "dialect.quant")]
        opt.rules(crate::dialects::quant::Rules);
        #[cfg(feature = "dialect.shard")]
        opt.load(shard::ShardDialect);
        #[cfg(feature = "dialect.smt")]
        opt.load(smt::SmtDialect);
        #[cfg(feature = "dialect.sparse_tensor")]
        opt.load(sparse_tensor::SparseTensorDialect);
        #[cfg(feature = "dialect.transform")]
        opt.load(transform::TransformDialect);
        #[cfg(feature = "dialect.vcix")]
        opt.load(vcix::VcixDialect);
        #[cfg(feature = "dialect.wasmssa")]
        opt.load(wasmssa::WasmssaDialect);
        #[cfg(feature = "dialect.llvm")]
        for t in llvm::LlvmHand::templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.tosa")]
        for t in tosa::templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.affine")]
        for t in affine::hand_templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.transform")]
        for t in transform::templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.spirv")]
        for t in spirv::templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.wasmssa")]
        for t in wasmssa::templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.vector")]
        for t in vector::hand_templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.scf")]
        for t in scf::hand_templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.omp")]
        for t in omp::templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.llvm")]
        for t in crate::dialects::llvm::templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.nvvm")]
        for t in crate::dialects::nvvm::templates() {
            opt.inject(t);
        }
        opt
    }

    /// Registers directive `custom<name>` for the formats of the ops loaded (a dialect's own
    /// C++ `parseName` / `printName`); MLIR's own directives cannot be replaced
    pub fn directive(&mut self, name: &str, d: crate::directives::Directive) -> &mut Self {
        self.directives.insert(String::from(name), d);
        self
    }

    /// Registers the rules a dialect's types, attributes and ops are verified by
    pub fn rules(&mut self, r: impl crate::verifier::DialectRules + 'static) -> &mut Self {
        self.rules.push(Arc::new(r));
        self
    }

    /// The rules a plugin registered for dialect `ns`
    pub fn dialect_rules(&self, ns: &str) -> Option<&dyn crate::verifier::DialectRules> {
        self.rules.iter().rev().find(|r| r.namespace() == ns).map(|r| &**r)
    }

    /// Directive `custom<name>`: MLIR's own, or one a plugin registered
    pub fn find_directive(&self, name: &str) -> Option<crate::directives::Directive> {
        crate::directives::find(name).or_else(|| self.directives.get(name).copied())
    }

    pub fn load(&mut self, dialect: impl Dialect + 'static) -> &mut Self {
        let ns = dialect.namespace();
        self.unregister(ns);
        let templates = dialect.ops();
        let ops = templates.iter().map(|t| t.name).collect();
        for t in templates {
            self.inject(t);
        }
        self.dialects.insert(ns, Loaded { dialect: Arc::new(dialect), ops });
        self
    }

    #[inline]
    pub fn unregister(&mut self, ns: &str) -> bool {
        let Some(loaded) = self.dialects.remove(ns) else { return false };
        self.ops.retain(|name, _| !loaded.ops.contains(name));
        self.formats.retain(|name, _| !loaded.ops.contains(name));
        true
    }

    #[inline]
    pub fn inject(&mut self, t: Template) -> &mut Self {
        match (t.format)() {
            Some(f) => self.formats.insert(t.name, Arc::new(f)),
            None => self.formats.remove(t.name),
        };
        self.ops.insert(t.name, t);
        self
    }

    #[inline]
    pub fn eject(&mut self, name: &str) -> Option<Template> {
        self.formats.remove(name);
        self.ops.remove(name)
    }

    #[inline]
    pub fn format(&self, name: &str) -> Option<&Format<'static>> {
        self.formats.get(name).map(|f| &**f)
    }

    /// `op` as its op struct, or `op` back where no struct of its name takes it
    pub fn build<'a>(&self, op: Operation<'a>) -> Result<Box<dyn Op<'a> + 'a>, Operation<'a>> {
        match self.ops.get(&*op.name) {
            Some(t) => (t.build)(op).map_err(|(_, op)| op),
            None => Err(op),
        }
    }

    #[inline]
    pub fn template(&self, name: &str) -> Option<&Template> {
        self.ops.get(name)
    }

    #[inline]
    pub fn namespaces(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.dialects.keys().copied()
    }

    #[inline]
    pub fn op_names(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.ops.keys().copied()
    }

    /// Reads the module `src`; its top-level ops are read as tasks of `x`
    #[inline]
    pub fn parse<'a, X: moremath::Executor + Sync>(&self, src: &'a str, x: &X) -> R<Module<'a>> {
        let segs = core::sync::atomic::AtomicU32::new(1);
        Parser::new(src, self).with_fork(x, &segs).all(Parser::module)
    }

    /// As [`parse`](Self::parse), the locations of `src` naming the file `name`
    #[inline]
    pub fn parse_file<'a, X: moremath::Executor + Sync>(&self, src: &'a str, name: &str, x: &X) -> R<Module<'a>> {
        let segs = core::sync::atomic::AtomicU32::new(1);
        Parser::new(src, self).with_file(name).with_fork(x, &segs).all(Parser::module)
    }

    pub const PARALLEL_BYTES: usize = 1 << 16;

    /// Reads one op, `src`, with the aliases `aliases` in scope
    #[inline]
    pub fn parse_op<'a, X: moremath::Executor + Sync>(&self, aliases: &[(String, String)], src: &'a str, x: &X) -> R<Module<'a>> {
        let segs = core::sync::atomic::AtomicU32::new(1);
        Parser::new(src, self).with_aliases(aliases).with_fork(x, &segs).all(Parser::lone_op)
    }

    /// `item` as text: the ids it holds named by the IR `source` (`None` for an item that holds
    /// its own, a module), the aliases `aliases` in scope, its top-level ops written as tasks of `x`
    #[inline]
    pub fn print<T: Emit + ?Sized, X: moremath::Executor + Sync>(&self, item: &T, source: Option<&(dyn Source + Sync)>, aliases: &[(String, String)], x: &X) -> Result<String, fmt::Error> {
        crate::print::text(self, item, source, aliases, x)
    }
}

impl Template {
    #[inline]
    pub fn of<O: Op<'static> + Parse>() -> Self {
        let s = O::spec();
        Self { name: s.name, custom: s.custom, parse: Self::parse_as::<O>, print: Self::print_as::<O>, defaults: Self::defaults_of::<O>, format: Self::format_of::<O>, schema: Schema::of::<O>, spec: O::spec, build: O::build, result_names: Self::no_names }
    }

    /// The [`Template::result_names`] of an op that names no result
    #[inline]
    pub fn no_names(_: &Operation<'_>) -> Vec<Option<String>> {
        Vec::new()
    }

    #[inline]
    fn format_of<O: Op<'static> + Parse>() -> Option<Format<'static>> {
        (O::spec().custom && !O::spec().format.is_empty()).then(|| Format::of::<O>().ok()).flatten()
    }

    #[inline]
    fn defaults_of<O: Op<'static> + Parse>() -> Vec<NamedAttr<'static>> {
        Schema::of::<O>().defaults()
    }

    #[inline]
    fn parse_as<'a, O: Op<'static> + Parse>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        if O::spec().custom && !O::spec().format.is_empty() {
            let opt = p.opt();
            return match opt.format(O::spec().name) {
                Some(f) => f.parse_op(p),
                None => Format::of::<O>().or_else(|e| p.err(e.0))?.parse_op(p),
            };
        }
        let op = O::parse(p)?;
        Operation::of_owned_op(op).or_else(|e| p.err(e.0))
    }

    fn print_as<O: Op<'static> + Parse>(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
        O::spec().custom.then_some(())?;
        match O::spec().format {
            "" => {
                let typed = op.to_op::<O>().ok()?;
                p.attempt(|q| Some(typed.print(q)))
            }
            _ => {
                let opt = p.opt();
                let built;
                let format = match opt.format(O::spec().name) {
                    Some(f) => f,
                    None => {
                        built = Format::of::<O>().ok()?;
                        &built
                    }
                };
                p.attempt(|q| Some(format.print_op(op, q).map_err(|_| fmt::Error)))
            }
        }
    }
}

impl fmt::Debug for Template {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Template({})", self.name)
    }
}

impl fmt::Debug for MlirOpt {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MlirOpt").field("dialects", &self.dialects.keys()).field("ops", &self.ops.keys()).finish()
    }
}
