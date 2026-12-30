//! 全局数据：`memref.global` 经 [`ObjectBuilder`] 进各数据节；字节与 LLVM 对同样初值的编码一致。

use mlircontext::{Context, StaticSingleAssignment};
use mlirformat::dialects::memref::{GlobalOp, MemrefDialect};
use mlirformat::{Dialect, Dialects};

use crate::{Binding, Layout, Module, ObjectBuilder, SectionKind, SymbolKind};

const LE64: Layout = Layout { ptr_bytes: 8, big_endian: false, code_align: 4, code_fill: 0, loop_align: 0, loop_max_pad: 0, unwind: None };

fn build(src: &str, layout: &Layout) -> crate::Object {
    let mut ds = Dialects::new();
    let mut m = MemrefDialect::default();
    m.register_op::<GlobalOp>();
    ds.add(m);
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
    let ssa = StaticSingleAssignment::new(&mut cfg);
    ObjectBuilder::new().build(&crate::test_exec(), Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: ssa.cfg().top() }, layout).unwrap()
}

fn sym<'o>(o: &'o crate::Object, name: &str) -> &'o crate::object::Symbol {
    o.symbols.iter().find(|s| s.name == name).unwrap()
}

#[test]
fn sections_and_symbols() {
    let o = build(
        r#"memref.global constant @c : memref<3xi32> = dense<[1, -2, 0x10]>
memref.global "private" @z : memref<4xi64> = dense<0>
memref.global @u : memref<2xf32> = uninitialized
memref.global @d : memref<2xi16> = dense<[7, 8]>
memref.global @ext : memref<8xi8>
memref.global @s : memref<2x2xf64> = dense<1.5> {alignment = 64 : i64}
"#,
        &LE64,
    );
    let names: Vec<_> = o.sections.iter().map(|s| (s.name.as_str(), s.kind)).collect();
    assert_eq!(names, [(".text", SectionKind::Text), (".rodata", SectionKind::ReadOnly), (".bss", SectionKind::Bss), (".data", SectionKind::Data)]);
    let ro = &o.sections[1];
    assert_eq!(ro.data[..12], [1, 0, 0, 0, 0xFE, 0xFF, 0xFF, 0xFF, 0x10, 0, 0, 0]);
    let c = sym(&o, "c");
    assert_eq!((c.value, c.size, c.binding, c.kind), (0, 12, Binding::Global, SymbolKind::Object));
    // z：可写全零进 .bss，局部；32 字节按 16 对齐。u：8 字节按元素 4 对齐
    let z = sym(&o, "z");
    assert_eq!((z.value, z.size, z.binding), (0, 32, Binding::Local));
    assert_eq!((sym(&o, "u").value, o.sections[2].size, o.sections[2].align), (32, 40, 16));
    assert_eq!(o.sections[3].data[..4], [7, 0, 8, 0]);
    assert!(sym(&o, "ext").section.is_none());
    // s 不是 constant，非零：进 .data，按 64 对齐
    let s = sym(&o, "s");
    assert_eq!((s.value, s.size), (64, 32));
    assert_eq!(o.sections[3].align, 64);
    assert_eq!(o.sections[3].data[64..72], 1.5f64.to_le_bytes());
}

#[test]
fn floats_and_endianness() {
    let be = Layout { big_endian: true, ..LE64 };
    let src = r#"memref.global constant @h : memref<3xf16> = dense<[1.0, -2.0, 65504.0]>
memref.global constant @b : memref<1xbf16> = dense<3.140625>
memref.global constant @x : memref<2xi16> = dense<"0x01000200">
memref.global constant @i : memref<1xindex> = dense<5>
"#;
    let o = build(src, &LE64);
    assert_eq!(o.sections[1].data, [0x00, 0x3C, 0x00, 0xC0, 0xFF, 0x7B, 0x49, 0x40, 1, 0, 2, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0]);
    let o = build(src, &be);
    assert_eq!(o.sections[1].data, [0x3C, 0x00, 0xC0, 0x00, 0x7B, 0xFF, 0x40, 0x49, 0, 1, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5]);
}

