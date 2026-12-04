use alloc::vec::Vec;

use mlirformat::{Attribute, NamedAttr, Shaped, ShapedKind, Type};

use crate::{Body, CConv, ConversionConfig, ConversionPatterns, Converter, GpuLlvmOptions, GpuSpaces, GpuToLlvm, GpuToLlvmSpv, LlvmConverter, LlvmOptions, Mode, OpId, Printf, PrintfCall};

struct OpenClGlobal;

impl OpenClGlobal {
    fn map_type<'a>(t: &Type<'a>) -> Type<'a> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef && s.memory_space().is_none() => {
                let mut extras = s.extras.clone();
                extras.push(Attribute::i64(GpuSpaces::OPENCL.global.into()).untyped());
                Type::Shaped(alloc::boxed::Box::new(Shaped { extras, ..*s.clone() }))
            }
            Type::Function(f) => Type::Function(alloc::boxed::Box::new(mlirformat::FunctionType { inputs: f.inputs.iter().map(Self::map_type).collect(), results: f.results.iter().map(Self::map_type).collect() })),
            Type::Tuple(ts) => Type::Tuple(ts.iter().map(Self::map_type).collect()),
            t => t.clone(),
        }
    }

    fn map_attr<'a>(a: &Attribute<'a>) -> Attribute<'a> {
        match a {
            Attribute::Type(t) => Attribute::Type(Self::map_type(t)),
            Attribute::Array(es) => Attribute::Array(es.iter().map(Self::map_attr).collect()),
            Attribute::Dict(es) => Attribute::Dict(es.iter().map(Self::map_named).collect()),
            a => a.clone(),
        }
    }

    fn map_named<'a>(n: &NamedAttr<'a>) -> NamedAttr<'a> {
        NamedAttr { name: n.name.clone(), value: n.value.as_ref().map(Self::map_attr) }
    }

    fn apply(body: &mut Body<'_>, op: OpId) {
        for o in body.ops_in(op) {
            for v in body[o].results.clone() {
                body[v].ty = Self::map_type(&body[v].ty);
            }
            for r in body[o].regions().clone() {
                for b in body[r].blocks.clone() {
                    for a in body[b].args.clone() {
                        body[a].ty = Self::map_type(&body[a].ty);
                    }
                }
            }
            let props: Vec<NamedAttr<'_>> = body[o].properties().iter().map(Self::map_named).collect();
            for a in props {
                body[o].set(&a.name, a.value.unwrap_or(Attribute::Unit));
            }
            let attrs: Vec<NamedAttr<'_>> = body[o].attributes().iter().map(Self::map_named).collect();
            body[o].set_attributes(attrs);
        }
    }
}

/// The ops the conversion makes illegal
fn illegal() -> [core::any::TypeId; 14] {
    [
        mlirpass::op_key!(mlirformat::gpu::BarrierOp),
        mlirpass::op_key!(mlirformat::gpu::BlockDimOp),
        mlirpass::op_key!(mlirformat::gpu::BlockIdOp),
        mlirpass::op_key!(mlirformat::gpu_hand::Func),
        mlirpass::op_key!(mlirformat::gpu::GlobalIdOp),
        mlirpass::op_key!(mlirformat::gpu::GridDimOp),
        mlirpass::op_key!(mlirformat::gpu::LaneIdOp),
        mlirpass::op_key!(mlirformat::gpu::NumSubgroupsOp),
        mlirpass::op_key!(mlirformat::gpu::ReturnOp),
        mlirpass::op_key!(mlirformat::gpu::ShuffleOp),
        mlirpass::op_key!(mlirformat::gpu::SubgroupIdOp),
        mlirpass::op_key!(mlirformat::gpu::SubgroupSizeOp),
        mlirpass::op_key!(mlirformat::gpu::ThreadIdOp),
        mlirpass::op_key!(mlirformat::gpu::PrintfOp),
    ]
}

#[crate::pass("convert-gpu-to-llvm-spv", on = "gpu.module")]
pub struct ConvertGpuToLlvmSpv {
    #[opt("use-64bit-index")]
    index64: bool,
}

impl crate::Run for ConvertGpuToLlvmSpv {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &mlirpass::Exec<'_>) -> Result<(), mlirformat::Error> {
        let llvm = LlvmOptions { index_bitwidth: if self.index64 { 64 } else { 32 }, gpu_spaces: Some(GpuSpaces::OPENCL), ..LlvmOptions::default() };
        OpenClGlobal::apply(body, op);
        let tc = LlvmConverter::build(llvm);
        let mut patterns = ConversionPatterns::default();
        let i = patterns.converter(&tc);
        let gpu = GpuLlvmOptions {
            llvm,
            alloca_space: GpuSpaces::OPENCL.private,
            workgroup_space: GpuSpaces::OPENCL.workgroup,
            kernel_attr: None,
            block_size_attr: Some("reqd_work_group_size"),
            cluster_size_attr: None,
            kernel_cconv: CConv::SpirKernel,
            func_cconv: CConv::SpirFunc,
            workgroup_args: true,
            printf: Some(Printf::Call(PrintfCall { space: 2, cconv: CConv::SpirFunc, name: "_Z6printfPU3AS2Kcz" })),
            dynamic_shmem_align: None,
        };
        GpuToLlvmSpv::populate(&mut patterns, i, llvm);
        GpuToLlvm::populate(&mut patterns, i, gpu);
        let mut target = crate::llvm_target();
        for name in illegal() {
            target.illegal_op(name);
        }
        Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
    }
}
