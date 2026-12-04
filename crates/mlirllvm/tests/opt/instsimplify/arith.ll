define i32 @identities(i32 %x, i32 %y) {
entry:
  %a = add i32 %x, 0
  %b = sub i32 %a, 0
  %c = mul i32 %b, 1
  %d = and i32 %c, -1
  %e = or i32 %d, 0
  %f = xor i32 %e, 0
  %g = shl i32 %f, 0
  %h = lshr i32 %g, 0
  %i = ashr i32 %h, 0
  %j = udiv i32 %i, 1
  %k = sdiv i32 %j, 1
  %l = add i32 0, %k
  %m = mul i32 1, %l
  ret i32 %m
}

define i32 @self(i32 %x) {
entry:
  %a = sub i32 %x, %x
  %b = xor i32 %x, %x
  %c = and i32 %x, %x
  %d = or i32 %x, %x
  %e = udiv i32 %x, %x
  %f = urem i32 %x, %x
  %g = add i32 %a, %b
  %h = add i32 %g, %c
  %i = add i32 %h, %d
  %j = add i32 %i, %e
  %k = add i32 %j, %f
  ret i32 %k
}

define i32 @absorb(i32 %x) {
entry:
  %a = mul i32 %x, 0
  %b = and i32 %x, 0
  %c = or i32 %x, -1
  %d = shl i32 0, %x
  %e = udiv i32 0, %x
  %f = add i32 %a, %b
  %g = add i32 %f, %c
  %h = add i32 %g, %d
  %i = add i32 %h, %e
  ret i32 %i
}

define i32 @reassoc(i32 %x, i32 %y) {
entry:
  %s = sub i32 %x, %y
  %a = add i32 %s, %y
  %n = xor i32 %x, -1
  %b = add i32 %n, %x
  %c = and i32 %n, %x
  %o = or i32 %x, %y
  %d = and i32 %o, %x
  %p = add i32 %x, %y
  %e = sub i32 %p, %y
  %t = add i32 %a, %b
  %u = add i32 %t, %c
  %v = add i32 %u, %d
  %w = add i32 %v, %e
  ret i32 %w
}

define i32 @undefs(i32 %x) {
entry:
  %a = add i32 %x, undef
  %b = mul i32 %x, undef
  %c = and i32 %x, undef
  %d = or i32 %x, undef
  %e = udiv i32 %x, undef
  %f = shl i32 %x, 32
  %g = xor i32 %b, %c
  %h = or i32 %g, %d
  ret i32 %h
}

define i32 @dead(i32 %x, ptr %p) {
entry:
  %a = add i32 %x, 1
  %b = mul i32 %a, 3
  %l = load i32, ptr %p, align 4
  %v = load volatile i32, ptr %p, align 4
  ret i32 %x
}
