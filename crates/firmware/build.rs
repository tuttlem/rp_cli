use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

fn main() {
    if let Err(err) = run() {
        eprintln!("build script failed: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let out_dir = std::env::var_os("OUT_DIR")
        .ok_or_else(|| "OUT_DIR environment variable missing".to_string())?;
    let out = PathBuf::from(out_dir);
    println!("cargo:rustc-link-search={}", out.display());

    let memory_x = include_bytes!("memory.x");
    let mut f = File::create(out.join("memory.x"))
        .map_err(|err| format!("failed to create memory.x: {err}"))?;
    f.write_all(memory_x)
        .map_err(|err| format!("failed to write memory.x: {err}"))?;
    println!("cargo:rerun-if-changed=memory.x");

    let rp235x_riscv_x = include_bytes!("rp235x_riscv.x");
    let mut f = File::create(out.join("rp235x_riscv.x"))
        .map_err(|err| format!("failed to create rp235x_riscv.x: {err}"))?;
    f.write_all(rp235x_riscv_x)
        .map_err(|err| format!("failed to write rp235x_riscv.x: {err}"))?;
    println!("cargo:rerun-if-changed=rp235x_riscv.x");

    println!("cargo:rerun-if-changed=build.rs");
    Ok(())
}
