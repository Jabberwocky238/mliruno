//! GPUToLLVMConversion.cpp: the host side of the gpu dialect as calls of the `mgpu*` runtime
//! functions (streams, events, memory, cuSPARSE and cuSPARSELt), and `gpu.launch_func` of
//! operands lowered to llvm

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{builtin, gpu, llvm, r#async, Attribute, Dim, Shaped, ShapedKind, Type};

use crate::patterns;
use crate::MemrefLayout;
use crate::prelude::*;
use crate::{ConversionRewriter, FuncToLlvm, LlvmGep as Gep, LlvmOptions, MemrefToLlvm, OpId, TypeConverter, ValueId};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

#[derive(Debug, Clone, Copy)]
pub struct GpuRuntimeOptions {
    pub llvm: LlvmOptions,
    /// `use-bare-pointers-for-kernels`
    pub kernel_bare_ptr: bool,
    /// `intersperse-sizes-for-kernels`
    pub kernel_intersperse_size: bool,
}

pub struct GpuRuntimeCalls;

const STREAM_CREATE: &str = "mgpuStreamCreate";

fn ptr<'a>() -> Type<'a> {
    LlvmType::ptr()
}

/// `llvmIntPtrType`: an integer of the width of a pointer in address space 0
fn intptr<'a>() -> Type<'a> {
    Type::int(64)
}

fn i32t<'a>() -> Type<'a> {
    Type::int(32)
}

fn int_attr<'a>(v: i64, ty: Type<'a>) -> Attribute<'a> {
    Attribute::Int { lit: alloc::format!("{v}").into(), ty: Some(ty) }
}

fn is_token(t: &Type<'_>) -> bool {
    matches!(t, Type::Extended(e) if e.name == "gpu.async.token")
}

/// The word of an enum attribute (`#gpu<mat_transpose_mode TRANSPOSE>`: `TRANSPOSE`)
fn enum_word(a: &Attribute<'_>) -> String {
    let s = alloc::format!("{a}");
    let s = s.trim_end_matches('>');
    String::from(s.rsplit(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next().unwrap_or(""))
}

/// `cusparseOperation_t` of a `mat_transpose_mode`
fn mode(a: &Option<Attribute<'_>>) -> i64 {
    match a.as_ref().map(enum_word).as_deref() {
        Some("TRANSPOSE") => 1,
        Some("CONJUGATE_TRANSPOSE") => 2,
        _ => 0,
    }
}

/// `getCuSparseIndexTypeFrom`: `cusparseIndexType_t`
fn index_type(t: &Type<'_>) -> i64 {
    match t.int_width() {
        Some((16, _)) => 1,
        Some((32, _)) => 2,
        _ => 3,
    }
}

/// `getCuSparseLtDataTypeFrom`
fn lt_data_type(t: &Type<'_>) -> Option<i64> {
    match t {
        Type::Float(mlirformat::FloatKind::F16) => Some(0),
        t if t.int_width().is_some_and(|(w, _)| w == 32) => Some(1),
        _ => None,
    }
}

/// `getCuSparseDataTypeFrom`: `cudaDataType_t`
fn data_type(t: &Type<'_>) -> Option<i64> {
    use mlirformat::FloatKind as F;
    if let Type::Complex(e) = t {
        return match (&**e, e.int_width().map(|(w, _)| w)) {
            (Type::Float(F::BF16), _) => Some(15),
            (Type::Float(F::F16), _) => Some(6),
            (Type::Float(F::F32), _) => Some(4),
            (Type::Float(F::F64), _) => Some(5),
            (_, Some(8)) => Some(7),
            (_, Some(16)) => Some(21),
            (_, Some(32)) => Some(11),
            _ => None,
        };
    }
    match (t, t.int_width().map(|(w, _)| w)) {
        (Type::Float(F::BF16), _) => Some(14),
        (Type::Float(F::F16), _) => Some(2),
        (Type::Float(F::F32), _) => Some(0),
        (Type::Float(F::F64), _) => Some(1),
        (_, Some(8)) => Some(3),
        (_, Some(16)) => Some(20),
        (_, Some(32)) => Some(10),
        _ => None,
    }
}

fn memref<'a>(t: &Type<'a>) -> Option<Shaped<'a>> {
    match t {
        Type::Shaped(s) if s.kind == ShapedKind::MemRef => Some((**s).clone()),
        _ => None,
    }
}

fn parent_module(cr: &Cr<'_, '_, '_>, op: OpId) -> Option<OpId> {
    let b = &*cr.rw.body;
    let mut at = b.parent_op(op);
    while let Some(o) = at {
        if b[o].is::<builtin::ModuleOp>() {
            return Some(o);
        }
        at = b.parent_op(o);
    }
    None
}

/// The converted operand of `op` its original operand `v` is
fn adapted(cr: &Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], v: ValueId) -> Option<ValueId> {
    let i = cr.rw.body[op].operands().iter().position(|o| *o == v)?;
    operands.get(i)?.first().copied()
}

fn all_adapted(cr: &Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], vs: &[ValueId]) -> Option<Vec<ValueId>> {
    vs.iter().map(|v| adapted(cr, op, operands, *v)).collect()
}

/// `areAllLLVMTypes`
fn all_llvm(cr: &Cr<'_, '_, '_>, operands: &[Vec<ValueId>]) -> bool {
    operands.iter().flatten().all(|v| LlvmType::compatible(&cr.ty(*v)))
}

/// `isAsyncWithOneDependency`
fn async_one(deps: &[ValueId], token: &[Type<'_>]) -> bool {
    deps.len() == 1 && !token.is_empty()
}

/// `FunctionCallBuilder::create`: a call of the runtime function `name`, declared at the end of
/// the module if it is not there; its result
fn call<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, name: &str, ret: Option<Type<'a>>, params: Vec<Type<'a>>, args: &[ValueId]) -> Option<Option<ValueId>> {
    let module = parent_module(cr, op)?;
    let fty: Type<'a> = LlvmType::Func { ret: ret.clone().unwrap_or_else(LlvmType::void).into(), params, vararg: false }.into();
    let ret = match cr.rw.body.find_symbol(module, name) {
        Some(f) => match cr.rw.body[f].typed::<llvm::LLVMFuncOp>().map(|f| f.function_type.clone()) {
            Some(Attribute::Type(t)) => match LlvmType::try_from(&t) {
                Ok(LlvmType::Func { ret, .. }) => (*ret != LlvmType::void()).then_some(*ret),
                _ => return None,
            },
            _ => return None,
        },
        None => {
            let saved = cr.rw.ip;
            let block = cr.rw.body.top_block(module);
            cr.rw.set_end(block);
            let loc = cr.rw.body[op].loc().clone();
            let body = cr.rw.new_region();
            let f = cr.rw.emit(crate::func_op(name, fty, body));
            cr.rw.body[f].set_loc(loc);
            cr.rw.ip = saved;
            if module == cr.rw.body.root {
                cr.rw.body.declared(f);
            }
            ret
        }
    };
    let results: Vec<Type<'a>> = ret.into_iter().collect();
    let c = cr.llvm_call(name, args, &results);
    Some(cr.rw.body[c].results.first().copied())
}

