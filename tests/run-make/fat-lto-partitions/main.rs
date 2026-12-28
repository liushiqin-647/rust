use std::hint::black_box;

#[used]
static USED_DATA: [u8; 4] = [1, 2, 3, 4];

static mut COUNTER: u32 = 0;

std::thread_local! {
    static TLS: std::cell::Cell<u32> = const { std::cell::Cell::new(7) };
}

#[inline(never)]
fn add(a: u32, b: u32) -> u32 {
    black_box(a).wrapping_add(black_box(b))
}

#[inline(never)]
fn mul(a: u32, b: u32) -> u32 {
    black_box(a).wrapping_mul(black_box(b))
}

#[inline(never)]
fn mix(a: u32) -> u32 {
    add(mul(a, 3), a ^ 0x5a5a).rotate_left(a % 31)
}

#[inline(never)]
fn init_global(v: u32) {
    unsafe {
        COUNTER = v;
    }
}

#[inline(never)]
fn read_global() -> u32 {
    unsafe { COUNTER }
}

#[inline(never)]
fn tls_value() -> u32 {
    TLS.with(|cell| cell.get())
}

fn main() {
    init_global(black_box(11));
    let value = mix(black_box(5)) ^ read_global() ^ tls_value() ^ USED_DATA[2] as u32;
    println!("{value}");
}