#[test]
fn bad_globals() {
    let mut ds = Dialects::new();
    let mut m = MemrefDialect::default();
    m.register_op::<GlobalOp>();
    ds.add(m);
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    for src in ["memref.global @a : memref<?xi32> = uninitialized", "memref.global @a : memref<3xi32> = dense<[1, 2]>"] {
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let ssa = StaticSingleAssignment::new(&mut cfg);
        assert!(ObjectBuilder::new().build(&crate::test_exec(), Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: ssa.cfg().top() }, &LE64).is_err(), "{src}");
    }
}

#[test]
fn binding_from_linkage() {
    use mlirformat::dialects::llvm::LlvmDialect;
    let mut ds = Dialects::new();
    let mut l = LlvmDialect::default();
    l.register_op::<mlirformat::dialects::llvm::GlobalOp>();
    ds.add(l);
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let src = r#"llvm.mlir.global external @e(dense<1> : tensor<1xi32>) : !llvm.array<1 x i32>
llvm.mlir.global internal @i(dense<2> : tensor<1xi32>) : !llvm.array<1 x i32>
llvm.mlir.global private @p(dense<3> : tensor<1xi32>) : !llvm.array<1 x i32>
llvm.mlir.global weak @w(dense<4> : tensor<1xi32>) : !llvm.array<1 x i32>
llvm.mlir.global linkonce_odr @o(dense<5> : tensor<1xi32>) : !llvm.array<1 x i32>
"#;
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let o = ObjectBuilder::new().build(&crate::test_exec(), Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: ssa.cfg().top() }, &LE64).unwrap();
    let b: Vec<_> = ["e", "i", "p", "w", "o"].iter().map(|n| sym(&o, n).binding).collect();
    assert_eq!(b, [Binding::Global, Binding::Local, Binding::Local, Binding::Weak, Binding::Weak]);
    // 可合并的（weak、linkonce_odr）各自单独成节，以符号名为签名成 COMDAT 节组
    let groups: Vec<(&str, &str)> = o.comdats.iter().map(|(sig, m)| (sig.as_str(), o.sections[m[0].index()].name.as_str())).collect();
    assert_eq!(groups, [("w", ".data.w"), ("o", ".data.o")]);
    assert_eq!(sym(&o, "w").section, Some(o.section(".data.w").unwrap()));
}

/// 指针表与虚表这类带地址的只读数据：位置无关时进 `.data.rel.ro`，没有地址的只读数据仍在 `.rodata`；
/// 缺省（静态）时都在 `.rodata`；可写的、指定了节名的不受影响
#[test]
fn relocated_constants() {
    use mlirformat::dialects::llvm::LlvmDialect;
    let src = r#"llvm.mlir.global private constant @plain(dense<[1, 2, 3, 4]> : tensor<4xi32>) : !llvm.array<4 x i32>
llvm.mlir.global external @ext() : i32
llvm.mlir.global private constant @table() : !llvm.array<2 x !llvm.ptr> {
  %0 = llvm.mlir.zero : !llvm.array<2 x !llvm.ptr>
  %1 = llvm.mlir.addressof @ext : !llvm.ptr
  %2 = llvm.insertvalue %1, %0[1] : !llvm.array<2 x !llvm.ptr>
  llvm.return %2 : !llvm.array<2 x !llvm.ptr>
}
llvm.mlir.global private constant @nulls() : !llvm.array<2 x !llvm.ptr> {
  %0 = llvm.mlir.zero : !llvm.array<2 x !llvm.ptr>
  llvm.return %0 : !llvm.array<2 x !llvm.ptr>
}
llvm.mlir.global private @writable() : !llvm.ptr {
  %1 = llvm.mlir.addressof @ext : !llvm.ptr
  llvm.return %1 : !llvm.ptr
}
llvm.mlir.global private constant @named() {section = ".mine"} : !llvm.ptr {
  %1 = llvm.mlir.addressof @ext : !llvm.ptr
  llvm.return %1 : !llvm.ptr
}
"#;
    let mut ds = Dialects::new();
    ds.add(LlvmDialect::all());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let make = |b: ObjectBuilder| b.build(&crate::test_exec(), Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: ssa.cfg().top() }, &LE64).unwrap();
    let at = |o: &crate::Object, n: &str, want: &str, kind| {
        assert!(sym(o, n).section.is_some() && sym(o, n).section == o.section(want), "{n} 应在 {want}");
        assert_eq!(o.sections.iter().find(|s| s.name == want).unwrap().kind, kind, "{n}");
    };

    let o = make(ObjectBuilder::new().position_independent(true));
    at(&o, "table", ".data.rel.ro", SectionKind::RelRo);
    at(&o, "plain", ".rodata", SectionKind::ReadOnly);
    at(&o, "nulls", ".rodata", SectionKind::ReadOnly);
    at(&o, "writable", ".data", SectionKind::Data);
    assert_eq!(sym(&o, "named").section, o.section(".mine"));

    let o = make(ObjectBuilder::new().position_independent(true).function_sections(true));
    at(&o, "table", ".data.rel.ro.table", SectionKind::RelRo);
    at(&o, "plain", ".rodata.plain", SectionKind::ReadOnly);

    let o = make(ObjectBuilder::new());
    at(&o, "table", ".rodata", SectionKind::ReadOnly);
    assert!(o.sections.iter().all(|s| s.kind != SectionKind::RelRo));
}