/// A call of a runtime function of no result
fn call0<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, name: &str, params: Vec<Type<'a>>, args: &[ValueId]) -> Option<()> {
    call(cr, op, name, None, params, args).map(|_| ())
}

/// A call of a runtime function of a result of type `ret`
fn call1<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, name: &str, ret: Type<'a>, params: Vec<Type<'a>>, args: &[ValueId]) -> Option<ValueId> {
    call(cr, op, name, Some(ret), params, args)?
}

/// `isDefinedByCallTo`
fn defined_by_call_to(cr: &Cr<'_, '_, '_>, v: ValueId, name: &str) -> bool {
    let b = &*cr.rw.body;
    let Some(d) = b.def_op(v) else { return false };
    matches!(b[d].typed::<llvm::CallOp>().and_then(|c| c.callee.clone()), Some(Attribute::SymbolRef(p)) if p.len() == 1 && &*p[0] == name)
}

fn i32_value<'a>(cr: &mut Cr<'_, 'a, '_>, v: i64) -> ValueId {
    cr.llvm_constant(int_attr(v, i32t()), i32t())
}

fn index_value<'a>(cr: &mut Cr<'_, 'a, '_>, o: GpuRuntimeOptions, v: i64) -> ValueId {
    MemrefToLlvm::const_index(cr, o.llvm, v)
}

/// `MemRefDescriptor::allocatedPtr`
fn allocated<'a>(cr: &mut Cr<'_, 'a, '_>, desc: ValueId) -> ValueId {
    cr.extract(desc, &[0])
}

/// The element type of the memref `v`
fn elem_of<'a>(cr: &Cr<'_, 'a, '_>, v: ValueId) -> Option<Type<'a>> {
    memref(&cr.ty(v)).map(|s| (*s.elem).clone())
}

/// `isConvertibleAndHasIdentityMaps`
fn convertible_identity(cr: &Cr<'_, '_, '_>, o: GpuRuntimeOptions, s: &Shaped<'_>) -> bool {
    let Some(tc) = cr.type_converter() else { return false };
    s.identity_layout() && tc.convert(&Type::Shaped(alloc::boxed::Box::new(s.clone()))).is_some() && o.llvm.address_space(s).is_some()
}

/// `getNumElements`
fn num_elements<'a>(cr: &mut Cr<'_, 'a, '_>, o: GpuRuntimeOptions, s: &Shaped<'a>, desc: ValueId) -> ValueId {
    let dims = s.dims().unwrap_or_default();
    if dims.iter().all(|d| *d != Dim::DYNAMIC) {
        return index_value(cr, o, dims.iter().product());
    }
    let mut n = cr.extract(desc, &[3, 0]);
    for i in 1..dims.len() {
        let size = cr.extract(desc, &[3, i as i64]);
        let ty = cr.ty(n);
        n = cr.emit(llvm::MulOp { lhs: n, rhs: size, res: ty, ..Default::default() });
    }
    n
}

/// `bitAndAddrspaceCast`: `p` in address space 0
fn generic_ptr<'a>(cr: &mut Cr<'_, 'a, '_>, p: ValueId) -> ValueId {
    match LlvmType::try_from(&cr.ty(p)) {
        Ok(LlvmType::Ptr(0)) | Err(_) => p,
        Ok(_) => cr.emit(llvm::AddrSpaceCastOp { arg: p, arg_ty: cr.ty(p), res: ptr(), ..Default::default() }),
    }
}

/// `getSizeInBytes`
fn size_in_bytes<'a>(cr: &mut Cr<'_, 'a, '_>, o: GpuRuntimeOptions, elem: Type<'a>) -> ValueId {
    let null = cr.emit(llvm::ZeroOp { res: ptr(), ..Default::default() });
    let g = MemrefToLlvm::gep(cr, ptr(), elem, null, &[Gep::C(1)], 0);
    cr.emit(llvm::PtrToIntOp { arg: g, arg_ty: ptr(), res: o.llvm.index(), ..Default::default() })
}

/// `alloca` of `n` elements of type `elem`, aligned to 16
fn alloca16<'a>(cr: &mut Cr<'_, 'a, '_>, o: GpuRuntimeOptions, elem: Type<'a>, n: i64) -> ValueId {
    let size = index_value(cr, o, n);
    MemrefToLlvm::alloca(cr, ptr(), elem, size, 16)
}

fn bitcast_ptr<'a>(cr: &mut Cr<'_, 'a, '_>, p: ValueId) -> ValueId {
    cr.emit(llvm::BitcastOp { arg: p, arg_ty: ptr(), res: ptr(), ..Default::default() })
}

/// `p + i` of pointers
fn ptr_at<'a>(cr: &mut Cr<'_, 'a, '_>, o: GpuRuntimeOptions, p: ValueId, i: i64) -> ValueId {
    let idx = index_value(cr, o, i);
    MemrefToLlvm::gep(cr, ptr(), ptr(), p, &[Gep::V(idx)], 0)
}

fn load_i64<'a>(cr: &mut Cr<'_, 'a, '_>, p: ValueId) -> ValueId {
    MemrefToLlvm::load(cr, Type::int(64), p)
}

/// `is2To4Sparsity`: whether the sparse matrix `v` is made by `gpu.create_2to4_spmat`
fn two_to_four(cr: &Cr<'_, '_, '_>, v: ValueId) -> Option<bool> {
    let b = &*cr.rw.body;
    let d = &b[b.def_op(v)?];
    if d.is::<gpu::Create2To4SpMatOp>() {
        return Some(true);
    }
    (d.is::<gpu::CreateCooOp>() || d.is::<gpu::CreateCooAoSOp>() || d.is::<gpu::CreateCsrOp>() || d.is::<gpu::CreateCscOp>() || d.is::<gpu::CreateBsrOp>()).then_some(false)
}

/// `isSpMMCusparseLtOp`: whether a `gpu.spmm` of a 2:4 sparse matrix uses the dense tensor `v`
fn spmm_cusparse_lt(cr: &Cr<'_, '_, '_>, v: ValueId) -> bool {
    let b = &*cr.rw.body;
    b[v].uses.iter().any(|u| b[u.op].typed::<gpu::SpMMOp>().is_some_and(|s| two_to_four(cr, s.spmat_a) == Some(true)))
}

/// `get2To4PruneFlag`
fn prune_flag(cr: &Cr<'_, '_, '_>, v: ValueId) -> i64 {
    let b = &*cr.rw.body;
    let flag = b.def_op(v).and_then(|d| b[d].typed::<gpu::Create2To4SpMatOp>()).and_then(|c| c.prune_flag.clone());
    match flag.as_ref().map(enum_word).as_deref() {
        Some("NONE") => 0,
        Some("PRUNE_ONLY") => 1,
        _ => 2,
    }
}

