use std::{env, os::unix::process::CommandExt, process::Command};

fn main() {
    let tty = env::var("RP_CLI_TTY").unwrap_or_else(|_| "/dev/ttyACM0".to_owned());
    let error = Command::new("picocom")
        .args(["--echo", "-b", "115200", tty.as_str()])
        .exec();

    eprintln!("failed to exec picocom for {}: {}", tty, error);
    std::process::exit(1);
}
