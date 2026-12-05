//! Reading and writing `.ll`: what is written reads back as the same module, and prints the same.

use alloc::string::{String, ToString};

use super::*;

/// `src` read, written, read again: the two writes are the same text, the two modules the same.
fn roundtrip(src: &str) -> String {
    let m = parse(src).unwrap_or_else(|e| panic!("{e}\n{src}"));
    let text = m.to_string();
    let again = parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
    assert_eq!(again.to_string(), text);
    assert_eq!(again, m);
    text
}

#[test]
fn numbered_values_and_blocks() {
    let src = "define dso_local i32 @f(i32 noundef %0, ptr %p) {\n  %2 = alloca i32, align 4\n  store i32 %0, ptr %2, align 4\n  %3 = load i32, ptr %2, align 4\n  %4 = icmp sgt i32 %3, 0\n  br i1 %4, label %5, label %7\n\n5:\n  %6 = add nsw i32 %3, 1\n  br label %7\n\n7:\n  %8 = phi i32 [ %6, %5 ], [ 0, %1 ]\n  ret i32 %8\n}\n";
    assert_eq!(roundtrip(src), src);
}

#[test]
fn named_entry_and_forward_reference() {
    let src = "define void @g(i1 %c) {\nentry:\n  br label %loop\n\nloop:\n  %i = phi i64 [ 0, %entry ], [ %n, %loop ]\n  %n = add nuw i64 %i, 1\n  br i1 %c, label %loop, label %done\n\ndone:\n  ret void\n}\n";
    assert_eq!(roundtrip(src), src);
}

#[test]
fn module_header_types_globals() {
    let src = "source_filename = \"t.c\"\ntarget datalayout = \"e-m:o-i64:64-i128:128-n32:64-S128-Fn32\"\ntarget triple = \"arm64-apple-macosx14.0.0\"\n\n%struct.S = type { i32, [4 x i8], ptr }\n%struct.O = type opaque\n\n@s = private unnamed_addr constant [6 x i8] c\"hello\\00\", align 1\n@g = dso_local global i32 -7, align 4\n@t = internal thread_local global %struct.S zeroinitializer, align 8\n@e = external global i64\n@p = global ptr getelementptr inbounds (i8, ptr @s, i64 2)\n@o = external global %struct.O\n\ndeclare i32 @printf(ptr noundef, ...)\n";
    assert_eq!(roundtrip(src), src);
}

#[test]
fn named_types_as_used() {
    // as LLVM's TypeFinder meets them (globals, then functions), and not those not used
    let src = "%unused = type { i8 }\n%b = type { i32 }\n%a = type { %b, ptr }\n%c = type { i64 }\n\n@g = global %a zeroinitializer\n\ndefine void @f() {\n  %1 = alloca %c, align 8\n  ret void\n}\n";
    let out = parse(src).unwrap().to_string();
    assert!(out.starts_with("%a = type { %b, ptr }\n%b = type { i32 }\n%c = type { i64 }\n\n@g"), "{out}");
}

#[test]
fn nocapture_read_as_captures_none() {
    // LLParser's upgrade, the attribute where LLVM writes it (`opt -S`)
    let src = "declare i32 @fputs(ptr nocapture noundef readonly, ptr nocapture noundef)\n\ndefine void @f(ptr nocapture %p) {\n  call void @g(ptr nocapture align 8 %p)\n  ret void\n}\n\ndeclare void @g(ptr)\n";
    let out = roundtrip(src);
    assert!(out.contains("declare i32 @fputs(ptr noundef readonly captures(none), ptr noundef captures(none))"), "{out}");
    assert!(out.contains("define void @f(ptr captures(none) %p)"), "{out}");
    assert!(out.contains("call void @g(ptr align 8 captures(none) %p)"), "{out}");
}

#[test]
fn zero_index_gep_constants_read_as_the_pointer() {
    // ConstantFoldGetElementPtr as the constant is made (`opt -S`)
    let src = "@a = global [4 x i32] zeroinitializer\n@p = global ptr getelementptr inbounds ([4 x i32], ptr @a, i64 0, i64 0)\n@q = global ptr getelementptr inbounds ([4 x i32], ptr @a, i64 0, i64 1)\n\ndefine i32 @f() {\n  %1 = load i32, ptr getelementptr inbounds ([4 x i32], ptr @a, i64 0, i64 0), align 4\n  ret i32 %1\n}\n";
    let out = roundtrip(src);
    assert!(out.contains("@p = global ptr @a\n"), "{out}");
    assert!(out.contains("@q = global ptr getelementptr inbounds ([4 x i32], ptr @a, i64 0, i64 1)"), "{out}");
    assert!(out.contains("load i32, ptr @a, align 4"), "{out}");
}

