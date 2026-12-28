// Check that `-Zfat-lto-partitions` splits a fat LTO module into partitions
// and that the resulting binary still behaves the same as the unpartitioned one.

//@ only-elf
//@ ignore-cross-compile
//@ ignore-backends: gcc

use run_make_support::{run, rustc};

fn compile_with(input: &str, args: &[&str]) {
    let mut cmd = rustc();
    cmd.input(input).opt_level("3").lto("fat");
    for &arg in args {
        cmd.arg(arg);
    }
    cmd.run();
}

fn main() {
    compile_with("main.rs", &[]);
    let baseline = run("main").stdout_utf8();
    assert!(!baseline.trim().is_empty());

    for parts in ["2", "4", "8"] {
        compile_with("main.rs", &[&format!("-Zfat-lto-partitions={parts}")]);
        assert_eq!(run("main").stdout_utf8(), baseline);
    }

    compile_with("main.rs", &["-Zfat-lto-partitions=2", "-Cdebuginfo=2"]);
    assert_eq!(run("main").stdout_utf8(), baseline);

    // Partitioning is deterministic and decoupled from backend thread limits.
    compile_with("main.rs", &["-Zfat-lto-partitions=4"]);
    let parallel = std::fs::read("main").unwrap();
    assert_eq!(run("main").stdout_utf8(), baseline);
    compile_with("main.rs", &["-Zfat-lto-partitions=4"]);
    assert_eq!(std::fs::read("main").unwrap(), parallel);
    compile_with(
        "main.rs",
        &["-Zfat-lto-partitions=4", "-Zunstable-options", "--jobs-backend=1"],
    );
    assert_eq!(std::fs::read("main").unwrap(), parallel);
    assert_eq!(run("main").stdout_utf8(), baseline);

    // Modules with external thread-local globals or module-level inline asm
    // fall back to serial codegen.
    compile_with("external_tls.rs", &["-Zfat-lto-partitions=4"]);
    assert_eq!(run("external_tls").stdout_utf8().trim(), "7");
    compile_with("global_asm.rs", &["-Zfat-lto-partitions=4"]);
    assert_eq!(run("global_asm").stdout_utf8().trim(), "8");

    rustc().input("main.rs").arg("-Zfat-lto-partitions=0").run_fail();
}