/// 初值是一长串 `insertvalue`（一个元素一环）：在小栈的线程上也算得出来，栈用量不随元素个数变
#[test]
#[cfg_attr(miri, ignore = "五万个 op，Miri 太慢")]
fn long_initializer_on_a_small_stack() {
    use core::fmt::Write;
    const N: usize = 50_000;
    let mut src = std::format!("llvm.mlir.global private constant @a() : !llvm.array<{N} x i32> {{\n  %u = llvm.mlir.undef : !llvm.array<{N} x i32>\n");
    for i in 0..N {
        let from = if i == 0 { std::string::String::from("u") } else { std::format!("v{}", i - 1) };
        writeln!(src, "  %c{i} = llvm.mlir.constant({} : i32) : i32\n  %v{i} = llvm.insertvalue %c{i}, %{from}[{i}] : !llvm.array<{N} x i32>", i * 3).unwrap();
    }
    write!(src, "  llvm.return %v{} : !llvm.array<{N} x i32>\n}}\n", N - 1).unwrap();
    let mut ds = Dialects::new();
    ds.add(mlirformat::dialects::llvm::LlvmDialect::all());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), &src).unwrap();
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let build = || ObjectBuilder::new().build(&crate::one_thread(), Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: ssa.cfg().top() }, &LE64).unwrap();
    let o = std::thread::scope(|s| std::thread::Builder::new().stack_size(256 << 10).spawn_scoped(s, build).unwrap().join().unwrap());
    let want: Vec<u8> = (0..N as u32).flat_map(|i| (i * 3).to_le_bytes()).collect();
    assert!(o.sections.iter().find(|s| s.name == ".rodata").unwrap().data == want);
}

