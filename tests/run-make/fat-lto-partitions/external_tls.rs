#![feature(thread_local)]

#[thread_local]
#[no_mangle]
pub static EXTERNAL_TLS: u32 = 7;

#[inline(never)]
fn read_external_tls() -> u32 {
    EXTERNAL_TLS
}

fn main() {
    println!("{}", read_external_tls());
}