fn compute_type(a: &Attribute<'_>) -> Option<Type<'static>> {
    match a {
        Attribute::Type(t) => Some(t.clone().owned()),
        _ => None,
    }
}

/// The values the events of `deps` are, an event recorded after each stream of them was made
fn events_of<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, deps: &[(ValueId, ValueId)]) -> Option<Vec<ValueId>> {
    let saved = cr.rw.ip;
    let mut events = Vec::new();
    for &(orig, conv) in deps {
        if !defined_by_call_to(cr, conv, STREAM_CREATE) {
            events.push(conv);
            continue;
        }
        let def = cr.rw.body.def_op(orig)?;
        cr.rw.set_after(def);
        let event = call1(cr, op, "mgpuEventCreate", ptr(), vec![], &[])?;
        call0(cr, op, "mgpuEventRecord", vec![ptr(), ptr()], &[event, conv])?;
        events.push(event);
    }
    cr.rw.ip = saved;
    Some(events)
}

#[patterns(converter, options = GpuRuntimeOptions)]
impl GpuRuntimeCalls {
    #[convert(gpu::HostRegisterOp)]
    fn host_register<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, r: gpu::HostRegisterOp<'a>) -> bool {
        Self::host_register_impl(cr, op, operands, o, r.value, "mgpuMemHostRegisterMemRef").is_some()
    }

    #[convert(gpu::HostUnregisterOp)]
    fn host_unregister<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, r: gpu::HostUnregisterOp<'a>) -> bool {
        Self::host_register_impl(cr, op, operands, o, r.value, "mgpuMemHostUnregisterMemRef").is_some()
    }

    #[convert(gpu::AllocOp)]
    fn alloc<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, a: gpu::AllocOp<'a>) -> bool {
        Self::alloc_impl(cr, op, operands, o, a).is_some()
    }

    #[convert(gpu::DeallocOp)]
    fn dealloc<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, d: gpu::DeallocOp<'a>) -> bool {
        Self::dealloc_impl(cr, op, operands, d).is_some()
    }

    /// `ConvertAsyncYieldToGpuRuntimeCallPattern`: of a higher benefit than the structural
    /// rewrite of `async.yield`, which would not record an event on the stream
    #[convert(r#async::YieldOp, benefit = 2)]
    fn async_yield<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, y: r#async::YieldOp<'a>) -> bool {
        Self::async_yield_impl(cr, op, operands, y).is_some()
    }

    #[convert(gpu::WaitOp)]
    fn wait<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, w: gpu::WaitOp<'a>) -> bool {
        if w.async_token.is_empty() { Self::wait_impl(cr, op, operands).is_some() } else { Self::wait_async_impl(cr, op, operands, w).is_some() }
    }

    #[convert(gpu::LaunchFunc)]
    fn launch_func<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, l: gpu::LaunchFunc<'a>) -> bool {
        Self::launch_impl(cr, op, operands, o, l).is_some()
    }

    #[convert(gpu::MemcpyOp)]
    fn memcpy<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, m: gpu::MemcpyOp<'a>) -> bool {
        Self::memcpy_impl(cr, op, operands, o, m).is_some()
    }

    #[convert(gpu::MemsetOp)]
    fn memset<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, m: gpu::MemsetOp<'a>) -> bool {
        Self::memset_impl(cr, op, operands, o, m).is_some()
    }

    #[convert(gpu::SetDefaultDeviceOp)]
    fn set_default_device<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, s: gpu::SetDefaultDeviceOp<'a>) -> bool {
        let Some(dev) = adapted(cr, op, operands, s.dev_index) else { return false };
        if call0(cr, op, "mgpuSetDefaultDevice", vec![i32t()], &[dev]).is_none() {
            return false;
        }
        cr.erase(op);
        true
    }

    #[convert(gpu::CreateDnTensorOp)]
    fn create_dn_tensor<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, c: gpu::CreateDnTensorOp<'a>) -> bool {
        Self::create_dn_tensor_impl(cr, op, operands, o, c).is_some()
    }

    #[convert(gpu::DestroyDnTensorOp)]
    fn destroy_dn_tensor<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, d: gpu::DestroyDnTensorOp<'a>) -> bool {
        Self::destroy_dn_tensor_impl(cr, op, operands, d).is_some()
    }

    #[convert(gpu::CreateCooOp)]
    fn create_coo<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, c: gpu::CreateCooOp<'a>) -> bool {
        let sizes = [c.rows, c.cols, c.nnz];
        Self::create_sparse(cr, op, operands, &c.async_dependencies, &c.async_token, "mgpuCreateCoo", &sizes, &[c.row_idxs, c.col_idxs, c.values], &[c.col_idxs], c.values).is_some()
    }

    #[convert(gpu::CreateCooAoSOp)]
    fn create_coo_aos<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, c: gpu::CreateCooAoSOp<'a>) -> bool {
        let sizes = [c.rows, c.cols, c.nnz];
        Self::create_sparse(cr, op, operands, &c.async_dependencies, &c.async_token, "mgpuCreateCooAoS", &sizes, &[c.idxs, c.values], &[c.idxs], c.values).is_some()
    }

    #[convert(gpu::CreateCsrOp)]
    fn create_csr<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, c: gpu::CreateCsrOp<'a>) -> bool {
        let sizes = [c.rows, c.cols, c.nnz];
        Self::create_sparse(cr, op, operands, &c.async_dependencies, &c.async_token, "mgpuCreateCsr", &sizes, &[c.row_pos, c.col_idxs, c.values], &[c.row_pos, c.col_idxs], c.values).is_some()
    }

    #[convert(gpu::CreateCscOp)]
    fn create_csc<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, c: gpu::CreateCscOp<'a>) -> bool {
        let sizes = [c.rows, c.cols, c.nnz];
        Self::create_sparse(cr, op, operands, &c.async_dependencies, &c.async_token, "mgpuCreateCsc", &sizes, &[c.col_pos, c.row_idxs, c.values], &[c.col_pos, c.row_idxs], c.values).is_some()
    }

    #[convert(gpu::CreateBsrOp)]
    fn create_bsr<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, c: gpu::CreateBsrOp<'a>) -> bool {
        let sizes = [c.brows, c.bcols, c.bnnz, c.r_block_size, c.c_block_size];
        Self::create_sparse(cr, op, operands, &c.async_dependencies, &c.async_token, "mgpuCreateBsr", &sizes, &[c.b_row_pos, c.b_col_idxs, c.values], &[c.b_row_pos, c.b_col_idxs], c.values).is_some()
    }

    #[convert(gpu::Create2To4SpMatOp)]
    fn create_2to4_spmat<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, c: gpu::Create2To4SpMatOp<'a>) -> bool {
        Self::create_2to4_impl(cr, op, operands, o, c).is_some()
    }

    #[convert(gpu::DestroySpMatOp)]
    fn destroy_sp_mat<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, d: gpu::DestroySpMatOp<'a>) -> bool {
        Self::destroy_sp_mat_impl(cr, op, operands, d).is_some()
    }

    #[convert(gpu::SpMVBufferSizeOp)]
    fn spmv_buffer_size<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, s: gpu::SpMVBufferSizeOp<'a>) -> bool {
        Self::spmv_buffer_size_impl(cr, op, operands, s).is_some()
    }

    #[convert(gpu::SpMVOp)]
    fn spmv<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, s: gpu::SpMVOp<'a>) -> bool {
        Self::spmv_impl(cr, op, operands, s).is_some()
    }

    #[convert(gpu::SpMMBufferSizeOp)]
    fn spmm_buffer_size<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, s: gpu::SpMMBufferSizeOp<'a>) -> bool {
        Self::spmm_buffer_size_impl(cr, op, operands, o, s).is_some()
    }

    #[convert(gpu::SDDMMBufferSizeOp)]
    fn sddmm_buffer_size<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, s: gpu::SDDMMBufferSizeOp<'a>) -> bool {
        Self::sddmm_buffer_size_impl(cr, op, operands, s).is_some()
    }

    #[convert(gpu::SpMMOp)]
    fn spmm<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, s: gpu::SpMMOp<'a>) -> bool {
        Self::spmm_impl(cr, op, operands, s).is_some()
    }

    #[convert(gpu::SDDMMOp)]
    fn sddmm<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, s: gpu::SDDMMOp<'a>) -> bool {
        Self::sddmm_impl(cr, op, operands, s).is_some()
    }

    #[convert(gpu::SpGEMMCreateDescrOp)]
    fn spgemm_create_descr<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, s: gpu::SpGEMMCreateDescrOp<'a>) -> bool {
        Self::spgemm_create_descr_impl(cr, op, operands, s).is_some()
    }

    #[convert(gpu::SpGEMMDestroyDescrOp)]
    fn spgemm_destroy_descr<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, s: gpu::SpGEMMDestroyDescrOp<'a>) -> bool {
        Self::spgemm_destroy_descr_impl(cr, op, operands, s).is_some()
    }

    #[convert(gpu::SpGEMMWorkEstimationOrComputeOp)]
    fn spgemm_work_estimation_or_compute<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, s: gpu::SpGEMMWorkEstimationOrComputeOp<'a>) -> bool {
        Self::spgemm_compute_impl(cr, op, operands, s).is_some()
    }

    #[convert(gpu::SpGEMMCopyOp)]
    fn spgemm_copy<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, s: gpu::SpGEMMCopyOp<'a>) -> bool {
        Self::spgemm_copy_impl(cr, op, operands, s).is_some()
    }

    #[convert(gpu::SpMatGetSizeOp)]
    fn spmat_get_size<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, s: gpu::SpMatGetSizeOp<'a>) -> bool {
        Self::spmat_get_size_impl(cr, op, operands, o, s).is_some()
    }

    #[convert(gpu::SetCsrPointersOp)]
    fn set_csr_pointers<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GpuRuntimeOptions, s: gpu::SetCsrPointersOp<'a>) -> bool {
        Self::set_csr_pointers_impl(cr, op, operands, s).is_some()
    }
}