/// 链里放进去的值自己也是一条链；同一处写两次，后写的算数；地址按写的次序记
#[test]
fn nested_initializer_writes_in_order() {
    let src = r#"llvm.mlir.global external @x() : i32
llvm.mlir.global external @y() : i32
llvm.mlir.global private constant @a() : !llvm.struct<(i32, struct<(i32, ptr)>, ptr)> {
  %one = llvm.mlir.constant(1 : i32) : i32
  %two = llvm.mlir.constant(2 : i32) : i32
  %three = llvm.mlir.constant(3 : i32) : i32
  %x = llvm.mlir.addressof @x : !llvm.ptr
  %y = llvm.mlir.addressof @y : !llvm.ptr
  %i0 = llvm.mlir.undef : !llvm.struct<(i32, ptr)>
  %i1 = llvm.insertvalue %two, %i0[0] : !llvm.struct<(i32, ptr)>
  %i2 = llvm.insertvalue %y, %i1[1] : !llvm.struct<(i32, ptr)>
  %o0 = llvm.mlir.undef : !llvm.struct<(i32, struct<(i32, ptr)>, ptr)>
  %o1 = llvm.insertvalue %one, %o0[0] : !llvm.struct<(i32, struct<(i32, ptr)>, ptr)>
  %o2 = llvm.insertvalue %x, %o1[2] : !llvm.struct<(i32, struct<(i32, ptr)>, ptr)>
  %o3 = llvm.insertvalue %i2, %o2[1] : !llvm.struct<(i32, struct<(i32, ptr)>, ptr)>
  %o4 = llvm.insertvalue %three, %o3[1, 0] : !llvm.struct<(i32, struct<(i32, ptr)>, ptr)>
  llvm.return %o4 : !llvm.struct<(i32, struct<(i32, ptr)>, ptr)>
}
"#;
    let mut ds = Dialects::new();
    ds.add(mlirformat::dialects::llvm::LlvmDialect::all());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let o = ObjectBuilder::new().build(&crate::test_exec(), Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: ssa.cfg().top() }, &LE64).unwrap();
    let s = o.sections.iter().find(|s| s.name == ".rodata").unwrap();
    let mut want = [0u8; 32];
    (want[0], want[8]) = (1, 3);
    assert_eq!(s.data, want);
    assert_eq!(s.relocs.iter().map(|r| r.insn).collect::<Vec<_>>(), [24, 16]);
}

/// 相对偏移表：`trunc (sub (ptrtoint @x), (ptrtoint @表)) to i32` 成一条 32 位的 PC 相对重定位，addend 是这一格在表里的偏移
/// （链接时算出来正好是「x − 表头」）；没有绝对地址，位置无关时也留在 .rodata
#[test]
fn relative_offset_table() {
    let cell = |n: &str, sym: &str| format!("  %p{n} = llvm.mlir.addressof @{sym} : !llvm.ptr\n  %t{n} = llvm.mlir.addressof @tab : !llvm.ptr\n  %a{n} = llvm.ptrtoint %p{n} : !llvm.ptr to i64\n  %b{n} = llvm.ptrtoint %t{n} : !llvm.ptr to i64\n  %d{n} = llvm.sub %a{n}, %b{n} : i64\n  %c{n} = llvm.trunc %d{n} : i64 to i32\n");
    let src = format!(
        "llvm.mlir.global private constant @x(7 : i32) : i32\nllvm.mlir.global private constant @y(9 : i32) : i32\nllvm.mlir.global private constant @tab() : !llvm.array<3 x i32> {{\n  %z = llvm.mlir.zero : !llvm.array<3 x i32>\n{}{}  %i0 = llvm.insertvalue %c0, %z[0] : !llvm.array<3 x i32>\n  %i1 = llvm.insertvalue %c2, %i0[2] : !llvm.array<3 x i32>\n  llvm.return %i1 : !llvm.array<3 x i32>\n}}\n",
        cell("0", "x"),
        cell("2", "y")
    );
    let mut ds = Dialects::new();
    ds.add(mlirformat::dialects::llvm::LlvmDialect::all());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), &src).unwrap();
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let o = ObjectBuilder::new().build(&crate::test_exec(), Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: ssa.cfg().top() }, &LE64).unwrap();
    let s = o.sections.iter().find(|s| s.relocs.len() == 2).unwrap();
    assert!(s.name.starts_with(".rodata"), "{}", s.name);
    let base = s.relocs[0].insn;
    assert_eq!(s.relocs.iter().map(|r| (r.insn - base, r.len, r.addend, r.fixup == mlirformat::FixupKind::PREL32)).collect::<Vec<_>>(), [(0, 4, 0, true), (8, 4, 8, true)]);
}

