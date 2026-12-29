//! 方言转换：把一个方言的 op 换成另一个方言的 op（对应 MLIR `mlir/lib/Conversion`），一个转换一个文件。
//!
//! 做法：
//! - 每条转换是一条 [`Rule`]（根是源 op），登记在转换 pass 自己保存的 [`RuleTable`] 里；外部扩展可以往里加。
//! - 转换规则结构体自己带着类型转换器 [`LlvmTypes`]（`index` 的位宽等选项），不靠全局状态。
//! - 驱动 [`Lowering::run`]：先序收集锚点 op 内部的 op，逐个试一次规则；新建的 op 是目标方言，不再看。
//! - 值的类型换了（`index` → `i32`）而使用者还没转换时，两边用 `builtin.unrealized_conversion_cast` 接上
//!   （[`Cast::operand`] / [`Cast::replace`]）；全部转完后由 [`ReconcileUnrealizedCasts`] 消掉成对的转换。
//! - 跑完还剩源方言的 op 就报错（转换不完整）。

mod apfloat;
mod bufferization_to_memref;
mod complex_to_libm;
mod math_to_emitc;
mod tensor_to_linalg;
mod affine_to_scf;
mod amdgpu_to_rocdl;
mod gpu_lower;
mod gpu_to_llvm;
mod llvm_struct;
mod nvgpu_to_nvvm;
mod nvvm_to_llvm;
mod xegpu_to_xevm;
mod xevm_to_llvm;
mod arith_to_amdgpu;
mod arith_to_llvm;
mod cf_to_llvm;
mod complex_to_llvm;
mod complex_to_standard;
mod tosa_to_linalg;
mod tosa_to_mlprogram;
mod vector_to_gpu;
#[cfg(feature = "dialect-x86")]
mod vector_to_amx;
mod vector_to_xegpu;
mod tosa_to_tensor;
mod convert_to_llvm;
mod expand_strided_metadata;
mod func_to_llvm;
mod index_to_llvm;
mod llvm_const;
mod llvm_lower;
pub(crate) use self::llvm_lower::{case_values, case_values_wide, normalize};
mod instruction_select;
use crate::consts::{CtxBuild, Signature};
pub use instruction_select::SelectAs;
#[cfg(feature = "dialect-aarch64")]
mod llvm_to_aarch64;
#[cfg(feature = "dialect-x86")]
mod llvm_to_x86;
#[cfg(feature = "dialect-riscv")]
mod llvm_to_riscv;
mod arith_emulate_wide_int;
mod arith_expand;
mod arith_to_emitc;
mod linalg_to_std;
mod convert_to_emitc;
mod elementwise_to_linalg;
mod emitc_lower;
mod func_to_emitc;
mod memref_to_emitc;
mod math_to_funcs;
mod math_to_libm;
mod math_to_llvm;
mod memref_to_llvm;
#[cfg(any(feature = "dialect-x86", feature = "dialect-aarch64"))]
mod overflow_idiom;
mod reconcile;
#[cfg(any(feature = "dialect-x86", feature = "dialect-aarch64"))]
mod significant;
mod request_c_wrappers;
mod scf_to_cf;
#[cfg(test)]
mod test_to_llvm;
mod ub_to_llvm;
mod vector_lower;

pub(crate) use vector_lower::{BroadcastLowering, TransposeUnitDimToShapeCast, UnrollGather};
mod vector_to_llvm;

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use functable::{Executor, MultiThreadExecutor};
use mlircontext::{Lend, Attr, AttrData, BlockId, TypeData, FloatKind, Op, OpId, ShapedKind, Sym, Traits, Ty, ValueId, Context, ControlFlowGraph};
use mlirformat::{Shaped, Printer};
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlircontext::{At, Def, StaticSingleAssignment};
use mlirformat::Dialects;

use crate::{Behaviors, PassCx, PassError, Rewriter, RuleTable};

pub use apfloat::{ArithToApFloat, MathToApFloat};
pub use bufferization_to_memref::BufferizationToMemRef;
pub use complex_to_libm::ComplexToLibm;
pub use math_to_emitc::{LanguageTarget, MathToEmitC};
pub use tensor_to_linalg::TensorToLinalg;
pub use affine_to_scf::AffineToScf;
pub use amdgpu_to_rocdl::AmdgpuToRocdl;
pub use gpu_lower::{GpuRuntime, GpuToNvvm, GpuToRocdl, MathToXevm};
pub use gpu_to_llvm::GpuToLlvm;
pub use nvgpu_to_nvvm::NvgpuToNvvm;
pub use nvvm_to_llvm::NvvmToLlvm;
pub use xegpu_to_xevm::XegpuToXevm;
pub use xevm_to_llvm::XevmToLlvm;
pub use arith_to_amdgpu::ArithToAmdgpu;
pub use arith_to_llvm::ArithToLlvm;
#[cfg(feature = "dialect-riscv")]
pub use llvm_to_riscv::ArithToRiscv;
pub use cf_to_llvm::CfToLlvm;
use llvm_const::LlvmConst;
pub use complex_to_llvm::{ComplexRange, ComplexToLlvm};
pub use complex_to_standard::ComplexToStandard;
pub use tosa_to_linalg::TosaToLinalg;
pub use tosa_to_mlprogram::TosaToMLProgram;
pub use vector_to_gpu::VectorToGpu;
#[cfg(feature = "dialect-x86")]
pub use vector_to_amx::VectorToAmx;
pub use vector_to_xegpu::VectorToXeGPU;
pub use tosa_to_tensor::TosaToTensor;
pub use convert_to_llvm::ConvertToLlvm;
pub use expand_strided_metadata::ExpandStridedMetadata;
pub use func_to_llvm::FuncToLlvm;
pub use index_to_llvm::IndexToLlvm;
#[cfg(feature = "dialect-aarch64")]
pub use llvm_to_aarch64::LlvmToAarch64;
#[cfg(feature = "dialect-aarch64")]
pub(crate) use llvm_to_aarch64::Aarch64;
#[cfg(feature = "dialect-x86")]
pub use llvm_to_x86::LlvmToX86;
#[cfg(feature = "dialect-x86")]
pub(crate) use llvm_to_x86::X86;
#[cfg(feature = "dialect-riscv")]
pub use llvm_to_riscv::LlvmToRiscv;
pub use arith_emulate_wide_int::ArithEmulateWideInt;
pub use arith_expand::{ArithExpand, ExpandOptions};
pub use arith_to_emitc::ArithToEmitC;
pub use linalg_to_std::LinalgToStandard;
pub use convert_to_emitc::ConvertToEmitC;
pub use func_to_emitc::FuncToEmitC;
pub use memref_to_emitc::MemRefToEmitC;
pub use elementwise_to_linalg::ElementwiseToLinalg;
pub use math_to_funcs::MathToFuncs;
pub use math_to_libm::MathToLibm;
pub use math_to_llvm::MathToLlvm;
pub use memref_to_llvm::MemRefToLlvm;
pub use reconcile::ReconcileUnrealizedCasts;
pub use request_c_wrappers::RequestCWrappers;
pub use scf_to_cf::ScfToCf;
pub use ub_to_llvm::UbToLlvm;
pub use vector_to_llvm::{VectorToLlvm, VectorToLlvmOptions};

/// 转到 llvm 方言时的类型转换：`index` → `i<index>`，有符号 / 无符号整数 → 无符号性的整数，向量按元素转
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LlvmTypes {
    index: u32,
    pointer: u32,
    spaces: GpuSpaces,
}