#[test]
fn floats_as_llvm_writes_them() {
    let src = "define double @h(float %x) {\n  %1 = fpext float %x to double\n  %2 = fadd fast double %1, 1.000000e-01\n  %3 = fmul nnan nsz double %2, f0x3FD3333340000000\n  %4 = fsub double %3, -0.000000e+00\n  ret double %4\n}\n";
    assert_eq!(roundtrip(src), src);
    let m = parse("@a = global float 0x3FD3333340000000\n@b = global half 0xH3C00\n@c = global x86_fp80 0xK3FFF8000000000000000\n@d = global fp128 0xL00000000000000003FFF000000000000\n").unwrap();
    assert_eq!(m.globals[0].init.as_ref().unwrap().kind, ConstKind::Float(u128::from(0.3f32.to_bits())));
    assert_eq!(m.globals[1].init.as_ref().unwrap().kind, ConstKind::Float(0x3c00));
    assert_eq!(m.globals[3].init.as_ref().unwrap().kind, ConstKind::Float(0x3fff_0000_0000_0000_u128 << 64));
    roundtrip("@a = global float 0x3FD3333340000000\n@b = global half 0xH3C00\n@c = global x86_fp80 0xK3FFF8000000000000000\n@d = global fp128 0xL00000000000000003FFF000000000000\n");
    // LLVM 23: six significant digits in each kind's own precision, else f0x and the bits;
    // infinities and NaNs by name
    let src = "@a = global float 1.000000e-01\n@b = global half 5.960460e-08\n@c = global x86_fp80 f0x3FFFC000000000000001\n@d = global fp128 1.000000e+00\n@e = global double f0x44B52D02C7E14AF6\n@f = global double -inf\n@g = global float +qnan\n@h = global double +snan(0x4000000000001)\n@i = global half -nan(0x1)\n@j = global double 1.500000e-310\n\n";
    assert_eq!(roundtrip(src), src);
    assert!(parse("@a = global half 1.000000e+05\n").is_err());
    assert!(parse("@a = global float 1.000000e-50\n").is_err());
}

#[test]
fn calls_switch_and_aggregates() {
    let src = "declare i32 @printf(ptr, ...)\n\ndeclare { i32, i1 } @llvm.sadd.with.overflow.i32(i32, i32) #0\n\ndefine i32 @k(i32 %x, ptr %v) {\n  %1 = call { i32, i1 } @llvm.sadd.with.overflow.i32(i32 %x, i32 1)\n  %2 = extractvalue { i32, i1 } %1, 0\n  %3 = tail call i32 (ptr, ...) @printf(ptr %v, i32 %2) #1\n  switch i32 %2, label %4 [\n    i32 1, label %5\n    i32 -2, label %5\n  ]\n\n4:\n  unreachable\n\n5:\n  %6 = insertvalue { i32, i1 } %1, i32 3, 0\n  %7 = shufflevector <4 x i32> zeroinitializer, <4 x i32> poison, <2 x i32> <i32 1, i32 poison>\n  %8 = atomicrmw add ptr %v, i32 1 seq_cst, align 4\n  %9 = cmpxchg ptr %v, i32 0, i32 1 acquire monotonic, align 4\n  fence syncscope(\"singlethread\") release\n  ret i32 %8\n}\n\nattributes #0 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }\nattributes #1 = { nounwind }\n";
    assert_eq!(roundtrip(src), src);
    let out = roundtrip(src);
    assert!(out.contains("tail call i32 (ptr, ...) @printf(ptr %v, i32 %2) #1\n"), "{out}");
    assert!(out.contains("%9 = cmpxchg ptr %v, i32 0, i32 1 acquire monotonic, align 4"), "{out}");
}

#[test]
fn undefined_names_are_errors() {
    assert!(parse("define void @f() {\n  ret i32 %x\n}\n").is_err());
    assert!(parse("define void @f() {\n  br label %nowhere\n}\n").is_err());
}

#[test]
fn comdats_used_and_noop_bitcasts() {
    // as `opt -S` writes it (but the module's header): the comdats of the functions then of the
    // globals, an unused one gone; a constant bitcast to its own type, the constant
    let src = "$unused = comdat any\n$g = comdat largest\n$f = comdat any\n\n@ti = external constant ptr\n@g = global i32 0, comdat\n@p = global ptr bitcast (ptr @ti to ptr)\n\ndefine linkonce_odr void @f() comdat {\n  ret void\n}\n\ndefine ptr @h() {\n  ret ptr bitcast (ptr @ti to ptr)\n}\n";
    let opt = "$f = comdat any\n\n$g = comdat largest\n\n@ti = external constant ptr\n@g = global i32 0, comdat\n@p = global ptr @ti\n\ndefine linkonce_odr void @f() comdat {\n  ret void\n}\n\ndefine ptr @h() {\n  ret ptr @ti\n}\n";
    assert_eq!(roundtrip(src), opt);
}