impl GpuRuntimeCalls {
    /// `addOpaquePointerConversion` of the async token and the sparse handles
    pub fn types(tc: &mut TypeConverter<'_>) {
        tc.conversion(|t| match t {
            Type::Extended(e) if matches!(&*e.name, "gpu.async.token" | "gpu.sparse.dntensor_handle" | "gpu.sparse.spmat_handle" | "gpu.sparse.spgemmop_handle") => Some(Some(vec![LlvmType::ptr()])),
            _ => None,
        });
    }

    /// The stream of the one async dependency of an op of `operands`, or `None` when it is not
    /// an async op of one dependency or its operands are not of llvm types
    fn stream(cr: &Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], deps: &[ValueId], token: &[Type<'_>]) -> Option<ValueId> {
        if !all_llvm(cr, operands) || !async_one(deps, token) {
            return None;
        }
        adapted(cr, op, operands, deps[0])
    }

    fn host_register_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, value: ValueId, name: &str) -> Option<()> {
        if !all_llvm(cr, operands) {
            return None;
        }
        let s = memref(&cr.ty(value))?;
        let elem = cr.type_converter()?.convert(&s.elem)?;
        let size = size_in_bytes(cr, o, elem);
        let mut args = FuncToLlvm::promote_values(cr, &[value], operands, false)?;
        args.push(size);
        call0(cr, op, name, vec![intptr(), ptr(), intptr()], &args)?;
        cr.erase(op);
        Some(())
    }

    fn alloc_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, a: gpu::AllocOp<'a>) -> Option<()> {
        let s = memref(&a.memref)?;
        if !all_llvm(cr, operands) || !convertible_identity(cr, o, &s) {
            return None;
        }
        if (a.host_shared && !a.async_token.is_empty()) || a.async_dependencies.len() > 1 {
            return None;
        }
        let dynamic = all_adapted(cr, op, operands, &a.dynamic_sizes)?;
        let (sizes, strides, bytes) = MemrefToLlvm::desc_sizes(cr, o.llvm, &s, &dynamic, true)?;
        let null = cr.emit(llvm::ZeroOp { res: ptr(), ..Default::default() });
        let stream = match a.async_dependencies.first() {
            Some(d) => adapted(cr, op, operands, *d)?,
            None => null,
        };
        let shared = cr.llvm_constant(int_attr(i64::from(a.host_shared), Type::int(8)), Type::int(8));
        let mut p = call1(cr, op, "mgpuMemAlloc", ptr(), vec![intptr(), ptr(), Type::int(8)], &[bytes, stream, shared])?;
        let space = o.llvm.address_space(&s)?;
        if space != 0 {
            p = cr.emit(llvm::AddrSpaceCastOp { arg: p, arg_ty: ptr(), res: LlvmType::Ptr(space).into(), ..Default::default() });
        }
        let desc = MemrefToLlvm::create_desc(cr, o.llvm, &s, p, p, &sizes, &strides)?;
        if a.async_token.is_empty() {
            cr.replace(op, vec![vec![desc]]);
        } else {
            cr.replace(op, vec![vec![desc], vec![stream]]);
        }
        Some(())
    }

    fn dealloc_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], d: gpu::DeallocOp<'a>) -> Option<()> {
        if !all_llvm(cr, operands) || d.async_dependencies.len() > 1 {
            return None;
        }
        let desc = adapted(cr, op, operands, d.memref)?;
        let p = allocated(cr, desc);
        let null = cr.emit(llvm::ZeroOp { res: ptr(), ..Default::default() });
        let stream = match d.async_dependencies.first() {
            Some(t) => adapted(cr, op, operands, *t)?,
            None => null,
        };
        call0(cr, op, "mgpuMemFree", vec![ptr(), ptr()], &[p, stream])?;
        if d.async_token.is_empty() {
            cr.erase(op);
        } else {
            cr.replace(op, vec![vec![stream]]);
        }
        Some(())
    }

    fn async_yield_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], y: r#async::YieldOp<'a>) -> Option<()> {
        if !y.operands.iter().any(|v| is_token(&cr.ty(*v))) {
            return None;
        }
        let mut new: Vec<ValueId> = operands.iter().map(|v| v.first().copied()).collect::<Option<_>>()?;
        let mut streams: Vec<ValueId> = Vec::new();
        for (i, v) in y.operands.iter().enumerate() {
            if !is_token(&cr.ty(*v)) {
                continue;
            }
            let stream = new[i];
            let event = call1(cr, op, "mgpuEventCreate", ptr(), vec![], &[])?;
            call0(cr, op, "mgpuEventRecord", vec![ptr(), ptr()], &[event, stream])?;
            new[i] = event;
            if !streams.contains(&stream) {
                streams.push(stream);
            }
        }
        for s in streams {
            call0(cr, op, "mgpuStreamDestroy", vec![ptr()], &[s])?;
        }
        let tys = cr.rw.body.types(&new);
        cr.replace_by(op, r#async::YieldOp { operands: new, operands_ty: tys, ..y });
        Some(())
    }

    fn wait_impl(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> Option<()> {
        for v in operands.iter().flatten().copied().collect::<Vec<_>>() {
            let (sync, destroy) = if defined_by_call_to(cr, v, STREAM_CREATE) { ("mgpuStreamSynchronize", "mgpuStreamDestroy") } else { ("mgpuEventSynchronize", "mgpuEventDestroy") };
            call0(cr, op, sync, vec![ptr()], &[v])?;
            call0(cr, op, destroy, vec![ptr()], &[v])?;
        }
        cr.erase(op);
        Some(())
    }

    fn wait_async_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: gpu::WaitOp<'a>) -> Option<()> {
        let pairs: Vec<(ValueId, ValueId)> = w.async_dependencies.iter().zip(operands).map(|(d, v)| v.first().map(|c| (*d, *c))).collect::<Option<_>>()?;
        let events = events_of(cr, op, &pairs)?;
        let stream = call1(cr, op, STREAM_CREATE, ptr(), vec![], &[])?;
        for e in &events {
            call0(cr, op, "mgpuStreamWaitEvent", vec![ptr(), ptr()], &[stream, *e])?;
        }
        for e in &events {
            call0(cr, op, "mgpuEventDestroy", vec![ptr()], &[*e])?;
        }
        cr.replace(op, vec![vec![stream]]);
        Some(())
    }

    /// `LegalizeLaunchFuncOpPattern`
    fn launch_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, l: gpu::LaunchFunc<'a>) -> Option<()> {
        if !all_llvm(cr, operands) || (l.async_token.is_empty() && !l.async_dependencies.is_empty()) {
            return None;
        }
        let deps = all_adapted(cr, op, operands, &l.async_dependencies)?;
        let mut stream = None;
        if let Some(&first) = deps.first() {
            stream = Some(first);
            if deps.len() > 1 {
                let pairs: Vec<(ValueId, ValueId)> = l.async_dependencies[1..].iter().copied().zip(deps[1..].iter().copied()).collect();
                let events = events_of(cr, op, &pairs)?;
                for e in &events {
                    call0(cr, op, "mgpuStreamWaitEvent", vec![ptr(), ptr()], &[first, *e])?;
                }
                for e in &events {
                    call0(cr, op, "mgpuEventDestroy", vec![ptr()], &[*e])?;
                }
            }
        } else if !l.async_token.is_empty() {
            stream = Some(call1(cr, op, STREAM_CREATE, ptr(), vec![], &[])?);
        }
        let bare = o.kernel_bare_ptr || o.llvm.bare_ptr;
        if bare && l.kernel_operands.iter().any(|v| memref(&cr.ty(*v)).is_some_and(|s| s.shape.is_none())) {
            return None;
        }
        let n = cr.rw.body[op].operands().len();
        let first_kernel = n - l.async_object.len() - l.kernel_operands.len();
        let kernel_operands = &operands[first_kernel..first_kernel + l.kernel_operands.len()];
        let mut args = FuncToLlvm::promote_values(cr, &l.kernel_operands, kernel_operands, bare)?;
        if o.kernel_intersperse_size {
            if args.len() != l.kernel_operands.len() {
                return None;
            }
            let mut with_sizes = Vec::new();
            for (arg, orig) in args.iter().zip(&l.kernel_operands) {
                let s = memref(&cr.ty(*orig))?;
                let dims = s.dims()?;
                if dims.contains(&Dim::DYNAMIC) || !matches!(&*s.elem, Type::Integer { .. } | Type::Float(_)) {
                    return None;
                }
                let bits = s.elem.bit_width()?;
                if bits % 8 != 0 {
                    return None;
                }
                let size = (bits / 8) as i64 * dims.iter().product::<i64>();
                let size = index_value(cr, o, size);
                with_sizes.push(*arg);
                with_sizes.push(size);
            }
            args = with_sizes;
        }
        let has_token = !l.async_token.is_empty();
        let one = |cr: &Cr<'_, 'a, '_>, v: ValueId| adapted(cr, op, operands, v);
        let all = |cr: &Cr<'_, 'a, '_>, vs: &[ValueId]| all_adapted(cr, op, operands, vs);
        let grid = [one(cr, l.grid_size_x)?, one(cr, l.grid_size_y)?, one(cr, l.grid_size_z)?];
        let block = [one(cr, l.block_size_x)?, one(cr, l.block_size_y)?, one(cr, l.block_size_z)?];
        let cluster = [all(cr, &l.cluster_size_x)?, all(cr, &l.cluster_size_y)?, all(cr, &l.cluster_size_z)?];
        let shmem = all(cr, &l.dynamic_shared_memory_size)?;
        let b = &*cr.rw.body;
        let new = gpu::LaunchFunc {
            async_dependencies: Vec::new(),
            grid_size_x: grid[0],
            grid_size_y: grid[1],
            grid_size_z: grid[2],
            block_size_x: block[0],
            block_size_y: block[1],
            block_size_z: block[2],
            cluster_size_x_ty: b.types(&cluster[0]),
            cluster_size_y_ty: b.types(&cluster[1]),
            cluster_size_z_ty: b.types(&cluster[2]),
            cluster_size_x: cluster[0].clone(),
            cluster_size_y: cluster[1].clone(),
            cluster_size_z: cluster[2].clone(),
            dynamic_shared_memory_size: shmem,
            kernel_operands_ty: b.types(&args),
            kernel_operands: args,
            async_object_ty: b.types(&stream.into_iter().collect::<Vec<_>>()),
            async_object: stream.into_iter().collect(),
            async_dependencies_ty: Vec::new(),
            grid_size_x_ty: b[grid[0]].ty.clone(),
            async_token: Vec::new(),
            ..l
        };
        cr.rw.emit(new);
        match stream.filter(|_| has_token) {
            Some(s) => cr.replace(op, vec![vec![s]]),
            None => cr.erase(op),
        }
        Some(())
    }

    fn memcpy_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, m: gpu::MemcpyOp<'a>) -> Option<()> {
        let s = memref(&m.src_ty)?;
        if !convertible_identity(cr, o, &s) {
            return None;
        }
        let stream = Self::stream(cr, op, operands, &m.async_dependencies, &m.async_token)?;
        let src_desc = adapted(cr, op, operands, m.src)?;
        let dst_desc = adapted(cr, op, operands, m.dst)?;
        let n = num_elements(cr, o, &s, src_desc);
        let elem_ptr: Type<'a> = LlvmType::Ptr(o.llvm.address_space(&s)?).into();
        let null = cr.emit(llvm::ZeroOp { res: elem_ptr.clone(), ..Default::default() });
        let elem = cr.type_converter()?.convert(&s.elem)?;
        let g = MemrefToLlvm::gep(cr, elem_ptr.clone(), elem, null, &[Gep::V(n)], 0);
        let bytes = cr.emit(llvm::PtrToIntOp { arg: g, arg_ty: elem_ptr, res: o.llvm.index(), ..Default::default() });
        let src = cr.extract(src_desc, &[1]);
        let src = generic_ptr(cr, src);
        let dst = cr.extract(dst_desc, &[1]);
        let dst = generic_ptr(cr, dst);
        call0(cr, op, "mgpuMemcpy", vec![ptr(), ptr(), intptr(), ptr()], &[dst, src, bytes, stream])?;
        cr.replace(op, vec![vec![stream]]);
        Some(())
    }

    fn memset_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, m: gpu::MemsetOp<'a>) -> Option<()> {
        let s = memref(&m.dst_ty)?;
        if !convertible_identity(cr, o, &s) {
            return None;
        }
        let stream = Self::stream(cr, op, operands, &m.async_dependencies, &m.async_token)?;
        let value = adapted(cr, op, operands, m.value)?;
        let vt = cr.ty(value);
        if !matches!(vt, Type::Integer { .. } | Type::Float(_)) {
            return None;
        }
        let (name, int) = match vt.bit_width()? {
            32 => ("mgpuMemset32", Type::int(32)),
            16 => ("mgpuMemset16", Type::int(16)),
            _ => return None,
        };
        let dst_desc = adapted(cr, op, operands, m.dst)?;
        let n = num_elements(cr, o, &s, dst_desc);
        let v = cr.emit(llvm::BitcastOp { arg: value, arg_ty: vt, res: int.clone(), ..Default::default() });
        let dst = cr.extract(dst_desc, &[1]);
        let dst = generic_ptr(cr, dst);
        call0(cr, op, name, vec![ptr(), int, intptr(), ptr()], &[dst, v, n, stream])?;
        cr.replace(op, vec![vec![stream]]);
        Some(())
    }

    fn create_dn_tensor_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, c: gpu::CreateDnTensorOp<'a>) -> Option<()> {
        let stream = Self::stream(cr, op, operands, &c.async_dependencies, &c.async_token)?;
        let desc = adapted(cr, op, operands, c.memref)?;
        let p = allocated(cr, desc);
        let dtp = data_type(&elem_of(cr, c.memref)?)?;
        let dtp = i32_value(cr, dtp);
        let dims = all_adapted(cr, op, operands, &c.dims)?;
        let result = cr.rw.body[op].results[0];
        let handle = match dims[..] {
            [r, k] if spmm_cusparse_lt(cr, result) => {
                let h = alloca16(cr, o, Type::int(8), 11032);
                let h = bitcast_ptr(cr, h);
                call0(cr, op, "mgpuCreateCuSparseLtDnMat", vec![ptr(), intptr(), intptr(), ptr(), i32t(), ptr()], &[h, r, k, p, dtp, stream])?;
                h
            }
            [r, k] => call1(cr, op, "mgpuCreateDnMat", ptr(), vec![intptr(), intptr(), ptr(), i32t(), ptr()], &[r, k, p, dtp, stream])?,
            [n] => call1(cr, op, "mgpuCreateDnVec", ptr(), vec![intptr(), ptr(), i32t(), ptr()], &[n, p, dtp, stream])?,
            _ => return None,
        };
        cr.replace(op, vec![vec![handle], vec![stream]]);
        Some(())
    }

    fn destroy_dn_tensor_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], d: gpu::DestroyDnTensorOp<'a>) -> Option<()> {
        let stream = Self::stream(cr, op, operands, &d.async_dependencies, &d.async_token)?;
        let b = &*cr.rw.body;
        let rank = b.def_op(d.dn_tensor).and_then(|o| b[o].typed::<gpu::CreateDnTensorOp>()).map(|c| c.dims.len())?;
        let handle = adapted(cr, op, operands, d.dn_tensor)?;
        let name = match rank {
            2 if spmm_cusparse_lt(cr, d.dn_tensor) => "mgpuDestroyCuSparseLtDnMat",
            2 => "mgpuDestroyDnMat",
            1 => "mgpuDestroyDnVec",
            _ => return None,
        };
        call0(cr, op, name, vec![ptr(), ptr()], &[handle, stream])?;
        cr.replace(op, vec![vec![stream]]);
        Some(())
    }

    /// The `gpu.create_{coo,coo_aos,csr,csc,bsr}` of the sizes `sizes`, the buffers `buffers`,
    /// the index types of the elements of `index_buffers` and the data type of `values`
    #[allow(clippy::too_many_arguments)]
    fn create_sparse<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], deps: &[ValueId], token: &[Type<'a>], name: &str, sizes: &[ValueId], buffers: &[ValueId], index_buffers: &[ValueId], values: ValueId) -> Option<()> {
        let stream = Self::stream(cr, op, operands, deps, token)?;
        let mut ptrs = Vec::new();
        for b in buffers {
            let desc = adapted(cr, op, operands, *b)?;
            ptrs.push(allocated(cr, desc));
        }
        let mut types = Vec::new();
        for b in index_buffers {
            let t = index_type(&elem_of(cr, *b)?);
            types.push(i32_value(cr, t));
        }
        let dtp = data_type(&elem_of(cr, values)?)?;
        types.push(i32_value(cr, dtp));
        let mut args = all_adapted(cr, op, operands, sizes)?;
        let mut params: Vec<Type<'a>> = vec![intptr(); sizes.len()];
        params.extend(vec![ptr(); ptrs.len()]);
        params.extend(vec![i32t(); types.len()]);
        params.push(ptr());
        args.extend(ptrs);
        args.extend(types);
        args.push(stream);
        let handle = call1(cr, op, name, ptr(), params, &args)?;
        cr.replace(op, vec![vec![handle], vec![stream]]);
        Some(())
    }

    fn create_2to4_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, c: gpu::Create2To4SpMatOp<'a>) -> Option<()> {
        let stream = Self::stream(cr, op, operands, &c.async_dependencies, &c.async_token)?;
        let desc = adapted(cr, op, operands, c.memref)?;
        let p = allocated(cr, desc);
        let dtp = data_type(&elem_of(cr, c.memref)?)?;
        let dtp = i32_value(cr, dtp);
        let h = alloca16(cr, o, Type::int(8), 44104);
        let h = bitcast_ptr(cr, h);
        let (rows, cols) = (adapted(cr, op, operands, c.rows)?, adapted(cr, op, operands, c.cols)?);
        call0(cr, op, "mgpuCusparseLtCreate2To4SpMat", vec![ptr(), intptr(), intptr(), ptr(), i32t(), ptr()], &[h, rows, cols, p, dtp, stream])?;
        cr.replace(op, vec![vec![h], vec![stream]]);
        Some(())
    }

    fn destroy_sp_mat_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], d: gpu::DestroySpMatOp<'a>) -> Option<()> {
        let stream = Self::stream(cr, op, operands, &d.async_dependencies, &d.async_token)?;
        let name = if two_to_four(cr, d.spmat)? { "mgpuDestroyCuSparseLtSpMat" } else { "mgpuDestroySpMat" };
        let m = adapted(cr, op, operands, d.spmat)?;
        call0(cr, op, name, vec![ptr(), ptr()], &[m, stream])?;
        cr.replace(op, vec![vec![stream]]);
        Some(())
    }

    fn spmv_buffer_size_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: gpu::SpMVBufferSizeOp<'a>) -> Option<()> {
        if !all_llvm(cr, operands) || !async_one(&s.async_dependencies, &s.async_token) {
            return None;
        }
        let mode_a = i32_value(cr, mode(&s.mode_a));
        let ct = data_type(&compute_type(&s.compute_type)?)?;
        let ct = i32_value(cr, ct);
        let stream = adapted(cr, op, operands, s.async_dependencies[0])?;
        let [a, x, y] = [s.spmat_a, s.dn_x, s.dn_y].map(|v| adapted(cr, op, operands, v));
        let size = call1(cr, op, "mgpuSpMVBufferSize", intptr(), vec![i32t(), ptr(), ptr(), ptr(), i32t(), ptr()], &[mode_a, a?, x?, y?, ct, stream])?;
        cr.replace(op, vec![vec![size], vec![stream]]);
        Some(())
    }

    fn spmv_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: gpu::SpMVOp<'a>) -> Option<()> {
        if !all_llvm(cr, operands) || !async_one(&s.async_dependencies, &s.async_token) {
            return None;
        }
        let mode_a = i32_value(cr, mode(&s.mode_a));
        let ct = data_type(&compute_type(&s.compute_type)?)?;
        let ct = i32_value(cr, ct);
        let stream = adapted(cr, op, operands, s.async_dependencies[0])?;
        let buf = adapted(cr, op, operands, s.buffer)?;
        let buf = allocated(cr, buf);
        let [a, x, y] = [s.spmat_a, s.dn_x, s.dn_y].map(|v| adapted(cr, op, operands, v));
        call0(cr, op, "mgpuSpMV", vec![i32t(), ptr(), ptr(), ptr(), i32t(), ptr(), ptr()], &[mode_a, a?, x?, y?, ct, buf, stream])?;
        cr.replace(op, vec![vec![stream]]);
        Some(())
    }

    fn spmm_buffer_size_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, s: gpu::SpMMBufferSizeOp<'a>) -> Option<()> {
        if !all_llvm(cr, operands) || !async_one(&s.async_dependencies, &s.async_token) {
            return None;
        }
        let mode_a = i32_value(cr, mode(&s.mode_a));
        let mode_b = i32_value(cr, mode(&s.mode_b));
        let stream = adapted(cr, op, operands, s.async_dependencies[0])?;
        let [a, b, c] = [s.spmat_a, s.dnmat_b, s.dnmat_c].map(|v| adapted(cr, op, operands, v));
        let (a, b, c) = (a?, b?, c?);
        let ct = compute_type(&s.compute_type)?;
        if two_to_four(cr, s.spmat_a)? {
            let flag = prune_flag(cr, s.spmat_a);
            let flag = i32_value(cr, flag);
            let ct = i32_value(cr, lt_data_type(&ct)?);
            let sizes = alloca16(cr, o, ptr(), 3);
            call0(cr, op, "mgpuCuSparseLtSpMMBufferSize", vec![ptr(), i32t(), i32t(), ptr(), ptr(), ptr(), i32t(), i32t(), ptr()], &[sizes, mode_a, mode_b, a, b, c, ct, flag, stream])?;
            let p1 = ptr_at(cr, o, sizes, 1);
            let p2 = ptr_at(cr, o, sizes, 2);
            let s0 = load_i64(cr, sizes);
            let s1 = load_i64(cr, p1);
            let s2 = load_i64(cr, p2);
            cr.replace(op, vec![vec![s0], vec![s1], vec![s2], vec![stream]]);
        } else {
            let ct = i32_value(cr, data_type(&ct)?);
            let size = call1(cr, op, "mgpuSpMMBufferSize", intptr(), vec![i32t(), i32t(), ptr(), ptr(), ptr(), i32t(), ptr()], &[mode_a, mode_b, a, b, c, ct, stream])?;
            cr.replace(op, vec![vec![size], vec![stream]]);
        }
        Some(())
    }

    fn sddmm_buffer_size_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: gpu::SDDMMBufferSizeOp<'a>) -> Option<()> {
        if !all_llvm(cr, operands) || !async_one(&s.async_dependencies, &s.async_token) {
            return None;
        }
        let mode_a = i32_value(cr, mode(&s.mode_a));
        let mode_b = i32_value(cr, mode(&s.mode_b));
        let ct = data_type(&compute_type(&s.compute_type)?)?;
        let ct = i32_value(cr, ct);
        let stream = adapted(cr, op, operands, s.async_dependencies[0])?;
        let [a, b, c] = [s.dnmat_a, s.dnmat_b, s.spmat_c].map(|v| adapted(cr, op, operands, v));
        let size = call1(cr, op, "mgpuSDDMMBufferSize", intptr(), vec![i32t(), i32t(), ptr(), ptr(), ptr(), i32t(), ptr()], &[mode_a, mode_b, a?, b?, c?, ct, stream])?;
        cr.replace(op, vec![vec![size], vec![stream]]);
        Some(())
    }

    fn spmm_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: gpu::SpMMOp<'a>) -> Option<()> {
        if !all_llvm(cr, operands) || !async_one(&s.async_dependencies, &s.async_token) {
            return None;
        }
        let mode_a = i32_value(cr, mode(&s.mode_a));
        let mode_b = i32_value(cr, mode(&s.mode_b));
        let ct = data_type(&compute_type(&s.compute_type)?)?;
        let ct = i32_value(cr, ct);
        let stream = adapted(cr, op, operands, s.async_dependencies[0])?;
        let [a, b, c] = [s.spmat_a, s.dnmat_b, s.dnmat_c].map(|v| adapted(cr, op, operands, v));
        let (a, b, c) = (a?, b?, c?);
        let bufs = all_adapted(cr, op, operands, &s.buffers)?;
        if two_to_four(cr, s.spmat_a)? {
            let [b0, b1, b2] = bufs[..] else { return None };
            let ps = [b0, b1, b2].map(|d| allocated(cr, d));
            call0(cr, op, "mgpuCuSparseLtSpMM", vec![ptr(); 7], &[a, b, c, ps[0], ps[1], ps[2], stream])?;
        } else {
            let buf = allocated(cr, *bufs.first()?);
            call0(cr, op, "mgpuSpMM", vec![i32t(), i32t(), ptr(), ptr(), ptr(), i32t(), ptr(), ptr()], &[mode_a, mode_b, a, b, c, ct, buf, stream])?;
        }
        cr.replace(op, vec![vec![stream]]);
        Some(())
    }

    fn sddmm_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: gpu::SDDMMOp<'a>) -> Option<()> {
        if !all_llvm(cr, operands) || !async_one(&s.async_dependencies, &s.async_token) {
            return None;
        }
        let ct = data_type(&compute_type(&s.compute_type)?)?;
        let ct = i32_value(cr, ct);
        let mode_a = i32_value(cr, mode(&s.mode_a));
        let mode_b = i32_value(cr, mode(&s.mode_b));
        let stream = adapted(cr, op, operands, s.async_dependencies[0])?;
        let buf = adapted(cr, op, operands, s.buffer)?;
        let buf = allocated(cr, buf);
        let [a, b, c] = [s.dnmat_a, s.dnmat_b, s.spmat_c].map(|v| adapted(cr, op, operands, v));
        call0(cr, op, "mgpuSDDMM", vec![i32t(), i32t(), ptr(), ptr(), ptr(), i32t(), ptr(), ptr()], &[mode_a, mode_b, a?, b?, c?, ct, buf, stream])?;
        cr.replace(op, vec![vec![stream]]);
        Some(())
    }

    fn spgemm_create_descr_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: gpu::SpGEMMCreateDescrOp<'a>) -> Option<()> {
        let stream = Self::stream(cr, op, operands, &s.async_dependencies, &s.async_token)?;
        let d = call1(cr, op, "mgpuSpGEMMCreateDescr", ptr(), vec![ptr()], &[stream])?;
        cr.replace(op, vec![vec![d], vec![stream]]);
        Some(())
    }

    fn spgemm_destroy_descr_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: gpu::SpGEMMDestroyDescrOp<'a>) -> Option<()> {
        let stream = Self::stream(cr, op, operands, &s.async_dependencies, &s.async_token)?;
        let d = adapted(cr, op, operands, s.desc)?;
        call0(cr, op, "mgpuSpGEMMDestroyDescr", vec![ptr(), ptr()], &[d, stream])?;
        cr.replace(op, vec![vec![stream]]);
        Some(())
    }

    fn spgemm_compute_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: gpu::SpGEMMWorkEstimationOrComputeOp<'a>) -> Option<()> {
        if !all_llvm(cr, operands) || !async_one(&s.async_dependencies, &s.async_token) {
            return None;
        }
        let ct = data_type(&compute_type(&s.compute_type)?)?;
        let ct = i32_value(cr, ct);
        let mode_a = i32_value(cr, mode(&s.mode_a));
        let mode_b = i32_value(cr, mode(&s.mode_b));
        let stream = adapted(cr, op, operands, s.async_dependencies[0])?;
        let buf = adapted(cr, op, operands, s.buffer)?;
        let buf = allocated(cr, buf);
        let [d, a, b, c, size] = [s.desc, s.spmat_a, s.spmat_b, s.spmat_c, s.buffer_sz].map(|v| adapted(cr, op, operands, v));
        let name = if enum_word(&s.kind) == "WORK_ESTIMATION" { "mgpuSpGEMMWorkEstimation" } else { "mgpuSpGEMMCompute" };
        let params = vec![ptr(), i32t(), i32t(), ptr(), ptr(), ptr(), i32t(), intptr(), ptr(), ptr()];
        let new_size = call1(cr, op, name, intptr(), params, &[d?, mode_a, mode_b, a?, b?, c?, ct, size?, buf, stream])?;
        cr.replace(op, vec![vec![new_size], vec![stream]]);
        Some(())
    }

    fn spgemm_copy_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: gpu::SpGEMMCopyOp<'a>) -> Option<()> {
        if !all_llvm(cr, operands) || !async_one(&s.async_dependencies, &s.async_token) {
            return None;
        }
        let ct = data_type(&compute_type(&s.compute_type)?)?;
        let ct = i32_value(cr, ct);
        let mode_a = i32_value(cr, mode(&s.mode_a));
        let mode_b = i32_value(cr, mode(&s.mode_b));
        let stream = adapted(cr, op, operands, s.async_dependencies[0])?;
        let [d, a, b, c] = [s.desc, s.spmat_a, s.spmat_b, s.spmat_c].map(|v| adapted(cr, op, operands, v));
        call0(cr, op, "mgpuSpGEMMCopy", vec![ptr(), i32t(), i32t(), ptr(), ptr(), ptr(), i32t(), ptr()], &[d?, mode_a, mode_b, a?, b?, c?, ct, stream])?;
        cr.replace(op, vec![vec![stream]]);
        Some(())
    }

    fn spmat_get_size_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuRuntimeOptions, s: gpu::SpMatGetSizeOp<'a>) -> Option<()> {
        let stream = Self::stream(cr, op, operands, &s.async_dependencies, &s.async_token)?;
        let buf = alloca16(cr, o, Type::int(64), 3);
        let rows = ptr_at(cr, o, buf, 0);
        let cols = ptr_at(cr, o, buf, 1);
        let nnz = ptr_at(cr, o, buf, 2);
        let m = adapted(cr, op, operands, s.spmat)?;
        call0(cr, op, "mgpuSpMatGetSize", vec![ptr(); 5], &[m, rows, cols, nnz, stream])?;
        let r = load_i64(cr, rows);
        let c = load_i64(cr, cols);
        let n = load_i64(cr, nnz);
        cr.replace(op, vec![vec![r], vec![c], vec![n], vec![stream]]);
        Some(())
    }

    fn set_csr_pointers_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: gpu::SetCsrPointersOp<'a>) -> Option<()> {
        let stream = Self::stream(cr, op, operands, &s.async_dependencies, &s.async_token)?;
        let mut ptrs = Vec::new();
        for v in [s.positions, s.coordinates, s.values] {
            let d = adapted(cr, op, operands, v)?;
            ptrs.push(allocated(cr, d));
        }
        let m = adapted(cr, op, operands, s.spmat)?;
        call0(cr, op, "mgpuSetCsrPointers", vec![ptr(); 5], &[m, ptrs[0], ptrs[1], ptrs[2], stream])?;
        cr.replace(op, vec![vec![stream]]);
        Some(())
    }
}