/// `#gpu.address_space<..>`、`#amdgpu.address_space<..>` 转成哪套地址空间编号
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GpuSpaces {
    /// 不认（只认整数地址空间）
    None,
    /// ROCDL：global 1、workgroup 3、constant 4、private 5；amdgpu fat_raw_buffer 7、buffer_rsrc 8、fat_structured_buffer 9
    Rocdl,
    /// NVVM：global 1、workgroup（shared）3、constant 4、private 0
    Nvvm,
}

/// 数据布局没给 `index` 位宽时用的（同 MLIR 的缺省数据布局）
const DEFAULT_INDEX_BITS: u32 = 64;

impl Default for LlvmTypes {
    /// `index` 位宽不指定：由 [`LlvmTypes::data_layout`] 从数据布局取，没有就是 64（同 MLIR `kDeriveIndexBitwidthFromDataLayout`）
    fn default() -> Self {
        Self::new(0)
    }
}

/// `#dlti.dl_spec<...>` 里 `index` 项的位宽：`#dlti.dl_entry<index, 32>` 或 `index = 32`
fn dl_index_bits(spec: &str) -> Option<u32> {
    let rest = spec.split("dl_entry<index,").nth(1).or_else(|| spec.split("index =").nth(1))?;
    let digits: String = rest.trim_start().chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok().filter(|&b| b != 0)
}

/// 数据布局里没有指针项时的指针位宽（同 MLIR 的缺省数据布局）
const DEFAULT_POINTER_BITS: u32 = 64;

impl LlvmTypes {
    /// `index` 转成 `bits` 位整数；指针位宽取自数据布局（见 [`LlvmTypes::pointer_bits`]）
    pub fn new(bits: u32) -> Self {
        Self { index: bits, pointer: 0, spaces: GpuSpaces::None }
    }

    /// 按 ROCDL 的编号转换 gpu / amdgpu 地址空间属性（MLIR `populateGpuMemorySpaceAttributeConversions` 加
    /// `populateAMDGPUTypeAndAttributeConversions`）
    pub fn rocdl_spaces(mut self) -> Self {
        self.spaces = GpuSpaces::Rocdl;
        self
    }

    /// gpu 地址空间按 NVVM 编号（convert-gpu-to-nvvm）
    pub fn nvvm_spaces(mut self) -> Self {
        self.spaces = GpuSpaces::Nvvm;
        self
    }

    /// 方言地址空间属性的编号
    fn dialect_space(&self, ctx: &Context, space: Attr) -> Option<u32> {
        use mlirformat::dialects::{amdgpu, gpu};
        if self.spaces == GpuSpaces::Rocdl
            && let Some(s) = amdgpu::AddressSpace::of(space, ctx)
        {
            return Some(match s {
                amdgpu::AddressSpace::fat_raw_buffer => 7,
                amdgpu::AddressSpace::buffer_rsrc => 8,
                amdgpu::AddressSpace::fat_structured_buffer => 9,
            });
        }
        let private = match self.spaces {
            GpuSpaces::Rocdl => 5,
            GpuSpaces::Nvvm => 0,
            GpuSpaces::None => return None,
        };
        Some(match gpu::AddressSpace::of(space, ctx)? {
            gpu::AddressSpace::global => 1,
            gpu::AddressSpace::workgroup => 3,
            gpu::AddressSpace::private => private,
            gpu::AddressSpace::constant => 4,
        })
    }

    /// 直接指定指针位宽。不指定时同 MLIR：`convert-func-to-llvm` 取模块上 `llvm.data_layout`（LLVM 数据布局字符串，
    /// 如 `e-p:32:32`）里地址空间 0 指针的位宽，`finalize-memref-to-llvm` 一律 64。只用来算无秩描述符背后那块内存的字节数
    pub fn pointer_bits(mut self, bits: u32) -> Self {
        self.pointer = bits;
        self
    }

    /// 指针位宽没指定时，取 `module` 上 `llvm.data_layout` 给的（同 MLIR `ConvertFuncToLLVMPass`）
    pub(super) fn llvm_data_layout(mut self, ssa: &StaticSingleAssignment<'_>, module: OpId) -> Self {
        let ctx = ssa.ctx();
        if self.pointer == 0 {
            let dl = ssa.op(module).data().attr(ssa.ctx(), "llvm.data_layout");
            if let Some(AttrData::Str { text: lit, .. }) = dl.map(|x| ctx.attr_data(x)) {
                self.pointer = dl_pointer_bits(ctx.sym_str(*lit)).unwrap_or(0);
            }
        }
        self
    }

    /// 指针的字节数
    pub fn pointer_bytes(&self) -> i64 {
        let bits = if self.pointer == 0 { DEFAULT_POINTER_BITS } else { self.pointer };
        i64::from(bits.div_ceil(8))
    }

    /// `index` 的字节数
    pub fn index_bytes(&self) -> i64 {
        i64::from(self.bits().div_ceil(8))
    }

    /// `index` 的位宽
    pub fn index_bits(&self) -> u32 {
        self.bits()
    }

    fn bits(&self) -> u32 {
        if self.index == 0 { DEFAULT_INDEX_BITS } else { self.index }
    }

