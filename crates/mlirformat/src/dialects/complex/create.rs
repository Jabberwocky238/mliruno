use super::*;

#[mlir::op(
    "complex.create",
    format = "$real `,` $imaginary attr-dict `:` type($complex)",
    results(complex),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [
        K::Float,
        K::Float
    ]),
    types(
        "real" = Tp::AnyFloat,
        "imaginary" = Tp::AnyFloat,
        "complex" = Tp::Complex
    ),
    matches(
        "all of {real, imaginary} have same type" = Same(
            What::Type,
            &[
                "real",
                "imaginary"
            ]
        ),
        "complex element type matches real operand type" = With(
            "complex",
            "real",
            Xf::Elem
        ),
        "complex element type matches imaginary operand type" = With(
            "complex",
            "imaginary",
            Xf::Elem
        )
    )
)]
pub struct CreateOp<'a> {
    #[slot(elem)]
    pub real: ValueId,
    #[slot(elem)]
    pub imaginary: ValueId,
    #[dtype(el = complex)]
    pub elem: Type<'a>,
    pub complex: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept create_accept_0 {
            input: r#"func.func @create_complex(%real: f32, %imag: f32) -> complex<f32> {
  %0 = complex.create %real, %imag : complex<f32>
  return %0 : complex<f32>
}
"#,
            custom: r#"module {
  func.func @create_complex(%arg0: f32, %arg1: f32) -> complex<f32> {
    %0 = complex.create %arg0, %arg1 : complex<f32>
    return %0 : complex<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> complex<f32>, sym_name = "create_complex"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "complex.create"(%arg0, %arg1) : (f32, f32) -> complex<f32>
    "func.return"(%0) : (complex<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept create_accept_1 {
            input: r#"func.func @aligned_promote_fill_complex(%arg0: memref<?x?xcomplex<f32>, strided<[?, 1], offset: ?>>) {
  %c2000 = arith.constant 2000 : index
  %c4000 = arith.constant 4000 : index
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %cf = arith.constant 1.0 : f32
  %cc = complex.create %cf, %cf : complex<f32>
  %3 = memref.subview %arg0[%c0, %c0][%c2000, %c4000][%c1, %c1] :
         memref<?x?xcomplex<f32>, strided<[?, 1], offset: ?>> to memref<?x?xcomplex<f32>, strided<[?, ?], offset: ?>>
  linalg.fill ins(%cc : complex<f32>)
             outs(%3 : memref<?x?xcomplex<f32>, strided<[?, ?], offset: ?>>)
  return
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op) {
    %0 = transform.structured.match ops{["linalg.fill"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.promote %0 { operands_to_promote = [1], use_full_tile_buffers = [false, true], alignment = 32} : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @aligned_promote_fill_complex(%arg0: memref<?x?xcomplex<f32>, strided<[?, 1], offset: ?>>) {
    %c2000 = arith.constant 2000 : index
    %c4000 = arith.constant 4000 : index
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %cst = arith.constant 1.000000e+00 : f32
    %0 = complex.create %cst, %cst : complex<f32>
    %subview = memref.subview %arg0[%c0, %c0] [%c2000, %c4000] [%c1, %c1] : memref<?x?xcomplex<f32>, strided<[?, 1], offset: ?>> to memref<?x?xcomplex<f32>, strided<[?, ?], offset: ?>>
    linalg.fill ins(%0 : complex<f32>) outs(%subview : memref<?x?xcomplex<f32>, strided<[?, ?], offset: ?>>)
    return
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
      %0 = transform.structured.match ops{["linalg.fill"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.promote %0 {alignment = 32 : i64, operands_to_promote = [1], use_full_tile_buffers = [false, true]} : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xcomplex<f32>, strided<[?, 1], offset: ?>>) -> (), sym_name = "aligned_promote_fill_complex"}> ({
  ^bb0(%arg1: memref<?x?xcomplex<f32>, strided<[?, 1], offset: ?>>):
    %2 = "arith.constant"() <{value = 2000 : index}> : () -> index
    %3 = "arith.constant"() <{value = 4000 : index}> : () -> index
    %4 = "arith.constant"() <{value = 0 : index}> : () -> index
    %5 = "arith.constant"() <{value = 1 : index}> : () -> index
    %6 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %7 = "complex.create"(%6, %6) : (f32, f32) -> complex<f32>
    %8 = "memref.subview"(%arg1, %4, %4, %2, %3, %5, %5) <{operandSegmentSizes = array<i32: 1, 2, 2, 2>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808>, static_sizes = array<i64: -9223372036854775808, -9223372036854775808>, static_strides = array<i64: -9223372036854775808, -9223372036854775808>}> : (memref<?x?xcomplex<f32>, strided<[?, 1], offset: ?>>, index, index, index, index, index, index) -> memref<?x?xcomplex<f32>, strided<[?, ?], offset: ?>>
    "linalg.fill"(%7, %8) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: complex<f32>, %arg3: complex<f32>):
      "linalg.yield"(%arg2) : (complex<f32>) -> ()
    }) : (complex<f32>, memref<?x?xcomplex<f32>, strided<[?, ?], offset: ?>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.fill"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.structured.promote"(%0) <{alignment = 32 : i64, operands_to_promote = [1], use_full_tile_buffers = [false, true]}> : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept create_accept_2 {
            input: r#"func.func @ops(%f: f32) {
  %cst_f64 = complex.constant [0.1, -1.0] : complex<f64>

  %cst_f32 = complex.constant [0.1 : f32, -1.0 : f32] : complex<f32>

  %cst_i1 = complex.constant [1 : i1, 0 : i1] : complex<i1>

  %complex = complex.create %f, %f : complex<f32>

  %real = complex.re %complex : complex<f32>

  %imag = complex.im %complex : complex<f32>

  %abs = complex.abs %complex : complex<f32>

  %sum = complex.add %complex, %complex : complex<f32>

  %cos = complex.cos %complex : complex<f32>

  %div = complex.div %complex, %complex : complex<f32>

  %eq = complex.eq %complex, %complex : complex<f32>

  %exp = complex.exp %complex : complex<f32>

  %expm1 = complex.expm1 %complex : complex<f32>

  %log = complex.log %complex : complex<f32>

  %log1p = complex.log1p %complex : complex<f32>

  %prod = complex.mul %complex, %complex : complex<f32>

  %neg = complex.neg %complex : complex<f32>

  %neq = complex.neq %complex, %complex : complex<f32>

  %sign = complex.sign %complex : complex<f32>

  %sin = complex.sin %complex : complex<f32>

  %diff = complex.sub %complex, %complex : complex<f32>

  %tanh = complex.tanh %complex : complex<f32>

  %pow = complex.pow %complex, %complex : complex<f32>

  %sqrt = complex.sqrt %complex : complex<f32>

  %rsqrt = complex.rsqrt %complex : complex<f32>

  %atan2 = complex.atan2 %complex, %complex : complex<f32>

  %tan = complex.tan %complex : complex<f32>

  %i64 = complex.bitcast %complex : complex<f32> to i64

  return
}
"#,
            custom: r#"module {
  func.func @ops(%arg0: f32) {
    %cst = complex.constant [1.000000e-01, -1.000000e+00] : complex<f64>
    %cst_0 = complex.constant [1.000000e-01 : f32, -1.000000e+00 : f32] : complex<f32>
    %cst_1 = complex.constant [true, false] : complex<i1>
    %0 = complex.create %arg0, %arg0 : complex<f32>
    %1 = complex.re %0 : complex<f32>
    %2 = complex.im %0 : complex<f32>
    %3 = complex.abs %0 : complex<f32>
    %4 = complex.add %0, %0 : complex<f32>
    %5 = complex.cos %0 : complex<f32>
    %6 = complex.div %0, %0 : complex<f32>
    %7 = complex.eq %0, %0 : complex<f32>
    %8 = complex.exp %0 : complex<f32>
    %9 = complex.expm1 %0 : complex<f32>
    %10 = complex.log %0 : complex<f32>
    %11 = complex.log1p %0 : complex<f32>
    %12 = complex.mul %0, %0 : complex<f32>
    %13 = complex.neg %0 : complex<f32>
    %14 = complex.neq %0, %0 : complex<f32>
    %15 = complex.sign %0 : complex<f32>
    %16 = complex.sin %0 : complex<f32>
    %17 = complex.sub %0, %0 : complex<f32>
    %18 = complex.tanh %0 : complex<f32>
    %19 = complex.pow %0, %0 : complex<f32>
    %20 = complex.sqrt %0 : complex<f32>
    %21 = complex.rsqrt %0 : complex<f32>
    %22 = complex.atan2 %0, %0 : complex<f32>
    %23 = complex.tan %0 : complex<f32>
    %24 = complex.bitcast %0 : complex<f32> to i64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "ops"}> ({
  ^bb0(%arg0: f32):
    %0 = "complex.constant"() <{value = [1.000000e-01, -1.000000e+00]}> : () -> complex<f64>
    %1 = "complex.constant"() <{value = [1.000000e-01 : f32, -1.000000e+00 : f32]}> : () -> complex<f32>
    %2 = "complex.constant"() <{value = [true, false]}> : () -> complex<i1>
    %3 = "complex.create"(%arg0, %arg0) : (f32, f32) -> complex<f32>
    %4 = "complex.re"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    %5 = "complex.im"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    %6 = "complex.abs"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    %7 = "complex.add"(%3, %3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    %8 = "complex.cos"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %9 = "complex.div"(%3, %3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    %10 = "complex.eq"(%3, %3) : (complex<f32>, complex<f32>) -> i1
    %11 = "complex.exp"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %12 = "complex.expm1"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %13 = "complex.log"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %14 = "complex.log1p"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %15 = "complex.mul"(%3, %3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    %16 = "complex.neg"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %17 = "complex.neq"(%3, %3) : (complex<f32>, complex<f32>) -> i1
    %18 = "complex.sign"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %19 = "complex.sin"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %20 = "complex.sub"(%3, %3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    %21 = "complex.tanh"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %22 = "complex.pow"(%3, %3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    %23 = "complex.sqrt"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %24 = "complex.rsqrt"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %25 = "complex.atan2"(%3, %3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
    %26 = "complex.tan"(%3) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    %27 = "complex.bitcast"(%3) : (complex<f32>) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
