//! AsyncToLLVM.cpp: `async.runtime` ops as calls of the Async Runtime C API, `async.coro` ops
//! LLVM coroutine intrinsics, and the async types of function signatures and calls the opaque
//! pointers (and tokens) they are at runtime

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{arith, func, llvm, r#async, ApInt, Attribute, Const, FunctionType, Scalar, Shaped, ShapedKind, Str, Type};

use crate::patterns;
use crate::prelude::*;
use crate::{Body, ConversionRewriter, OpId, Quiet, Rewriter, SignatureConversion, TypeConverter, ValueId};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

const ADD_REF: &str = "mlirAsyncRuntimeAddRef";
const DROP_REF: &str = "mlirAsyncRuntimeDropRef";
const CREATE_TOKEN: &str = "mlirAsyncRuntimeCreateToken";
const CREATE_VALUE: &str = "mlirAsyncRuntimeCreateValue";
const CREATE_GROUP: &str = "mlirAsyncRuntimeCreateGroup";
const EMPLACE_TOKEN: &str = "mlirAsyncRuntimeEmplaceToken";
const EMPLACE_VALUE: &str = "mlirAsyncRuntimeEmplaceValue";
const SET_TOKEN_ERROR: &str = "mlirAsyncRuntimeSetTokenError";
const SET_VALUE_ERROR: &str = "mlirAsyncRuntimeSetValueError";
const IS_TOKEN_ERROR: &str = "mlirAsyncRuntimeIsTokenError";
const IS_VALUE_ERROR: &str = "mlirAsyncRuntimeIsValueError";
const IS_GROUP_ERROR: &str = "mlirAsyncRuntimeIsGroupError";
const AWAIT_TOKEN: &str = "mlirAsyncRuntimeAwaitToken";
const AWAIT_VALUE: &str = "mlirAsyncRuntimeAwaitValue";
const AWAIT_GROUP: &str = "mlirAsyncRuntimeAwaitAllInGroup";
const EXECUTE: &str = "mlirAsyncRuntimeExecute";
const GET_VALUE_STORAGE: &str = "mlirAsyncRuntimeGetValueStorage";
const ADD_TOKEN_TO_GROUP: &str = "mlirAsyncRuntimeAddTokenToGroup";
const AWAIT_TOKEN_AND_EXECUTE: &str = "mlirAsyncRuntimeAwaitTokenAndExecute";
const AWAIT_VALUE_AND_EXECUTE: &str = "mlirAsyncRuntimeAwaitValueAndExecute";
const AWAIT_ALL_AND_EXECUTE: &str = "mlirAsyncRuntimeAwaitAllInGroupAndExecute";
const GET_NUM_WORKER_THREADS: &str = "mlirAsyncRuntimGetNumWorkerThreads";
const RESUME: &str = "__resume";

fn ptr<'a>() -> Type<'a> {
    LlvmType::ptr()
}

/// Which async type a value is of
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Token,
    Value,
    Group,
}

/// The Async Runtime API and the conversions of the async types (`AsyncAPI`,
/// `AsyncRuntimeTypeConverter`)
pub struct AsyncToLlvm;

impl AsyncToLlvm {
    fn kind(t: &Type<'_>) -> Option<Kind> {
        match t {
            Type::Extended(e) if e.name == "async.token" => Some(Kind::Token),
            Type::Extended(e) if e.name == "async.value" => Some(Kind::Value),
            Type::Extended(e) if e.name == "async.group" => Some(Kind::Group),
            _ => None,
        }
    }