    /// `index` 位宽没指定时，取 `op` 及其祖先上最近的 `dlti.dl_spec` 里的 `index` 项（同 MLIR
    /// `DataLayoutAnalysis::getAtOrAbove`）
    pub(crate) fn data_layout(mut self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Self {
        let ctx = ssa.ctx();
        if self.index != 0 {
            return self;
        }
        let mut cur = Some(op);
        while let Some(o) = cur {
            let spec = ssa.op(o).data().attr(ssa.ctx(), "dlti.dl_spec");
            if let Some(spec) = spec {
                if let Some(bits) = dl_index_bits(&alloc::format!("{spec}", spec = Printer::attr_text(ctx, spec))) {
                    self.index = bits;
                }
                return self;
            }
            cur = ssa.op(o).parent_op();
        }
        self
    }

    /// `index` 转成的整数类型
    pub fn index(&self, ctx: &Context) -> Ty {
        ctx.int(self.bits())
    }

    /// `!llvm.ptr`
    pub fn ptr(&self, ctx: &Context) -> Ty {
        mlirformat::Cursor::fixed_type(ctx, "!llvm.ptr")
    }

    /// 地址空间 `space` 的指针：`!llvm.ptr<N>`（0 写成 `!llvm.ptr`）
    pub fn ptr_in(&self, ctx: &Context, space: u32) -> Ty {
        if space == 0 { self.ptr(ctx) } else { mlirformat::Cursor::fixed_type(ctx, &alloc::format!("!llvm.ptr<{space}>")) }
    }

    /// memref（有秩或无秩）的地址空间，同 MLIR `getMemRefAddressSpace`：没写为 0，整数为它的值；
    /// 别的属性或不是 memref 为 `None`（转不了）
    pub fn memref_space(&self, ctx: &Context, ty: Ty) -> Option<u32> {
        let s = Shaped::of(Shaped::memref(ty, ctx)?, ctx);
        match s.memory_space() {
            None => Some(0),
            Some(a @ AttrData::Int { ty: None | Some(Ty::INDEX | TypeData::Integer { signedness: mlircontext::Signedness::Signless, .. }), .. }) => a.as_i64().and_then(|v| u32::try_from(v).ok()),
            Some(AttrData::Extended { ext, .. }) => self.dialect_space(ctx, ext),
            Some(_) => None,
        }
    }

    /// 无秩 memref（`memref<*xT>`）
    pub fn is_unranked_memref(&self, ctx: &Context, ty: Ty) -> bool {
        Shaped::memref(ty, ctx).is_some_and(|m| !m.rank().is_some())
    }

    /// 无秩 memref 的描述符 `!llvm.struct<(iN, ptr)>`：秩与指向有秩描述符的指针（同 MLIR，不随地址空间变）
    pub fn unranked_descriptor(&self, ctx: &Context) -> Ty {
        mlirformat::Cursor::fixed_type(ctx, &alloc::format!("!llvm.struct<(i{}, ptr)>", self.bits()))
    }

    /// memref 类型（有秩或无秩）转成的描述符；地址空间转不了为 `None`
    pub fn memref_descriptor(&self, ctx: &Context, ty: Ty) -> Option<Ty> {
        let space = self.memref_space(ctx, ty)?;
        if self.is_unranked_memref(ctx, ty) {
            return Some(self.unranked_descriptor());
        }
        Some(self.descriptor_in(ctx, self.memref_rank(ctx, ty)?, space))
    }

    /// 有秩 memref 的秩；不是有秩 memref 为 `None`
    pub fn memref_rank(&self, ctx: &Context, ty: Ty) -> Option<usize> {
        Shaped::memref(ty, ctx)?.rank()
    }

    /// 秩为 `rank` 的 memref 描述符：`!llvm.struct<(ptr, ptr, iN, array<R x iN>, array<R x iN>)>`
    /// （分配的指针、对齐的指针、偏移、各维大小、各维步长；秩 0 没有后两项）
    pub fn descriptor(&self, ctx: &Context, rank: usize) -> Ty {
        self.descriptor_in(ctx, rank, 0)
    }

    /// 同 [`LlvmTypes::descriptor`]，两个指针在地址空间 `space`（`ptr<N>`）
    pub fn descriptor_in(&self, ctx: &Context, rank: usize, space: u32) -> Ty {
        let i = self.bits();
        let p = if space == 0 { String::from("ptr") } else { alloc::format!("ptr<{space}>") };
        let text = if rank == 0 {
            alloc::format!("!llvm.struct<({p}, {p}, i{i})>")
        } else {
            alloc::format!("!llvm.struct<({p}, {p}, i{i}, array<{rank} x i{i}>, array<{rank} x i{i}>)>")
        };
        mlirformat::Cursor::fixed_type(ctx, &text)
    }

    /// 描述符展开后第 `k` 项在结构体里的位置：0..=2 是两个指针与偏移，之后依次是各维大小、各维步长
    pub(super) fn descriptor_field_pos(k: usize, rank: usize) -> Vec<i64> {
        match k {
            0..=2 => alloc::vec![k as i64],
            _ if k < 3 + rank => alloc::vec![3, (k - 3) as i64],
            _ => alloc::vec![4, (k - 3 - rank) as i64],
        }
    }

    /// 描述符展开成标量时各项的类型（函数签名里 memref 参数这样传）
    pub fn descriptor_fields(&self, ctx: &Context, rank: usize) -> Vec<Ty> {
        self.descriptor_fields_in(ctx, rank, 0)
    }

    /// 同 [`LlvmTypes::descriptor_fields`]，指针在地址空间 `space`
    pub fn descriptor_fields_in(&self, ctx: &Context, rank: usize, space: u32) -> Vec<Ty> {
        let mut v = alloc::vec![self.ptr_in(ctx, space), self.ptr_in(ctx, space), self.index(ctx)];
        v.extend((0..2 * rank).map(|_| self.index(ctx)));
        v
    }

    /// `!llvm.func<ret (args..)>`：没有结果为 `void`，多个结果打包成结构体
    pub fn func_type(&self, ctx: &Context, inputs: &[Ty], results: &[Ty]) -> Ty {
        let args: Vec<String> = inputs.iter().map(|&t| Printer::type_text(ctx, t)).collect();
        let ret = self.packed(ctx, results).map_or_else(|| String::from("void"), |t| t.to_string());
        mlirformat::Cursor::fixed_type(ctx, &alloc::format!("!llvm.func<{ret} ({})>", args.join(", ")))
    }

    /// 多个值打包成的类型：没有为 `None`，一个就是它，多个为结构体
    pub fn packed(&self, ctx: &Context, tys: &[Ty]) -> Option<Ty> {
        match tys {
            [] => None,
            [t] => Some(t.clone()),
            _ => {
                let fields: Vec<String> = tys.iter().map(|&t| Printer::type_text(ctx, t)).collect();
                Some(mlirformat::Cursor::fixed_type(ctx, &alloc::format!("!llvm.struct<({})>", fields.join(", "))))
            }
        }
    }

    /// 转换后的类型；不需要转的原样返回
    pub fn convert(&self, ctx: &Context, ty: Ty) -> Ty {
        if Shaped::memref(ty, ctx).is_some() {
            return self.memref_descriptor(ctx, ty).unwrap_or_else(|| ty.clone());
        }
        match ctx.ty_data(ty) {
            &TypeData::Index => self.index(ctx),
            TypeData::Integer { width, .. } => ctx.int(*width),
            // f4 / f6 / f8 → 同宽整数（同 MLIR `convertFloatType`）
            TypeData::Float(k) if !Self::float_native(*k) && Self::float_convertible(*k) => ctx.int(Self::float_width(*k)),
            _ if let Some(s) = Shaped::of(ty, ctx) && Shaped::vector(ty, ctx).is_some() => self.vector(ctx, s),
            // 函数类型的值是函数指针（同 MLIR `convertFunctionType`）
            _ if let Some(_s) = Signature::of(ctx, ty) => self.ptr(ctx),
            // complex<T> → `!llvm.struct<(T, T)>`（同 MLIR `convertComplexType`）
            // nvvm 下 `!gpu.mma_matrix` → wmma 片段（同 MLIR `convertMMAToLLVMType`）
            TypeData::Extended(e) if self.spaces == GpuSpaces::Nvvm && e.name == "gpu.mma_matrix" => gpu_lower::mma_llvm_type(ctx, ty).unwrap_or_else(|| ty.clone()),
            // 结构体按元素转，具名的改名为 `_Converted.<名>`（见 llvm_struct）
            TypeData::Extended(e) if e.name == "llvm.struct" => self.convert_struct(ctx, ty).unwrap_or_else(|| ty.clone()),
            TypeData::Complex(e) => {
                let e = self.convert(ctx, *e);
                mlirformat::Cursor::fixed_type(ctx, &alloc::format!("!llvm.struct<({e}, {e})>", e = Printer::type_text(ctx, e)))
            }
            _ => ty.clone(),
        }
    }

    /// 有没有转换规则（同 MLIR `LLVMTypeConverter` 给不给结果）：`tf32`、tensor、tuple、`none`、token、非 llvm 方言的
    /// 类型（含作 vector / memref / complex 的元素）没有
    pub(super) fn convertible(&self, ctx: &Context, ty: Ty) -> bool {
        match ctx.ty_data(ty) {
            TypeData::Float(k) => Self::float_convertible(*k),
            _ if Shaped::tensor(ty, ctx).is_some() => false,
            _ if let Some(s) = Shaped::of(ty, ctx) => self.convertible(ctx, s.elem),
            TypeData::Complex(e) => self.convertible(ctx, *e),
            TypeData::Tuple(_) | &TypeData::NoneType | TypeData::Token => false,
            TypeData::Extended(e) => e.name.starts_with("llvm.") || (self.spaces == GpuSpaces::Nvvm && e.name == "gpu.mma_matrix"),
            TypeData::Integer { .. } | &TypeData::Index | _ if let Some(_s) = Signature::of(ctx, ty) => true,
        }
    }

    /// 向量（同 MLIR `convertVectorType`）：0 维 → `vector<1xT>`；一维照转元素；n 维（固定长度的前几维）→
    /// 嵌套 `!llvm.array<d0 x array<.. x vector<dn x T>>>`
    fn vector(&self, ctx: &Context, s: &mlirformat::Shaped<'_>) -> Ty {
        let elem = self.convert(ctx, s.elem);
        let dims = s.shape.as_deref().unwrap_or(&[]);
        let one = |n: &mlircontext::Dim| ctx.ty(TypeData::Shaped { kind: ShapedKind::Vector, shape: Some(alloc::vec![n.clone()].into()), elem: elem, extras: s.extras.iter().cloned().collect().into() });
        match dims {
            [] => one(&mlircontext::Dim::Static(1)),
            [_] => Shaped::with_elem(TypeData::Shaped(alloc::boxed::Box::new(s.clone())), elem, ctx),
            [lead @ .., last] => {
                let mut t = one(last).to_string();
                for d in lead.iter().rev() {
                    let mlircontext::Dim::Static(n) = d else { return TypeData::Shaped(alloc::boxed::Box::new(s.clone())) };
                    t = alloc::format!("!llvm.array<{n} x {}>", t.strip_prefix("!llvm.").unwrap_or(&t));
                }
                mlirformat::Cursor::fixed_type(ctx, &t)
            }
        }
    }

    /// 浮点语义的 op 有操作数 / 结果是 LLVM 不支持的浮点（转成整数的 f4/f6/f8 或转不了的 tf32）：不转
    /// （同 MLIR `opHasUnsupportedFloatingPointTypes`）
    pub(super) fn unsupported_fp(rw: &Rewriter<'_, '_>, op: OpId) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let bad = |v: &ValueId| match ctx.ty_data(ssa.value(*v).ty()) {
            TypeData::Float(k) => !LlvmTypes::float_native(*k),
            _ if let Some(s) = Shaped::of(ssa.value(*v).ty(), ctx) => matches!(ctx.ty_data(s.elem), TypeData::Float(k) if !LlvmTypes::float_native(*k)),
            _ => false,
        };
        ssa.op(op).operands().iter().any(bad) || ssa.op(op).results().iter().any(bad)
    }