#[test]
fn unnamed_values_take_the_next_number() {
    // a value without `%n =` is numbered as one with it (LLParser)
    let src = "define i32 @f(ptr %0) {\n  load i32, ptr %0, align 4\n  br label %3\n\n  add i32 %2, 1\n  ret i32 %4\n}\n";
    let out = roundtrip(src);
    assert_eq!(out, "define i32 @f(ptr %0) {\n  %2 = load i32, ptr %0, align 4\n  br label %3\n\n3:\n  %4 = add i32 %2, 1\n  ret i32 %4\n}\n");
}

#[test]
fn hex_integers_unsigned_and_signed() {
    // [us]0x: of its active bits, signed the top one the sign (LLLexer)
    let src = "@g = constant [4 x i32] [i32 u0x00010000, i32 u0xffffffff, i32 s0xf, i32 s0x10]\n";
    assert_eq!(roundtrip(src), "@g = constant [4 x i32] [i32 65536, i32 -1, i32 -1, i32 -16]\n\n");
}

#[test]
fn vector_constant_expressions_folded() {
    // extractelement / insertelement / shufflevector of constants, folded as they are read
    let src = "define <4 x i32> @f() {\n  %1 = extractelement <2 x i32> <i32 1, i32 2>, i32 0\n  ret <4 x i32> shufflevector (<2 x i32> insertelement (<2 x i32> zeroinitializer, i32 7, i32 1), <2 x i32> <i32 3, i32 4>, <4 x i32> <i32 3, i32 1, i32 poison, i32 0>)\n}\n\ndefine i8 @g() {\n  ret i8 extractelement (<2 x i8> <i8 1, i8 2>, i32 5)\n}\n";
    let out = roundtrip(src);
    assert!(out.contains("ret <4 x i32> <i32 4, i32 7, i32 undef, i32 0>"), "{out}");
    assert!(out.contains("ret i8 poison"), "{out}");
}

#[test]
fn scalable_shuffle_mask() {
    // the mask of a shufflevector of scalable vectors is one too
    let src = "define <vscale x 2 x float> @f(<vscale x 2 x float> %x) {\n  %a = shufflevector <vscale x 2 x float> %x, <vscale x 2 x float> poison, <vscale x 2 x i32> zeroinitializer\n  ret <vscale x 2 x float> %a\n}\n";
    assert_eq!(roundtrip(src), src);
}

#[test]
fn packed_named_struct_constants() {
    // a constant of a packed named struct is written `<{ ... }>`, in globals and in functions
    let src = "%S = type <{ i8, i32 }>\n\n@s = global %S <{ i8 1, i32 2 }>, align 1\n\ndefine void @f(ptr %p) {\n  store %S <{ i8 3, i32 4 }>, ptr %p, align 1\n  ret void\n}\n";
    assert_eq!(roundtrip(src), src);
}

#[test]
fn musttail_forwarding_varargs() {
    // `...` last: the call forwards the caller's variable arguments
    let src = "define void @f(i32 %x, ...) {\n  musttail call void (i32, ...) @g(i32 %x, ...)\n  ret void\n}\n\ndeclare void @g(i32, ...)\n";
    assert_eq!(roundtrip(src), src);
}

#[test]
fn gep_of_a_scalable_index() {
    // a vector of pointers as scalable as its index
    let src = "define <vscale x 2 x ptr> @f(ptr %p, <vscale x 2 x i64> %i) {\n  %g = getelementptr i8, ptr %p, <vscale x 2 x i64> %i\n  ret <vscale x 2 x ptr> %g\n}\n";
    assert_eq!(roundtrip(src), src);
}

#[test]
fn aliases_and_function_attributes() {
    // as `opt -S` writes them: aliases after the globals, then the ifuncs; the attributes written on
    // a function in its group, the memory words of old as `memory(...)`; no `uselistorder`
    let src = "@g = global i32 0\n@a = alias i32, ptr @g\n@h = internal alias i32, ptr @g\n@i = ifunc void (), ptr @r\n\ndefine ptr @r() {\n  ret ptr @f\n}\n\ndeclare void @use(i16 %x) readonly\n\ndeclare void @m(ptr) argmemonly readonly nounwind\n\ndefine i32 @f(i32 %x) nounwind #0 {\n  %y = add i32 %x, 1\n  ret i32 %x\n\n  uselistorder i32 %x, { 1, 0 }\n}\n\nattributes #0 = { willreturn }\n";
    // in memory the attributes written on a function stay in its `suffix` too, so only the texts
    let text = parse(src).unwrap().to_string();
    assert_eq!(text, "@g = global i32 0\n\n@a = alias i32, ptr @g\n@h = internal alias i32, ptr @g\n\n@i = ifunc void (), ptr @r\n\ndefine ptr @r() {\n  ret ptr @f\n}\n\ndeclare void @use(i16) #0\n\ndeclare void @m(ptr) #1\n\ndefine i32 @f(i32 %x) #2 {\n  %y = add i32 %x, 1\n  ret i32 %x\n}\n\nattributes #0 = { memory(read) }\nattributes #1 = { nounwind memory(argmem: read) }\nattributes #2 = { nounwind willreturn }\n");
    assert_eq!(parse(&text).unwrap().to_string(), text);
}