    /// `convertAsyncTypes`: tokens, groups, values and coroutine handles opaque pointers,
    /// coroutine ids and states tokens
    pub fn async_type<'a>(t: &Type<'a>) -> Option<Type<'a>> {
        match t {
            Type::Extended(e) => match &*e.name {
                "async.token" | "async.group" | "async.value" | "async.coro.handle" => Some(ptr()),
                "async.coro.id" | "async.coro.state" => Some(Type::Token),
                _ => None,
            },
            _ => None,
        }
    }

    /// `AsyncRuntimeTypeConverter`: the async types converted, any other type itself
    pub fn converter<'c>() -> TypeConverter<'c> {
        let mut tc = TypeConverter::default();
        tc.conversion(|t| Some(Some(vec![t.clone()])));
        Self::types(&mut tc);
        tc
    }

    /// The async types' conversions added to `tc`
    pub fn types(tc: &mut TypeConverter<'_>) {
        tc.conversion(|t| Self::async_type(t).map(|c| Some(vec![c])));
    }

    /// `addAsyncRuntimeApiDeclarations`: the API's functions declared at the end of `module`
    pub fn declare_api(body: &mut Body<'_>, module: OpId) {
        let (i1, i64t) = (Type::int(1), Type::int(64));
        let p = ptr;
        let decls: [(&str, Vec<Type<'_>>, Vec<Type<'_>>); 22] = [
            (ADD_REF, vec![p(), i64t.clone()], vec![]),
            (DROP_REF, vec![p(), i64t.clone()], vec![]),
            (CREATE_TOKEN, vec![], vec![p()]),
            (CREATE_VALUE, vec![i64t.clone()], vec![p()]),
            (CREATE_GROUP, vec![i64t.clone()], vec![p()]),
            (EMPLACE_TOKEN, vec![p()], vec![]),
            (EMPLACE_VALUE, vec![p()], vec![]),
            (SET_TOKEN_ERROR, vec![p()], vec![]),
            (SET_VALUE_ERROR, vec![p()], vec![]),
            (IS_TOKEN_ERROR, vec![p()], vec![i1.clone()]),
            (IS_VALUE_ERROR, vec![p()], vec![i1.clone()]),
            (IS_GROUP_ERROR, vec![p()], vec![i1]),
            (AWAIT_TOKEN, vec![p()], vec![]),
            (AWAIT_VALUE, vec![p()], vec![]),
            (AWAIT_GROUP, vec![p()], vec![]),
            (EXECUTE, vec![p(), p()], vec![]),
            (GET_VALUE_STORAGE, vec![p()], vec![p()]),
            (ADD_TOKEN_TO_GROUP, vec![p(), p()], vec![i64t]),
            (AWAIT_TOKEN_AND_EXECUTE, vec![p(), p(), p()], vec![]),
            (AWAIT_VALUE_AND_EXECUTE, vec![p(), p(), p()], vec![]),
            (AWAIT_ALL_AND_EXECUTE, vec![p(), p(), p()], vec![]),
            (GET_NUM_WORKER_THREADS, vec![], vec![Type::Index]),
        ];
        let block = body.top_block(module);
        let mut quiet = Quiet;
        let mut rw = Rewriter::new(body, &mut quiet);
        for (name, inputs, results) in decls {
            if rw.body.lookup(module, name).is_some() {
                continue;
            }
            rw.set_end(block);
            let region = rw.new_region();
            let f = rw.emit(func::FuncOp { sym_name: name.into(), function_type: Type::Function(Box::new(FunctionType { inputs, results })), sym_visibility: Some("private".into()), body: region, ..Default::default() });
            if module == rw.body.root {
                rw.body.declared(f);
            }
        }
    }

    /// `addResumeFunction`: `@__resume`, resuming the coroutine its argument is the handle of
    fn resume_function(cr: &mut Cr<'_, '_, '_>, op: OpId) -> Option<()> {
        let module = cr.module_of(op)?;
        if cr.rw.body.lookup(module, RESUME).is_some() {
            return Some(());
        }
        let saved = cr.rw.ip;
        let block = cr.rw.body.top_block(module);
        cr.rw.set_end(block);
        let region = cr.rw.new_region();
        let fty: Type<'_> = LlvmType::Func { ret: LlvmType::void().into(), params: vec![ptr()], vararg: false }.into();
        let f = cr.rw.emit(llvm::LLVMFuncOp { sym_visibility: Some(Attribute::str("private")), ..crate::func_op(RESUME, fty, region) });
        let r = cr.rw.body[f].regions()[0];
        let entry = cr.rw.body.add_block(r, &[(ptr(), None)]);
        let arg = cr.rw.body[entry].args[0];
        cr.rw.set_end(entry);
        cr.rw.emit(llvm::CoroResumeOp { handle: arg, handle_ty: ptr(), ..Default::default() });
        cr.rw.emit(llvm::ReturnOp { ..Default::default() });
        cr.rw.ip = saved;
        if module == cr.rw.body.root {
            cr.rw.body.declared(f);
        }
        Some(())
    }

    /// `func.call @name(args)` of `results`
    fn call<'a>(cr: &mut Cr<'_, 'a, '_>, name: &str, args: Vec<ValueId>, results: Vec<Type<'a>>) -> func::Call<'a> {
        let arg_types = cr.rw.body.types(&args);
        func::Call { callee: Attribute::SymbolRef(vec![Str::Owned(name.into())]), operands: args, arg_types, results, ..Default::default() }
    }

    /// The operands of one value each
    fn flat(operands: &[Vec<ValueId>]) -> Option<Vec<ValueId>> {
        Cr::one_to_one(operands)
    }

    fn llvm_const<'a>(cr: &mut Cr<'_, 'a, '_>, value: Attribute<'a>, ty: Type<'a>) -> ValueId {
        cr.emit(llvm::ConstantOp { value, res: ty, ..Default::default() })
    }

    /// `llvm.mlir.addressof @__resume`
    fn resume_ptr(cr: &mut Cr<'_, '_, '_>, op: OpId) -> Option<ValueId> {
        Self::resume_function(cr, op)?;
        Some(cr.emit(llvm::AddressOfOp { global_name: Attribute::SymbolRef(vec![Str::Borrowed(RESUME)]), res: ptr(), ..Default::default() }))
    }
}