    /// LLVM 原生的浮点（bf16 / f16 / f32 / f64 / f80 / f128）
    pub(super) fn float_native(k: FloatKind) -> bool {
        matches!(k, FloatKind::BF16 | FloatKind::F16 | FloatKind::F32 | FloatKind::F64 | FloatKind::F80 | FloatKind::F128)
    }

    /// 有转换规则的浮点：原生的，以及转成同宽整数的 f4 / f6 / f8；`tf32` 没有
    pub(super) fn float_convertible(k: FloatKind) -> bool {
        k != FloatKind::TF32
    }

    /// f4 / f6 / f8 的位宽（其余不转成整数，给 0 不会用到）
    fn float_width(k: FloatKind) -> u32 {
        use FloatKind as F;
        match k {
            F::F4E2M1FN => 4,
            F::F6E2M3FN | F::F6E3M2FN => 6,
            F::F8E5M2 | F::F8E4M3 | F::F8E4M3FN | F::F8E5M2FNUZ | F::F8E4M3FNUZ | F::F8E4M3B11FNUZ | F::F8E3M4 | F::F8E8M0FNU => 8,
            _ => 0,
        }
    }

    /// 属性里带的类型也转换（`42 : index` → `42 : i32`）；用于常量
    pub fn convert_attr(&self, ctx: &Context, a: Attr) -> Attr {
        let ty = |t: &Option<Ty>| t.as_ref().map(|t| self.convert(ctx, *t));
        match ctx.attr_data(a) {
            AttrData::Int { ty: t, .. } | AttrData::Float { ty: t, .. } | AttrData::Builtin { ty: t, .. } | AttrData::Extended { ty: t, .. } => a.retyped(ty(t)),
            _ => a.clone(),
        }
    }
}

/// 多级位置属性 `array<i64: i, j, ..>`
pub(super) fn positions(ctx: &Context, p: &[i64]) -> Attr {
    ctx.dense_array(64, &p[..])
}

/// n 维（≥ 2）向量；前几维都是固定长度时给出前几维
pub(super) fn nd_lead(ctx: &Context, ty: Ty) -> Option<Vec<i64>> {
    let dims = Shaped::vector(ty, ctx)?.shape?;
    if dims.len() < 2 {
        return None;
    }
    dims[..dims.len() - 1].iter().map(|d| if let mlircontext::Dim::Static(n) = d { Some(n) } else { None }).collect()
}

/// n 维向量的一行（最后一维的一维向量），转换后的类型
fn nd_row(ctx: &Context, t: &LlvmTypes, ty: Ty) -> Ty {
    let Some(s) = Shaped::of(ty, ctx) else { return t.convert(ctx, ty) };
    let last = s.shape.as_deref().and_then(|d| d.last()).cloned().unwrap_or(mlircontext::Dim::Static(1));
    let row = ctx.ty(TypeData::Shaped { kind: ShapedKind::Vector, shape: Some(alloc::vec![last].into()), elem: s.elem.clone(), extras: s.extras.clone().into() });
    t.convert(ctx, row)
}

/// n 维向量上的逐元素 op 按行展开（同 MLIR `handleMultidimensionalVectors`）：操作数转成嵌套数组，结果从
/// `llvm.mlir.poison` 起，对前几维的每个位置取出各操作数的一行、建一份一维的同名 op（随后由本转换再转）、
/// 插回结果。不是 n 维向量、或操作数前几维对不上时不做
pub(super) fn unroll(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, op: OpId) -> bool {
    let ctx = rw.ctx();
    let [res] = rw.ssa().op(op).results()[..] else { return false };
    let res_ty = rw.ty_of(res);
    let Some(lead) = nd_lead(ctx, res_ty) else { return false };
    let operands = rw.ssa().op(op).operands().to_vec();
    if operands.iter().any(|&v| nd_lead(ctx, rw.ssa().value(v).ty()).as_ref() != Some(&lead)) {
        return false;
    }
    let rows: Vec<Ty> = operands.iter().map(|&v| nd_row(ctx, t, rw.ssa().value(v).ty())).collect();
    let arrays: Vec<ValueId> = operands.iter().map(|&v| Cast::operand(rw, t, v, op)).collect();
    let res_array = t.convert(ctx, res_ty);
    let res_row = nd_row(ctx, t, res_ty);
    let h_res = res_array;
    let mut desc = Cast::make(rw, op, &mlirformat::dialects::llvm::PoisonOp { res: h_res, ..Default::default() });
    let total: i64 = lead.iter().product();
    for k in 0..total {
        // 行主序的第 k 个位置
        let mut pos = alloc::vec![0i64; lead.len()];
        let mut r = k;
        for (p, &n) in pos.iter_mut().zip(&lead).rev() {
            *p = r % n;
            r /= n;
        }
        let at = positions(ctx, &pos);
        let parts: Vec<ValueId> = arrays.iter().zip(&rows).map(|(&a, row)| {
            let h_res = row;
            Cast::make(rw, op, &mlirformat::dialects::llvm::ExtractValueOp { container: a, position: at.clone(), res: *h_res, ..Default::default() })
        }).collect();
        let c = rw.clone(op, &mut mlircontext::Mapping::new(), At::Before(op));
        for (i, &v) in parts.iter().enumerate() {
            rw.set_operand(c, i, v);
        }
        let cr = rw.ssa().op(c).results()[0];
        let h_ty = res_row;
        rw.set_result_type(c, cr, h_ty);
        let h_res = res_array;
        desc = Cast::make(rw, op, &mlirformat::dialects::llvm::InsertValueOp { container: desc, value: cr, position: at, res: h_res, ..Default::default() });
    }
    Cast::replace(rw, op, &[desc]);
    true
}