/// 地址之差只认减去本全局量自己的；减别的符号报错，不悄悄出错的数据
#[test]
fn relative_offset_to_other_base_rejected() {
    let src = "llvm.mlir.global private constant @x(7 : i32) : i32\nllvm.mlir.global private constant @y(9 : i32) : i32\nllvm.mlir.global private constant @tab() : i32 {\n  %p = llvm.mlir.addressof @x : !llvm.ptr\n  %q = llvm.mlir.addressof @y : !llvm.ptr\n  %a = llvm.ptrtoint %p : !llvm.ptr to i64\n  %b = llvm.ptrtoint %q : !llvm.ptr to i64\n  %d = llvm.sub %a, %b : i64\n  %c = llvm.trunc %d : i64 to i32\n  llvm.return %c : i32\n}\n";
    let mut ds = Dialects::new();
    ds.add(mlirformat::dialects::llvm::LlvmDialect::all());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
    let ssa = StaticSingleAssignment::new(&mut cfg);
    assert!(ObjectBuilder::new().build(&crate::test_exec(), Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: ssa.cfg().top() }, &LE64).is_err());
}

/// 只有 `llvm.mlir.global` 的模块编出的 `.rodata`；编不出为 `None`
fn llvm_rodata(src: &str, layout: &Layout) -> Option<Vec<u8>> {
    let mut ds = Dialects::new();
    ds.add(mlirformat::dialects::llvm::LlvmDialect::all());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let o = ObjectBuilder::new().build(&crate::test_exec(), Module { dialects: &ds, ctx: &ctx, ssa: &ssa, body: ssa.cfg().top() }, layout).ok()?;
    o.sections.into_iter().find(|s| s.name == ".rodata").map(|s| s.data)
}

/// 字符串按字节写出：转义、引号、不合 UTF-8 的字节、多字节字符都原样；长度与类型不符时报错
#[test]
fn string_bytes() {
    let global = |n: usize| std::format!(r#"llvm.mlir.global private constant @s("a\22\5C\0A\00\FF\80é\22") : !llvm.array<{n} x i8>"#);
    assert_eq!(llvm_rodata(&global(10), &LE64).unwrap(), b"a\"\\\n\0\xFF\x80\xC3\xA9\"");
    assert!(llvm_rodata(&global(9), &LE64).is_none());
}

/// 标量初值按类型的格式与字节序编码
#[test]
fn scalar_bytes() {
    let be = Layout { big_endian: true, ..LE64 };
    for (init, ty, want) in [
        ("1.0 : bf16", "bf16", &[0x80, 0x3F][..]),
        ("1.0 : f16", "f16", &[0x00, 0x3C]),
        ("-2.5 : f32", "f32", &(-2.5f32).to_le_bytes()),
        ("0.1 : f64", "f64", &0.1f64.to_le_bytes()),
        ("true", "i1", &[1]),
        ("-2 : i16", "i16", &[0xFE, 0xFF]),
        ("-3 : i128", "i128", &(-3i128).to_le_bytes()),
        ("170141183460469231731687303715884105727 : i128", "i128", &i128::MAX.to_le_bytes()),
    ] {
        let src = std::format!("llvm.mlir.global private constant @x({init}) : {ty}");
        assert_eq!(llvm_rodata(&src, &LE64).unwrap(), want, "{src}");
        assert_eq!(llvm_rodata(&src, &be).unwrap(), want.iter().rev().copied().collect::<Vec<_>>(), "{src}");
    }
}

/// `i1` 每个元素一字节，多到存成十六进制块时也一样；`index` 按目标的指针宽，与块里的 8 字节无关
#[test]
fn bool_and_index_elements() {
    let le32 = Layout { ptr_bytes: 4, ..LE64 };
    let many = |n: usize, f: &dyn Fn(usize) -> std::string::String| (0..n).map(f).collect::<Vec<_>>().join(", ");
    for n in [4, 200] {
        let bools = std::format!("memref.global constant @b : memref<{n}xi1> = dense<[{}]>", many(n, &|i| (i % 3 == 0).to_string()));
        assert_eq!(build(&bools, &LE64).sections[1].data, (0..n).map(|i| u8::from(i % 3 == 0)).collect::<Vec<_>>());
        let index = std::format!("memref.global constant @i : memref<{n}xindex> = dense<[{}]>", many(n, &|i| i.to_string()));
        assert_eq!(build(&index, &le32).sections[1].data, (0..n as u32).flat_map(u32::to_le_bytes).collect::<Vec<_>>());
    }
}