#[test]
fn ppc_double_double() {
    // as `opt -S` writes them: decimal where the low double is +0.0 and it reads back, else `f0x`
    // and the bits (the low 64 the high double's); `0xM` the high double, then the low
    let src = "@a = global ppc_fp128 0xM3FF00000000000000000000000000000\n@b = global ppc_fp128 0xM00000000000000000000000000000000\n@c = global ppc_fp128 0xM3FF0000000000000BC90000000000000\n@d = global ppc_fp128 1.0\n@e = global ppc_fp128 0xM7FF00000000000000000000000000000\ndefine ppc_fp128 @f(ppc_fp128 %x) {\n  %y = fadd ppc_fp128 %x, 0xM40000000000000000000000000000000\n  ret ppc_fp128 %y\n}\n@n = global ppc_fp128 0xM7FF80000000000000000000000000000\n@m = global ppc_fp128 0xMBFF00000000000000000000000000000\n@z = global ppc_fp128 0xM80000000000000000000000000000000\n@h = global ppc_fp128 0xM3FB999999999999A0000000000000000\n@q = global ppc_fp128 0.5\n";
    assert_eq!(roundtrip(src), "@a = global ppc_fp128 1.000000e+00\n@b = global ppc_fp128 0.000000e+00\n@c = global ppc_fp128 f0xBC900000000000003FF0000000000000\n@d = global ppc_fp128 1.000000e+00\n@e = global ppc_fp128 +inf\n@n = global ppc_fp128 +qnan\n@m = global ppc_fp128 -1.000000e+00\n@z = global ppc_fp128 -0.000000e+00\n@h = global ppc_fp128 f0x00000000000000003FB999999999999A\n@q = global ppc_fp128 5.000000e-01\n\ndefine ppc_fp128 @f(ppc_fp128 %x) {\n  %y = fadd ppc_fp128 %x, 2.000000e+00\n  ret ppc_fp128 %y\n}\n");
}

#[test]
fn bundles_inalloca_prefix() {
    // as `opt -S` writes them: operand bundles after the attributes, `alloca inalloca`, a
    // function's `prefix` and `prologue`; a pointer aligned as the layout says (`p:40:64`)
    let src = "target datalayout = \"e-p:40:64:64:32\"\n\ndeclare void @f(i32)\ndeclare void @g(ptr inalloca(i32))\n\ndefine void @h(ptr %p, i32 %x) prefix i32 10 prologue i8 1 {\n  call void @f(i32 %x) [ \"deopt\"(i32 1, ptr %p), \"foo\"() ]\n  %a = alloca inalloca i32\n  call void @g(ptr inalloca(i32) %a)\n  %v = load ptr, ptr %p\n  ret void\n}\n";
    assert_eq!(roundtrip(src), "target datalayout = \"e-p:40:64:64:32\"\n\ndeclare void @f(i32)\n\ndeclare void @g(ptr inalloca(i32))\n\ndefine void @h(ptr %p, i32 %x) prefix i32 10 prologue i8 1 {\n  call void @f(i32 %x) [ \"deopt\"(i32 1, ptr %p), \"foo\"() ]\n  %a = alloca inalloca i32, align 4\n  call void @g(ptr inalloca(i32) %a)\n  %v = load ptr, ptr %p, align 8\n  ret void\n}\n");
}

#[test]
fn target_types() {
    // a target's own types (`target("my.type", %layout, 3)`, the named type written as used)
    let src = "%layout = type { i32 }\n\ndeclare target(\"spirv.Image\", float, 1) @handle(i32, i32, i32, i32, ptr)\n\ndefine target(\"spirv.Event\") @f(target(\"spirv.Event\") %e, target(\"my.type\", %layout, 3) %c) {\n  ret target(\"spirv.Event\") %e\n}\n";
    assert_eq!(roundtrip(src), "%layout = type { i32 }\n\ndeclare target(\"spirv.Image\", float, 1) @handle(i32, i32, i32, i32, ptr)\n\ndefine target(\"spirv.Event\") @f(target(\"spirv.Event\") %e, target(\"my.type\", %layout, 3) %c) {\n  ret target(\"spirv.Event\") %e\n}\n");
}