/// 删掉本次转换物化出来、最后没人用的 cast（连锁删）：同 MLIR 转换结束时丢弃没有使用者的物化
/// `keep` 已排好序
pub(super) fn drop_dead_casts(ssa: &mut StaticSingleAssignment<'_>, root: OpId, skip: &[OpId], keep: &[OpId]) {
    let mut casts: Vec<OpId> = Split::ops_within(ssa, root, skip).into_iter().filter(|&o| ssa.op(o).is::<UnrealizedConversionCast>() && keep.binary_search(&o).is_err()).collect();
    loop {
        let before = casts.len();
        casts.retain(|&o| {
            if ssa.op(o).results().iter().any(|&r| ssa.value(r).has_uses()) {
                return true;
            }
            ssa.op_mut(o).erase();
            false
        });
        if casts.len() == before {
            break;
        }
    }
}


/// `root` 内部（`skip` 的内部除外）现有的 cast，排好序：转换前记下，转换后 [`drop_dead_casts`] 不动它们
pub(super) fn casts_before(ssa: &StaticSingleAssignment<'_>, root: OpId, skip: &[OpId]) -> Vec<OpId> {
    let mut v: Vec<OpId> = Split::ops_within(ssa, root, skip).into_iter().filter(|&o| ssa.op(o).is::<UnrealizedConversionCast>()).collect();
    v.sort_unstable();
    v
}

/// 把 `v` 转成 `to` 的物化放在哪（同 MLIR 转换驱动）：紧跟 `v` 的定义（块参数在块首；还没定义的占位值在
/// `fallback`）。定义处紧跟着的一串转换里已有同样的就给出它（`Ok`），否则给出插入位置（`Err`）
/// `old`（升序）里的是转换开始前就有的转换，不复用（同 MLIR：驱动只复用自己物化的）
fn cast_site(ssa: &StaticSingleAssignment<'_>, v: ValueId, to: Ty, fallback: At, old: &[OpId]) -> Result<ValueId, At> {
    let (at, mut next) = match ssa.value(v).def() {
        Def::Result(d, _) => (At::After(d), ssa.op(d).next()),
        Def::Arg(b, _) => (At::Start(b), ssa.block(b).first_op()),
        Def::Forward(_) => return Err(fallback),
    };
    while let Some(o) = next {
        let Some(c) = ssa.op(o).get::<UnrealizedConversionCast>() else { break };
        if c.inputs[..] == [v] && c.outputs.len() == 1 && c.outputs[0] == to && old.binary_search(&o).is_err() {
            return Ok(ssa.op(o).results()[0]);
        }
        next = ssa.op(o).next();
    }
    Err(at)
}

/// 类型对不上时插 `builtin.unrealized_conversion_cast`
pub(super) struct Cast;

impl Cast {
    /// `v` 当作 `to` 类型用：类型相同原样返回；`v` 本身是从 `to` 类型转来的，取转换前的值；`v` 已有转成 `to` 的
    /// 转换就复用；否则紧跟 `v` 的定义插转换（块参数插在块首），同 MLIR 转换驱动物化的位置与缓存
    pub(super) fn to(rw: &mut Rewriter<'_, '_>, v: ValueId, to: Ty, before: OpId) -> ValueId {
        if rw.ssa().value(v).ty() == to {
            return v;
        }
        if let Some(c) = rw.ssa().value(v).defining::<UnrealizedConversionCast>()
            && let [input] = c.inputs[..]
            && rw.ssa().value(input).ty() == to
        {
            return input;
        }
        let at = match cast_site(rw.ssa(), v, to, At::Before(before), rw.old_casts()) {
            Ok(c) => return c,
            Err(at) => at,
        };
        let c = rw.create_at(
            &UnrealizedConversionCast {
                inputs: alloc::vec![v],
                outputs: alloc::vec![to],
                ..Default::default()
            },
            at,
        );
        rw.ssa().op(c).results()[0]
    }

    /// `v` 拆成 `to` 这几个类型的值（一转多，如 RV32 的 `i64` 拆成一对寄存器）：`v` 本身是从这几个类型合来的，
    /// 取合之前的值；已有同样的拆分就复用；否则紧跟 `v` 的定义插转换
    pub(super) fn to_many(rw: &mut Rewriter<'_, '_>, v: ValueId, to: &[Ty], before: OpId) -> Vec<ValueId> {
        if let Some(c) = rw.ssa().value(v).defining::<UnrealizedConversionCast>()
            && c.inputs.len() == to.len()
            && c.inputs.iter().zip(to).all(|(&i, t)| rw.ssa().value(i).ty() == *t)
        {
            return c.inputs;
        }
        let (at, mut next) = match rw.ssa().value(v).def() {
            Def::Result(d, _) => (At::After(d), rw.ssa().op(d).next()),
            Def::Arg(b, _) => (At::Start(b), rw.ssa().block(b).first_op()),
            Def::Forward(_) => (At::Before(before), None),
        };
        while let Some(o) = next {
            let Some(c) = rw.ssa().op(o).get::<UnrealizedConversionCast>() else { break };
            if c.inputs[..] == [v] && c.outputs.len() == to.len() && c.outputs.iter().zip(to).all(|(&o, t)| o == *t) {
                return rw.ssa().op(o).results().to_vec();
            }
            next = rw.ssa().op(o).next();
        }
        let h_outputs: Vec<mlircontext::Ty> = to.iter().map(|t| t).copied().collect();
        let c = rw.create_at(&UnrealizedConversionCast { inputs: alloc::vec![v], outputs: h_outputs, ..Default::default() }, at);
        rw.ssa().op(c).results().to_vec()
    }

    /// 用几个转换后的值 `parts`（合起来是一个值，如 RV32 的 `i64` 的低半、高半）替换单结果 op `root` 并删掉它
    pub(super) fn replace_many(rw: &mut Rewriter<'_, '_>, root: OpId, parts: &[ValueId]) {
        let old = rw.ssa().op(root).results()[0];
        if !rw.ssa().value(old).has_uses() {
            rw.erase(root);
            return;
        }
        let ty = rw.ssa().value(old).ty();
        let h_outputs = alloc::vec![ty];
        let c = rw.create(&UnrealizedConversionCast { inputs: parts.to_vec(), outputs: h_outputs, ..Default::default() }, root);
        let v = rw.ssa().op(c).results()[0];
        rw.replace(root, &[v]);
    }

    /// 源 op 的操作数 `v` 换成转换后的类型
    pub(super) fn operand(rw: &mut Rewriter<'_, '_>, types: &LlvmTypes, v: ValueId, before: OpId) -> ValueId {
        let ctx = rw.ctx();
        let to = types.convert(ctx, rw.ssa().value(v).ty());
        Self::to(rw, v, to, before)
    }

    /// 用 `with`（转换后的值）替换 `root` 的各结果并删掉 `root`：类型不同的转回原类型再给还没转换的使用者（没有使用者的不转）
    pub(super) fn replace(rw: &mut Rewriter<'_, '_>, root: OpId, with: &[ValueId]) {
        let olds = rw.ssa().op(root).results().to_vec();
        let mut vs = Vec::with_capacity(with.len());
        for (&old, &new) in olds.iter().zip(with) {
            // 没有使用者 ⇒ 不用转回原类型（同 MLIR：只给还有使用者的值物化 cast）
            if !rw.ssa().value(old).has_uses() {
                vs.push(new);
                continue;
            }
            let ty = rw.ty_of(old);
            vs.push(Self::to(rw, new, ty, root));
        }
        rw.replace(root, &vs);
    }

    /// 新建单结果 op `t`（插在 `root` 之前）并用它替换 `root`
    pub(super) fn replace_with<T>(rw: &mut Rewriter<'_, '_>, root: OpId, t: &T) -> bool
    where
        for<'b> T: mlircontext::Op,
    {
        let n = rw.create(t, root);
        let v = rw.ssa().op(n).results()[0];
        Self::replace(rw, root, &[v]);
        true
    }