#[patterns(converter)]
impl AsyncToLlvm {
    /// `CoroIdOpConversion`: `@llvm.coro.id`
    #[convert(r#async::CoroIdOp)]
    fn coro_id<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: r#async::CoroIdOp<'a>) -> bool {
        let zero = Self::llvm_const(cr, Attribute::Int { lit: "0".into(), ty: Some(Type::int(32)) }, Type::int(32));
        let null = cr.emit(llvm::ZeroOp { res: ptr(), ..Default::default() });
        cr.replace_by(op, llvm::CoroIdOp { align: zero, promise: null, coroaddr: null, fnaddrs: null, align_ty: Type::int(32), promise_ty: ptr(), coroaddr_ty: ptr(), fnaddrs_ty: ptr(), res: Type::Token, ..Default::default() });
        true
    }

    /// `CoroBeginOpConversion`: the frame allocated `aligned_alloc`, of its size rounded up to
    /// its alignment, then `@llvm.coro.begin`
    #[convert(r#async::CoroBeginOp)]
    fn coro_begin<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: r#async::CoroBeginOp<'a>) -> bool {
        let Some(&id) = operands.first().and_then(|o| o.first()) else { return false };
        let i64t = Type::int(64);
        let size = cr.emit(llvm::CoroSizeOp { res: i64t.clone(), ..Default::default() });
        let align = cr.emit(llvm::CoroAlignOp { res: i64t.clone(), ..Default::default() });
        let size = cr.emit(llvm::AddOp { lhs: size, rhs: align, res: i64t.clone(), ..Default::default() });
        let one = Self::llvm_const(cr, Attribute::Int { lit: "1".into(), ty: Some(i64t.clone()) }, i64t.clone());
        let size = cr.emit(llvm::SubOp { lhs: size, rhs: one, res: i64t.clone(), ..Default::default() });
        let zero = Self::llvm_const(cr, Attribute::Int { lit: "0".into(), ty: Some(i64t.clone()) }, i64t.clone());
        let neg = cr.emit(llvm::SubOp { lhs: zero, rhs: align, res: i64t.clone(), ..Default::default() });
        let size = cr.emit(llvm::AndOp { lhs: size, rhs: neg, res: i64t.clone(), ..Default::default() });
        let Some(module) = cr.module_of(op) else { return false };
        if cr.llvm_func(module, "aligned_alloc", vec![i64t.clone(), i64t], ptr(), false).is_none() {
            return false;
        }
        let alloc = cr.llvm_call("aligned_alloc", &[align, size], &[ptr()]);
        let mem = cr.rw.body[alloc].results[0];
        let id_ty = cr.ty(id);
        cr.replace_by(op, llvm::CoroBeginOp { token: id, mem, token_ty: id_ty, mem_ty: ptr(), res: ptr(), ..Default::default() });
        true
    }

    /// `CoroFreeOpConversion`: `@llvm.coro.free`, the memory `free`d
    #[convert(r#async::CoroFreeOp)]
    fn coro_free<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: r#async::CoroFreeOp<'a>) -> bool {
        let Some([id, handle]) = Self::flat(operands).and_then(|o| <[ValueId; 2]>::try_from(o).ok()) else { return false };
        let (id_ty, handle_ty) = (cr.ty(id), cr.ty(handle));
        let mem = cr.emit(llvm::CoroFreeOp { id, handle, id_ty, handle_ty, res: ptr(), ..Default::default() });
        let Some(module) = cr.module_of(op) else { return false };
        if cr.llvm_func(module, "free", vec![ptr()], LlvmType::void(), false).is_none() {
            return false;
        }
        let arg_tys = cr.rw.body.types(&[mem]);
        cr.replace_by(op, crate::call_op("free", vec![mem], arg_tys, Vec::new()));
        true
    }

    /// `CoroEndOpConversion`: `@llvm.coro.end`, not in an unwind sequence
    #[convert(r#async::CoroEndOp)]
    fn coro_end<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: r#async::CoroEndOp<'a>) -> bool {
        let Some(&handle) = operands.first().and_then(|o| o.first()) else { return false };
        let f = Self::llvm_const(cr, Attribute::Bool(false), Type::int(1));
        let none = cr.emit(llvm::NoneTokenOp { res: Type::Token, ..Default::default() });
        let handle_ty = cr.ty(handle);
        cr.rw.emit(llvm::CoroEndOp { handle, unwind: f, retvals: none, handle_ty, unwind_ty: Type::int(1), retvals_ty: Type::Token, res: Type::int(1), ..Default::default() });
        cr.erase(op);
        true
    }

    /// `CoroSaveOpConversion`: `@llvm.coro.save`
    #[convert(r#async::CoroSaveOp)]
    fn coro_save<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: r#async::CoroSaveOp<'a>) -> bool {
        let Some(&handle) = operands.first().and_then(|o| o.first()) else { return false };
        let handle_ty = cr.ty(handle);
        cr.replace_by(op, llvm::CoroSaveOp { handle, handle_ty, res: Type::Token, ..Default::default() });
        true
    }

    /// `CoroSuspendOpConversion`: `@llvm.coro.suspend`, its return code switching to the
    /// suspend (default), resume (0) or cleanup (1) block
    #[convert(r#async::CoroSuspendOp)]
    fn coro_suspend<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: r#async::CoroSuspendOp<'a>) -> bool {
        let Some(&state) = operands.first().and_then(|o| o.first()) else { return false };
        let f = Self::llvm_const(cr, Attribute::Bool(false), Type::int(1));
        let save_ty = cr.ty(state);
        let code = cr.emit(llvm::CoroSuspendOp { save: state, final_: f, save_ty, final_ty: Type::int(1), res: Type::int(8), ..Default::default() });
        let code = cr.emit(llvm::SExtOp { arg: code, arg_ty: Type::int(8), res: Type::int(32), ..Default::default() });
        let vty = Type::Shaped(Box::new(Shaped { kind: ShapedKind::Vector, shape: Some(vec![mlirformat::Dim::Static(2)]), elem: Type::int(32).into(), extras: Vec::new() }));
        let cases: Attribute<'a> = Const { ty: vty, values: [0, 1].iter().map(|v| Scalar::Int(ApInt::new(32, *v))).collect(), elements: true }.into();
        cr.replace_by(op, llvm::SwitchOp { value: code, value_ty: Type::int(32), case_values: Some(cases), case_operand_segments: Attribute::dense_i32(&[0, 0]), default_destination: s.suspend_dest, case_destinations: vec![s.resume_dest, s.cleanup_dest], ..Default::default() });
        true
    }

    /// `RuntimeSetAvailableOpLowering`
    #[convert(r#async::RuntimeSetAvailableOp)]
    fn set_available<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: r#async::RuntimeSetAvailableOp<'a>) -> bool {
        let name = match Self::kind(&s.operand_ty) {
            Some(Kind::Token) => EMPLACE_TOKEN,
            Some(Kind::Value) => EMPLACE_VALUE,
            _ => return false,
        };
        let Some(args) = Self::flat(operands) else { return false };
        let c = Self::call(cr, name, args, Vec::new());
        cr.replace_by(op, c);
        true
    }

    /// `RuntimeSetErrorOpLowering`
    #[convert(r#async::RuntimeSetErrorOp)]
    fn set_error<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: r#async::RuntimeSetErrorOp<'a>) -> bool {
        let name = match Self::kind(&s.operand_ty) {
            Some(Kind::Token) => SET_TOKEN_ERROR,
            Some(Kind::Value) => SET_VALUE_ERROR,
            _ => return false,
        };
        let Some(args) = Self::flat(operands) else { return false };
        let c = Self::call(cr, name, args, Vec::new());
        cr.replace_by(op, c);
        true
    }

    /// `RuntimeIsErrorOpLowering`
    #[convert(r#async::RuntimeIsErrorOp)]
    fn is_error<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: r#async::RuntimeIsErrorOp<'a>) -> bool {
        let name = match Self::kind(&s.operand_ty) {
            Some(Kind::Token) => IS_TOKEN_ERROR,
            Some(Kind::Group) => IS_GROUP_ERROR,
            Some(Kind::Value) => IS_VALUE_ERROR,
            None => return false,
        };
        let Some(args) = Self::flat(operands) else { return false };
        let c = Self::call(cr, name, args, vec![Type::int(1)]);
        cr.replace_by(op, c);
        true
    }

    /// `RuntimeAwaitOpLowering`
    #[convert(r#async::RuntimeAwaitOp)]
    fn await_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], a: r#async::RuntimeAwaitOp<'a>) -> bool {
        let name = match Self::kind(&a.operand_ty) {
            Some(Kind::Token) => AWAIT_TOKEN,
            Some(Kind::Value) => AWAIT_VALUE,
            Some(Kind::Group) => AWAIT_GROUP,
            None => return false,
        };
        let Some(args) = Self::flat(operands) else { return false };
        let c = Self::call(cr, name, args, Vec::new());
        cr.rw.emit(c);
        cr.erase(op);
        true
    }

    /// `RuntimeAwaitAndResumeOpLowering`: the API executing `@__resume` of the handle once the
    /// operand is ready
    #[convert(r#async::RuntimeAwaitAndResumeOp)]
    fn await_and_resume<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], a: r#async::RuntimeAwaitAndResumeOp<'a>) -> bool {
        let name = match Self::kind(&a.operand_ty) {
            Some(Kind::Token) => AWAIT_TOKEN_AND_EXECUTE,
            Some(Kind::Value) => AWAIT_VALUE_AND_EXECUTE,
            Some(Kind::Group) => AWAIT_ALL_AND_EXECUTE,
            None => return false,
        };
        let Some([operand, handle]) = Self::flat(operands).and_then(|o| <[ValueId; 2]>::try_from(o).ok()) else { return false };
        let Some(resume) = Self::resume_ptr(cr, op) else { return false };
        let c = Self::call(cr, name, vec![operand, handle, resume], Vec::new());
        cr.rw.emit(c);
        cr.erase(op);
        true
    }

    /// `RuntimeResumeOpLowering`: the coroutine executed `@__resume` in a thread of the runtime
    #[convert(r#async::RuntimeResumeOp)]
    fn resume<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: r#async::RuntimeResumeOp<'a>) -> bool {
        let Some(&handle) = operands.first().and_then(|o| o.first()) else { return false };
        let Some(resume) = Self::resume_ptr(cr, op) else { return false };
        let c = Self::call(cr, EXECUTE, vec![handle, resume], Vec::new());
        cr.replace_by(op, c);
        true
    }

    /// `RuntimeAddToGroupOpLowering`: of tokens alone
    #[convert(r#async::RuntimeAddToGroupOp)]
    fn add_to_group<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], a: r#async::RuntimeAddToGroupOp<'a>) -> bool {
        if Self::kind(&a.operand_ty) != Some(Kind::Token) {
            return false;
        }
        let Some(args) = Self::flat(operands) else { return false };
        let c = Self::call(cr, ADD_TOKEN_TO_GROUP, args, vec![Type::int(64)]);
        cr.replace_by(op, c);
        true
    }

    /// `RuntimeNumWorkerThreadsOpLowering`
    #[convert(r#async::RuntimeNumWorkerThreadsOp)]
    fn num_worker_threads<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: r#async::RuntimeNumWorkerThreadsOp<'a>) -> bool {
        let c = Self::call(cr, GET_NUM_WORKER_THREADS, Vec::new(), vec![Type::Index]);
        cr.replace_by(op, c);
        true
    }

    /// `RuntimeAddRefOpLowering`
    #[convert(r#async::RuntimeAddRefOp)]
    fn add_ref<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], r: r#async::RuntimeAddRefOp<'a>) -> bool {
        Self::ref_counting(cr, op, operands, ADD_REF, r.count)
    }

    /// `RuntimeDropRefOpLowering`
    #[convert(r#async::RuntimeDropRefOp)]
    fn drop_ref<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], r: r#async::RuntimeDropRefOp<'a>) -> bool {
        Self::ref_counting(cr, op, operands, DROP_REF, r.count)
    }

    /// `ReturnOpOpConversion`: of the converted operands
    #[convert(func::Return)]
    fn ret<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: func::Return<'a>) -> bool {
        let values: Vec<ValueId> = operands.iter().flatten().copied().collect();
        let types = cr.rw.body.types(&values);
        cr.replace_by(op, func::Return { operands: values, types, ..Default::default() });
        true
    }

    /// `CallOpSignatureConversion`: of the converted operands and result types
    #[convert(func::Call)]
    fn call_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], c: func::Call<'a>) -> bool {
        let Some(tc) = cr.type_converter() else { return false };
        let mut groups = Vec::new();
        let mut results = Vec::new();
        for t in &c.results {
            let Some(ts) = tc.convert_types(t) else { return false };
            groups.push(ts.len());
            results.extend(ts);
        }
        let args: Vec<ValueId> = operands.iter().flatten().copied().collect();
        let arg_types = cr.rw.body.types(&args);
        let new = cr.rw.emit(func::Call { operands: args, arg_types, results, ..c });
        let made = cr.rw.body[new].results.to_vec();
        let mut at = 0;
        let values = groups.iter().map(|n| {
            let g = made[at..at + n].to_vec();
            at += n;
            g
        });
        cr.replace(op, values.collect());
        true
    }

    /// `FunctionOpInterfaceSignatureConversion` of `func.func`: its signature and its entry's
    /// arguments converted in place
    #[convert(func::FuncOp)]
    fn func_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], f: func::FuncOp<'a>) -> bool {
        let Type::Function(fty) = &f.function_type else { return false };
        let Some(tc) = cr.type_converter() else { return false };
        let mut sig = SignatureConversion::new(fty.inputs.len());
        for (i, t) in fty.inputs.iter().enumerate() {
            let Some(ts) = tc.convert_types(t) else { return false };
            sig.add_inputs(i, ts);
        }
        let Some(results) = tc.convert_all(&fty.results) else { return false };
        let Some(current) = cr.current else { return false };
        if cr.convert_region_types(f.body, current, Some(&sig)).is_none() {
            return false;
        }
        let new_ty = Type::Function(Box::new(FunctionType { inputs: sig.converted_types().to_vec(), results }));
        cr.modify(op, |b| {
            if let Some(f) = b[op].typed_mut::<func::FuncOp>() {
                f.function_type = new_ty;
            }
        });
        true
    }
}

