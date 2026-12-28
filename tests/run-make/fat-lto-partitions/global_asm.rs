#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
std::arch::global_asm!(
    ".globl rust_global_asm_fn",
    ".type rust_global_asm_fn, %function",
    "rust_global_asm_fn:",
    "ret",
);

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
extern "C" {
    fn rust_global_asm_fn();
}

#[inline(never)]
fn value() -> u32 {
    let mut v = 7;
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    unsafe {
        rust_global_asm_fn();
        v += 1;
    }
    v
}

fn main() {
    println!("{}", value());
}