    /// 新建单结果 op `t`（插在 `before` 之前），返回它的结果
    pub(super) fn make<T>(rw: &mut Rewriter<'_, '_>, before: OpId, t: &T) -> ValueId
    where
        for<'b> T: mlircontext::Op,
    {
        let n = rw.create(t, before);
        rw.ssa().op(n).results()[0]
    }
}

/// LLVM 数据布局字符串里地址空间 0 指针的位宽：`-` 分隔的各项中 `p:<size>:…` 或 `p0:<size>:…`
fn dl_pointer_bits(dl: &str) -> Option<u32> {
    dl.split('-').find_map(|item| {
        let rest = item.strip_prefix('p')?;
        let (space, rest) = rest.split_once(':')?;
        if !(space.is_empty() || space == "0") {
            return None;
        }
        rest.split(':').next()?.parse().ok()
    })
}

/// 声明用到的运行时函数（`malloc` / `free` / `memrefCopy` 等）：放进调用所在的最近一层符号表（同 MLIR
/// `lookupOrCreateFn` 取 `SymbolTable::getNearestSymbolTable`），已有同名的不再声明
pub(super) fn declare_runtime(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, t: &LlvmTypes, needed: &alloc::collections::BTreeSet<&'static str>) {
    let ctx = cx.ctx();
    use mlirformat::dialects::llvm;
    // 各符号表（调用所在的最近一层：模块、gpu.module 等）按第一次调用的先后列出用到的运行时函数
    let mut tables: Vec<(OpId, Vec<&'static str>)> = Vec::new();
    let mut seen: alloc::collections::BTreeSet<&'static str> = alloc::collections::BTreeSet::new();
    let calls: Vec<OpId> = ssa.op(root).preorder().collect();
    for o in calls {
        let Some(c) = ssa.op(o).get::<llvm::CallOp>() else { continue };
        let Some(AttrData::SymbolRef(path)) = c.callee.map(|x| ctx.attr_data(x)) else { continue };
        let Some(&name) = path.first().and_then(|n| needed.iter().find(|&&w| w == n.trim_start_matches('@'))) else { continue };
        let mut table = ssa.op(o).parent_op();
        while let Some(p) = table
            && !cx.ctx().has_trait(ssa.op(p).data(), Traits::SYMBOL_TABLE)
        {
            table = ssa.op(p).parent_op();
        }
        let table = table.unwrap_or(root);
        seen.insert(name);
        match tables.iter_mut().find(|(t, _)| *t == table) {
            Some((_, names)) if !names.contains(&name) => names.push(name),
            Some(_) => {}
            None => tables.push((table, alloc::vec![name])),
        }
    }
    // 没找到调用的（调用在别处生成）放进根
    let rest: Vec<&'static str> = needed.iter().copied().filter(|n| !seen.contains(n)).collect();
    if !rest.is_empty() {
        match tables.iter_mut().find(|(t, _)| *t == root) {
            Some((_, names)) => names.extend(rest),
            None => tables.push((root, rest)),
        }
    }
    let mut b = Build::new(ssa, cx.dialects());
    for (table, names) in tables {
        let Some(&r) = b.ssa.op(table).regions().first() else { continue };
        let Some(&top) = b.ssa.region(r).blocks().first() else { continue };
        let existing: Vec<String> = b
            .ssa
            .block(top)
            .ops()
            .filter_map(|o| b.ssa.op(o).get::<llvm::LLVMFuncOp>())
            .filter_map(|f| match ctx.attr_data(f.sym_name) {
                AttrData::Str { text: lit, .. } => Some(String::from(ctx.sym_str(*lit))),
                _ => None,
            })
            .collect();
        // 同上游：每个新声明插在最前面，所以后用到的在前
        for name in names {
            if existing.iter().any(|e| e == name) {
                continue;
            }
            let ty = match name {
                "malloc" | "_mlir_memref_to_llvm_alloc" => t.func_type(ctx, &[t.index(ctx)], &[t.ptr(ctx)]),
                "aligned_alloc" | "_mlir_memref_to_llvm_aligned_alloc" => t.func_type(ctx, &[t.index(ctx), t.index(ctx)], &[t.ptr(ctx)]),
                "memrefCopy" => t.func_type(ctx, &[t.index(ctx), t.ptr(ctx), t.ptr(ctx)], &[]),
                _ => t.func_type(ctx, &[t.ptr(ctx)], &[]),
            };
            b.op(&llvm::LLVMFuncOp { sym_name: ctx.str_attr(&name), function_type: ctx.attr(AttrData::Type(ty)), ..Default::default() }, At::Start(top));
        }
    }
}

/// 方言属性改挂到另一个名字下（`#arith.overflow<nsw>` → `#llvm.overflow<nsw>`）；`<none>` 或空为 `None`
pub(super) fn rename_flags(ctx: &Context, a: &Option<Attr>, name: &str) -> Option<Attr> {
    let Some(AttrData::Extended { ext, .. }) = a.map(|x| ctx.attr_data(x)) else { return None };
    let raw = ext.body.as_deref()?.trim_matches(|c| c == '<' || c == '>');
    // 按位枚举的规范写法（同 MLIR 打印 `FastmathFlags`）：固定顺序、`, ` 分隔，七个全有写 `fast`
    const ORDER: [&str; 7] = ["nnan", "ninf", "nsz", "arcp", "contract", "afn", "reassoc"];
    let set: Vec<&str> = raw.split(',').map(str::trim).filter(|f| !f.is_empty() && *f != "none").collect();
    let all = set.contains(&"fast") || ORDER.iter().all(|f| set.contains(f));
    let flags: Vec<&str> = if all { alloc::vec!["fast"] } else { ORDER.iter().copied().filter(|f| set.contains(f)).collect() };
    if flags.is_empty() {
        return None;
    }
    Some(crate::consts::raw_attr(ctx, &name, &alloc::format!("<{}>", flags.join(", "))))
}

/// 转换 pass 的公共部分：规则表、行为表、源方言
pub(super) struct Lowering {
    rules: RuleTable,
    behaviors: Behaviors,
    sources: &'static [&'static str],
    /// 源方言是非法的（MLIR 里 `addIllegalDialect`）：转完还剩就报错；否则转不了的原样留着（部分转换）
    illegal: bool,
    /// 目标方言（合法、不先试折叠）：缺省 `llvm`
    target: &'static str,
}