impl AsyncToLlvm {
    /// `RefCountingOpLowering`: the API's function of the operand and an `i64` count
    fn ref_counting<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], name: &str, count: Attribute<'a>) -> bool {
        let Some(&operand) = operands.first().and_then(|o| o.first()) else { return false };
        let count = match count {
            Attribute::Int { lit, .. } => Attribute::Int { lit, ty: Some(Type::int(64)) },
            _ => return false,
        };
        let count = cr.emit(arith::Constant { value: count, result: Type::int(64), ..Default::default() });
        let c = Self::call(cr, name, vec![operand, count], Vec::new());
        cr.replace_by(op, c);
        true
    }
}

/// The `async.runtime` ops lowered with the LLVM type converter: of what the payload of an
/// async value is in llvm
pub struct AsyncRuntimeStorage;

#[patterns(converter)]
impl AsyncRuntimeStorage {
    /// `RuntimeCreateOpLowering`: a token the API's, a value of the size of its payload (the
    /// `getelementptr` of `null` trick)
    #[convert(r#async::RuntimeCreateOp)]
    fn create<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], c: r#async::RuntimeCreateOp<'a>) -> bool {
        match AsyncToLlvm::kind(&c.result) {
            Some(Kind::Token) => {
                let call = AsyncToLlvm::call(cr, CREATE_TOKEN, Vec::new(), vec![ptr()]);
                cr.replace_by(op, call);
                true
            }
            Some(Kind::Value) => {
                let Some(payload) = crate::AsyncStructural::unwrapped(&c.result) else { return false };
                let Some(stored) = cr.converted(&payload) else { return false };
                let null = cr.emit(llvm::ZeroOp { res: ptr(), ..Default::default() });
                let gep = cr.emit(llvm::GEPOp { base: null, base_ty: ptr(), raw_constant_indices: Attribute::dense_i32(&[1]), elem_type: Attribute::Type(stored), res: ptr(), ..Default::default() });
                let size = cr.emit(llvm::PtrToIntOp { arg: gep, arg_ty: ptr(), res: Type::int(64), ..Default::default() });
                let call = AsyncToLlvm::call(cr, CREATE_VALUE, vec![size], vec![ptr()]);
                cr.replace_by(op, call);
                true
            }
            _ => false,
        }
    }

    /// `RuntimeCreateGroupOpLowering`
    #[convert(r#async::RuntimeCreateGroupOp)]
    fn create_group<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: r#async::RuntimeCreateGroupOp<'a>) -> bool {
        let Some(args) = AsyncToLlvm::flat(operands) else { return false };
        let call = AsyncToLlvm::call(cr, CREATE_GROUP, args, vec![ptr()]);
        cr.replace_by(op, call);
        true
    }

    /// `RuntimeStoreOpLowering`: the value stored where the API says the value's storage is
    #[convert(r#async::RuntimeStoreOp)]
    fn store<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: r#async::RuntimeStoreOp<'a>) -> bool {
        let Some([value, storage]) = AsyncToLlvm::flat(operands).and_then(|o| <[ValueId; 2]>::try_from(o).ok()) else { return false };
        if cr.converted(&s.value_ty).is_none() {
            return false;
        }
        let call = AsyncToLlvm::call(cr, GET_VALUE_STORAGE, vec![storage], vec![ptr()]);
        let c = cr.rw.emit(call);
        let p = cr.rw.body[c].results[0];
        let value_ty = cr.ty(value);
        cr.rw.emit(llvm::StoreOp { value, addr: p, ordering: Some(llvm::AtomicOrdering::NotAtomic), value_ty, addr_ty: ptr(), ..Default::default() });
        cr.erase(op);
        true
    }

    /// `RuntimeLoadOpLowering`: the value loaded from where the API says its storage is
    #[convert(r#async::RuntimeLoadOp)]
    fn load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], l: r#async::RuntimeLoadOp<'a>) -> bool {
        let Some(&storage) = operands.first().and_then(|o| o.first()) else { return false };
        let Some(ty) = cr.converted(&l.result) else { return false };
        let call = AsyncToLlvm::call(cr, GET_VALUE_STORAGE, vec![storage], vec![ptr()]);
        let c = cr.rw.emit(call);
        let p = cr.rw.body[c].results[0];
        cr.replace_by(op, llvm::LoadOp { addr: p, ordering: Some(llvm::AtomicOrdering::NotAtomic), addr_ty: ptr(), res: ty, ..Default::default() });
        true
    }
}
