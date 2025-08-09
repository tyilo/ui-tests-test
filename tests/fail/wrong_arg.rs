//@normalize-stderr-test: "/[^ ]*/src/lib.rs" -> "../src/lib.rs"

use ui_tests_test::foo;

#[allow(unused)]
fn bar() {
    foo(1i32);
}