impl Lowering {
    /// 源方言非法：转完还剩源方言的 op 就报错
    pub(super) fn new(rules: RuleTable, sources: &'static [&'static str]) -> Self {
        Self { rules, behaviors: Behaviors::upstream(), sources, illegal: true, target: "llvm" }
    }

    /// 目标方言换成 `ns`（如 `emitc`）：它的 op 与 `builtin.unrealized_conversion_cast` 合法
    pub(super) fn target(mut self, ns: &'static str) -> Self {
        self.target = ns;
        self
    }

    fn legal(&self, name: &str) -> bool {
        name.split_once('.').is_some_and(|(ns, _)| ns == self.target) || name == "builtin.unrealized_conversion_cast"
    }

    /// 部分转换：转不了的源方言 op 原样留着（同 MLIR 只把 llvm 方言设为合法的 `LLVMConversionTarget`）
    pub(super) fn partial(rules: RuleTable, sources: &'static [&'static str]) -> Self {
        Self { illegal: false, ..Self::new(rules, sources) }
    }

    pub(super) fn rules_mut(&mut self) -> &mut RuleTable {
        &mut self.rules
    }

    /// 对 `root` 内部的每个 op 试一次规则（隔离的子 op 各自一个任务，经 `exec` 并行）；完了还有源方言的 op 就报错。
    /// 不合法的 op（目标方言以外的）先试折叠（[`fold_first`]）
    pub(super) fn run<'a>(&self, pass: &str, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        Split::run(pass, cx, ssa, root, exec, &|ssa: &mut StaticSingleAssignment<'_>, root: OpId, skip: &[OpId]| {
            // 转换前已有的 cast（用户写的）不动
            let before = casts_before(ssa, root, skip);
            // 先折叠全部源 op（见 [`fold_first`]），再逐个套规则（新物化的常量也在内）
            for o in Split::ops_within(ssa, root, skip) {
                if ssa.op(o).exists() && !self.legal(ssa.op(o).name()) {
                    fold_first(cx, &self.behaviors, ssa, o, &|name: &str| self.is_source(name));
                }
            }
            // 工作栈：规则新建的源方言 op（如 n 维向量逐行展开出的一维 op）紧接着转换（同 MLIR 驱动递归合法化新 op）
            let mut work: Vec<OpId> = Split::ops_within(ssa, root, skip).into_iter().rev().collect();
            while let Some(o) = work.pop() {
                if !ssa.op(o).exists() {
                    continue;
                }
                let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors).keep_old_casts(&before);
                self.rules.apply(o, &mut rw);
                let made: Vec<OpId> = rw.into_log().into_iter().filter_map(|c| if let crate::Change::Inserted(n) = c { Some(n) } else { None }).collect();
                work.extend(made.into_iter().rev().filter(|&n| n != o && ssa.op(n).exists() && self.rules.covers(ssa.op(n).name())));
            }
            drop_dead_casts(ssa, root, skip, &before);
            self.check(pass, ssa, root, skip)
        })
    }

    fn is_source(&self, name: &str) -> bool {
        let ns = name.split_once('.').map_or(name, |(ns, _)| ns);
        self.sources.contains(&ns)
    }

    fn check(&self, pass: &str, ssa: &StaticSingleAssignment<'_>, root: OpId, skip: &[OpId]) -> Result<(), PassError> {
        if !self.illegal {
            return Ok(());
        }
        for o in Split::ops_within(ssa, root, skip) {
            let name = ssa.op(o).name();
            let ns = name.split_once('.').map_or(name, |(ns, _)| ns);
            if self.sources.contains(&ns) {
                return Err(PassError::new(pass, alloc::format!("`{name}` 没能转换")).at(o));
            }
        }
        Ok(())
    }
}

/// `LLVMConversionTarget` 里合法的 op：llvm 方言与 `builtin.unrealized_conversion_cast`（其余 op 转换驱动都会先试折叠）
pub(super) fn llvm_legal(name: &str) -> bool {
    name.starts_with("llvm.") || name == "builtin.unrealized_conversion_cast"
}

/// 同 MLIR 转换驱动的 `legalizeWithFold`（`DialectConversionFoldingMode::BeforePatterns`）：要转换的 op 先试折叠。
/// - 原地改写了：再折，直到折不动；op 留给转换规则；
/// - 折成已有的值：直接替换、删掉 op；
/// - 折成常量：按方言物化成常量 op 插在 op 之前；物化出的 op 本转换转不了（`convertible` 为假）就不折
///   （同 MLIR：新常量合法化失败则回滚折叠）。转得了的常量与其它源 op 一起由转换规则转换。
///
/// MLIR 的转换驱动替换 op 时并不立刻删除，后面的 op 折叠时还能看到原来的定义（如 `memref.cast`）；这里的转换是立刻
/// 替换的，所以调用方要先对全部源 op 扫一遍 [`fold_first`]，再开始转换。返回 `true` 表示 op 已被折掉。常量 op 本身不折。
pub(super) fn fold_first(cx: PassCx<'_>, behaviors: &Behaviors, ssa: &mut StaticSingleAssignment<'_>, o: OpId, convertible: &dyn Fn(&str) -> bool) -> bool {
    use crate::behaviors::{FoldOutcome, Folded};
    // 原地改写最多连着做几次（防止两条改写来回改）
    const MAX_IN_PLACE: usize = 16;
    for _ in 0..MAX_IN_PLACE {
        if cx.ctx().has_trait(ssa.op(o).data(), Traits::CONSTANT_LIKE) {
            return false;
        }
        let rs = match behaviors.fold().fold(cx.ctx(), ssa, o) {
            FoldOutcome::None => return false,
            FoldOutcome::InPlace => continue,
            FoldOutcome::Replace(rs) => rs,
        };
        let dialect = String::from(ssa.op(o).name().split('.').next().unwrap_or(""));
        let mut made = Vec::new();
        let mut with = Vec::with_capacity(rs.len());
        for (i, r) in rs.into_iter().enumerate() {
            match r {
                Folded::Value(v) => with.push(v),
                Folded::Attr(a) => {
                    let ty = ssa.op(o).data().result_types()[i];
                    let state = behaviors.fold().materialize(ssa, &dialect, a, ty).filter(|(name, _)| convertible(name));
                    let Some((name, st)) = state else {
                        for c in made {
                            ssa.op_mut(c).erase();
                        }
                        return false;
                    };
                    let c = cx.dialects().create_state(ssa, name, st, At::Before(o));
                    made.push(c);
                    with.push(ssa.op(c).results()[0]);
                }
            }
        }
        ssa.op_mut(o).replace(&with);
        return true;
    }
    false
}

/// 一个转换任务：在 `ssa` 里 `root` 内部做转换；`skip` 里的 op 自己要处理，但它们的内部已由别的任务处理过
pub(super) type Work<'f, 'a> = dyn Fn(&mut StaticSingleAssignment<'a>, OpId, &[OpId]) -> Result<(), PassError> + Sync + 'f;

/// 带产出的转换任务：另收到各子任务的产出（同 [`Work`]），交回自己的产出
pub(super) type WorkWith<'f, 'a, T> = dyn Fn(&mut StaticSingleAssignment<'a>, OpId, &[OpId], Vec<T>) -> Result<T, PassError> + Sync + 'f;

/// 转换的任务拆分：`root` 的直接子 op 中隔离的（`IsIsolatedFromAbove`，如 `func.func`）各自借出成独立的 IR，
/// 一个子 op 一个任务交给 `exec` 并行（子 op 里还有隔离的 op 就再拆）；全部归还后，再在原地处理剩下的部分
/// （隔离子 op 本身与它们之外的 op）。可拆的不到两个时不借出，原地一次做完。
pub(super) struct Split;

impl Split {
    pub(super) fn run<'a>(pass: &str, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'a>, root: OpId, exec: &MultiThreadExecutor, work: &Work<'_, 'a>) -> Result<(), PassError> {
        Self::run_with(pass, cx, ssa, root, exec, &|ssa: &mut StaticSingleAssignment<'_>, root: OpId, skip: &[OpId], _: Vec<()>| work(ssa, root, skip))
    }

    /// 同 [`Split::run`]，各任务有产出：子任务的产出交给外层任务，外层的产出返回
    pub(super) fn run_with<'a, T: Send>(pass: &str, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'a>, root: OpId, exec: &MultiThreadExecutor, work: &WorkWith<'_, 'a, T>) -> Result<T, PassError> {
        let mut units = Vec::new();
        for &r in ssa.op(root).regions() {
            for &b in ssa.region(r).blocks() {
                units.extend(ssa.block(b).ops().filter(|&o| !ssa.op(o).regions().is_empty() && cx.ctx().has_trait(ssa.op(o).data(), Traits::IS_ISOLATED_FROM_ABOVE)));
            }
        }
        // 单线程也照样借出逐个跑（不看线程数），任何线程数产物逐字节相同
        if units.len() < 2 {
            return work(ssa, root, &[], Vec::new());
        }
        // 借不出的留给外层；借出的搬成单独的图，各在一个任务里做，做完依次归还
        let mut results: Vec<Option<(ControlFlowGraph, Result<T, PassError>)>> = units.iter().map(|_| None).collect();
        exec.scope(|s| {
            for (loan, out) in ssa.lend(&units).into_iter().zip(results.iter_mut()) {
                s.execute(move || {
                    let op = loan.op();
                    if let Ok(mut child) = loan.take() {
                        let ran = Self::run_with(pass, cx, &mut StaticSingleAssignment::new(&mut child), op, exec, work);
                        *out = Some((child, ran));
                    }
                }, None);
            }
        });
        let (mut done, mut outs) = (Vec::new(), Vec::new());
        for (&op, r) in units.iter().zip(results) {
            let Some((child, ran)) = r else { continue };
            ssa.unlend(child).map_err(|e| PassError::new(pass, alloc::format!("归还借出的 op 失败：{e}")).at(op))?;
            done.push(op);
            outs.push(ran);
        }
        let outs = outs.into_iter().collect::<Result<Vec<T>, PassError>>()?;
        work(ssa, root, &done, outs)
    }

    /// `root` 内部的 op，先序；`skip` 里的 op 本身算在内，它们内部的不算
    pub(super) fn ops_within(ssa: &StaticSingleAssignment<'_>, root: OpId, skip: &[OpId]) -> Vec<OpId> {
        let mut out = Vec::new();
        let mut stack: Vec<OpId> = Vec::new();
        let push_children = |stack: &mut Vec<OpId>, o: OpId| {
            let mut kids = Vec::new();
            for &r in ssa.op(o).regions() {
                for &b in ssa.region(r).blocks() {
                    kids.extend(ssa.block(b).ops());
                }
            }
            stack.extend(kids.into_iter().rev());
        };
        push_children(&mut stack, root);
        while let Some(o) = stack.pop() {
            out.push(o);
            if !skip.contains(&o) {
                push_children(&mut stack, o);
            }
        }
        out
    }
}

impl<'a> crate::consts::IrBuild<'a> for Build<'_, 'a> {
    fn ir(&self) -> &StaticSingleAssignment<'_> {
        self.ssa
    }

    fn new_value<T: Op>(&mut self, t: &T, at: At) -> ValueId {
        self.value(t, at)
    }
}

