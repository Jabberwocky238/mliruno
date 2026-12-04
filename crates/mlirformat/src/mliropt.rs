use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;

pub use crate::common::*;
pub use crate::dialects::{affine, affine_ops, arith, bufferization, bufferization_ops as bufferization_hand, tosa_ops as tosa_hand, transform_ops as transform_hand, spirv_ops as spirv_hand, wasmssa_ops as wasmssa_hand, omp_ops as omp_hand, scf_ops as scf_hand, vector_ops as vector_hand, gpu_ops as gpu_hand, llvm_ops as llvm_hand, linalg_ops as linalg_hand, builtin, cf, complex, emitc, emitc_types, func, gpu, index, linalg, llvm, llvm_types, math, memref, pdl, r#async, scf, shape, spirv, spirv_types, tensor, tosa, ub, vector, x86, amdgpu, arm_neon, arm_sme, arm_sve, nvgpu, nvvm, rocdl, xegpu, xevm, acc, irdl, ml_program, mpi, omp, pdl_interp, ptr, quant, shard, smt, sparse_tensor, transform, vcix, wasmssa};
pub use crate::printer::{Emit, IdText, Ids, IntoStatic, Printer, Reborrow, Sep, Shown, ShownFrom, ShownIn, Signature, Spacer, Untyped};
use crate::Source;
pub use crate::parser::{Fields, Parser, R, Read};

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
    infos: crate::OpInfos,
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

    #[inline]
    pub fn op_info(&self, name: &str) -> Option<&crate::OpInfo> {
        self.infos.op_info(name)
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
        self.infos.knows_dialect(ns)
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
    pub fn infos_mut(&mut self) -> &mut crate::OpInfos {
        &mut self.infos
    }

    #[inline]
    pub const fn new() -> Self {
        Self { dialects: BTreeMap::new(), ops: BTreeMap::new(), formats: BTreeMap::new(), infos: crate::OpInfos::new(), directives: BTreeMap::new(), rules: Vec::new() }
    }

    pub fn upstream() -> Self {
        let mut opt = Self::new();
        opt.infos = crate::OpInfos::upstream();
        opt.load(arith::ArithDialect)
            .load(func::FuncDialect)
            .load(cf::CfDialect)
            .load(builtin::BuiltinDialect)
            .load(math::MathDialect)
            .load(index::IndexDialect)
            .load(ub::UbDialect)
            .load(complex::ComplexDialect)
            .load(affine::AffineDialect)
            .load(r#async::AsyncDialect)
            .load(bufferization::BufferizationDialect)
            .load(emitc::EmitcDialect)
            .load(gpu::GpuDialect)
            .load(linalg::LinalgDialect)
            .load(llvm::LlvmDialect)
            .load(memref::MemrefDialect)
            .load(pdl::PdlDialect)
            .load(scf::ScfDialect)
            .load(shape::ShapeDialect)
            .load(tensor::TensorDialect)
            .load(spirv::SpirvDialect)
            .load(tosa::TosaDialect)
            .load(vector::VectorDialect)
            .load(x86::X86Dialect)
            .load(arm_neon::ArmNeonDialect)
            .load(arm_sve::ArmSveDialect)
            .load(arm_sme::ArmSmeDialect)
            .load(nvgpu::NvgpuDialect)
            .load(nvvm::NvvmDialect)
            .load(amdgpu::AmdgpuDialect)
            .load(rocdl::RocdlDialect)
            .load(xegpu::XegpuDialect)
            .load(xevm::XevmDialect)
            .load(acc::AccDialect)
            .load(irdl::IrdlDialect)
            .load(ml_program::MlProgramDialect)
            .load(mpi::MpiDialect)
            .load(omp::OmpDialect)
            .load(pdl_interp::PdlInterpDialect)
            .load(ptr::PtrDialect)
            .load(quant::QuantDialect)
            .load(shard::ShardDialect)
            .load(smt::SmtDialect)
            .load(sparse_tensor::SparseTensorDialect)
            .load(transform::TransformDialect)
            .load(vcix::VcixDialect)
            .load(wasmssa::WasmssaDialect);
        for t in llvm_hand::LlvmHand::templates().into_iter().chain(tosa_hand::templates()).chain(affine_ops::by_hand::templates()).chain(transform_hand::templates()).chain(spirv_hand::templates()).chain(wasmssa_hand::templates()).chain(vector_hand::by_hand::templates()).chain(scf_hand::by_hand::templates()).chain(omp_hand::templates())
            .chain(crate::dialects::llvm_more_ops::templates()).chain(crate::dialects::nvvm_ops::templates()) {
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
        for info in dialect.op_infos() {
            self.infos.insert(info);
        }
        self.infos.dialect(ns);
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

    #[inline]
    pub fn parse<'a>(&self, src: &'a str) -> R<Module<'a>> {
        Parser::new(src, self).all(Parser::module)
    }

    #[inline]
    pub fn parse_file<'a>(&self, src: &'a str, name: &str) -> R<Module<'a>> {
        Parser::new(src, self).with_file(name).all(Parser::module)
    }

    #[inline]
    pub fn parse_file_in<'a, X: moremath::Executor + Sync>(&self, src: &'a str, name: &str, x: &X) -> R<Module<'a>> {
        let segs = core::sync::atomic::AtomicU32::new(1);
        Parser::new(src, self).with_file(name).with_fork(x, &segs).all(Parser::module)
    }

    pub const PARALLEL_BYTES: usize = 1 << 16;

    #[inline]
    pub fn parse_in<'a, X: moremath::Executor + Sync>(&self, src: &'a str, x: &X) -> R<Module<'a>> {
        let segs = core::sync::atomic::AtomicU32::new(1);
        Parser::new(src, self).with_fork(x, &segs).all(Parser::module)
    }

    #[inline]
    pub fn parse_op<'a>(&self, src: &'a str) -> R<Module<'a>> {
        Parser::new(src, self).all(Parser::lone_op)
    }

    #[inline]
    pub fn parse_op_in<'a>(&self, aliases: &[(String, String)], src: &'a str) -> R<Module<'a>> {
        Parser::new(src, self).with_aliases(aliases).all(Parser::lone_op)
    }

    #[inline]
    pub fn show_in<'x, T: Emit + ?Sized>(&'x self, aliases: &'x [(String, String)], source: &'x dyn Source, x: &'x T) -> ShownIn<'x, T> {
        ShownIn(self, aliases, source, x)
    }

    #[inline]
    pub fn show_from<'x, T: Emit + ?Sized>(&'x self, x: &'x T, source: &'x dyn Source) -> ShownFrom<'x, T> {
        ShownFrom(self, x, source)
    }

    #[inline]
    pub fn print_in<T: Emit + ?Sized, X: moremath::Executor + Sync>(&self, x: &T, source: &(dyn Source + Sync), exec: &X) -> Result<String, fmt::Error> {
        ShownFrom(self, x, source).text_in(source, exec)
    }

    #[inline]
    pub fn show<'x, T: Emit + ?Sized>(&'x self, x: &'x T) -> Shown<'x, T> {
        Shown(self, x)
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
