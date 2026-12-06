module {
}

// -----
module attributes {foo.attr = true} {
}

// -----
module {
}

// -----
module {
}

// -----
module @foo {
  module {
    module @bar attributes {foo.bar} {
    }
  }
}

// -----
module attributes {test.another_attribute = #dlti.dl_spec<>, test.random_attribute = #dlti.dl_spec<>} {
}

