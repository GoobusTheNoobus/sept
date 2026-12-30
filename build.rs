use std::process::Command;

fn main() {
    let status = Command::new("clang").arg("--version").status();

    match status {
        Ok(status) if status.success() => {}
        _ => panic!("clang is required to build sept. Please install LLVM/Clang."),
    }
}