/// 直接改 SSA 的结构性转换（拆块、挪 region、换终结符）用的小工具：按 op 结构体新建 op，登记的 op 编号由名字查出
pub(in crate::passes) struct Build<'s, 'a> {
    pub(in crate::passes) ssa: &'s mut StaticSingleAssignment<'a>,
    dialects: &'s Dialects,
    /// 同 [`Rewriter::keep_old_casts`]
    old_casts: &'s [OpId],
}

impl<'s, 'a> Build<'s, 'a> {
    pub(in crate::passes) fn new(ssa: &'s mut StaticSingleAssignment<'a>, dialects: &'s Dialects) -> Self {
        Self { ssa, dialects, old_casts: &[] }
    }

    /// `old`（升序）是转换开始前就有的转换，物化时不复用（同 MLIR：转换驱动只复用自己物化的）
    pub(super) fn keep_old_casts(mut self, old: &'s [OpId]) -> Self {
        self.old_casts = old;
        self
    }

    /// 在 `at` 处新建 op `t`（region 是新建的空 region）
    pub(in crate::passes) fn op<T: Op>(&mut self, t: &T, at: At) -> OpId {
        self.dialects.create_op(self.ssa, t, at)
    }

    /// 同 [`Build::op`]，另把 `extra` 写进 props（同名的替换）：用于按名字给出的固有属性
    pub(super) fn op_with_props<T: Op>(&mut self, t: &T, extra: Vec<(Sym, Attr)>, at: At) -> OpId {
        let name = alloc::format!("{}.{}", T::DIALECT, T::NAME);
        let mut st = t.state(self.ssa.ctx());
        let ctx = self.ssa.ctx();
        for a in extra {
            // 固有属性按槽位放（同名的替换）；不是这个 op 的 property 的当可丢弃属性
            match mlircontext::Slot::prop_index(T::SLOTS, T::SEGMENTS, ctx.sym_str(a.0)) {
                Some(k) => st.props[k] = Some(a.1.as_ref().map_or(mlircontext::Attr::UNIT, |v| v)),
                None => st.push_attr(a.0, a.1),
            }
        }
        self.dialects.create_state(self.ssa, name, st, at)
    }

    /// 同上，返回第一个结果
    pub(in crate::passes) fn value<T: Op>(&mut self, t: &T, at: At) -> ValueId {
        let op = self.op(t, at);
        self.ssa.op(op).results()[0]
    }

    /// 值的类型（'static 副本）
    pub(super) fn ty(&self, v: ValueId) -> Ty {
        self.ssa.value(v).ty().clone()
    }

    /// 块 `b` 在它所在 region 里的位置
    pub(super) fn index_of(&self, b: BlockId) -> usize {
        assert!(self.ssa.block(b).parent().is_some(), "块在 region 里");
        self.ssa.block(b).index()
    }

    /// 把 region 的块依次挪到块 `before` 之前，返回挪过去的块
    pub(super) fn move_region_before(&mut self, region: mlircontext::RegionId, before: BlockId) -> Vec<BlockId> {
        let blocks = self.ssa.region(region).blocks().to_vec();
        let r = self.ssa.block(before).parent().expect("块在 region 里");
        for &b in &blocks {
            let i = self.index_of(before);
            self.ssa.block_mut(b).move_to(r, i);
        }
        blocks
    }

    /// `v` 当作 `to` 类型用：类型相同原样返回；`v` 是从 `to` 类型转来的，取转换前的值；已有就复用，否则紧跟
    /// `v` 的定义插转换（见 [`cast_site`]；`at` 只用于还没定义的占位值）
    pub(super) fn cast_to(&mut self, v: ValueId, to: Ty, at: At) -> ValueId {
        if self.ssa.value(v).ty() == to {
            return v;
        }
        if let Some(d) = self.ssa.value(v).defining_op()
            && let Some(c) = self.ssa.op(d).get::<UnrealizedConversionCast>()
            && let [input] = c.inputs[..]
            && self.ssa.value(input).ty() == to
        {
            return input;
        }
        let at = match cast_site(self.ssa, v, to, at, self.old_casts) {
            Ok(c) => return c,
            Err(at) => at,
        };
        self.value(&UnrealizedConversionCast { inputs: alloc::vec![v], outputs: alloc::vec![to], ..Default::default() }, at)
    }

    /// 块参数 `a` 原地改成类型 `to`；已有的使用者经块开头的转换拿回原类型
    pub(super) fn retype_arg(&mut self, a: ValueId, to: Ty) {
        let old = self.ty(a);
        if old == to {
            return;
        }
        let blk = match self.ssa.value(a).def() {
            mlircontext::Def::Arg(b, _) => b,
            _ => return,
        };
        let h_ty = to;
        self.ssa.value_mut(a).set_ty(h_ty);
        if !self.ssa.value(a).has_uses() {
            return;
        }
        let c = self.op(&UnrealizedConversionCast { inputs: alloc::vec![a], outputs: alloc::vec![old], ..Default::default() }, At::Start(blk));
        let back = self.ssa.op(c).results()[0];
        self.ssa.value_mut(a).replace_uses_if(back, |u| u.op != c);
    }

    /// 从 `op` 起拆出后半个块（`op` 在新块开头）；`op` 的结果改成新块的参数
    pub(super) fn split_at(&mut self, op: OpId) -> BlockId {
        let cont = self.ssa.op_mut(op).split_block();
        for r in self.ssa.op(op).results().to_vec() {
            let ty = self.ssa.value(r).ty();
            let a = self.ssa.block_mut(cont).add_arg(ty, None);
            self.ssa.value_mut(r).replace_all_uses(a);
        }
        cont
    }
}
