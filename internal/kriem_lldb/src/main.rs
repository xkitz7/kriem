use std::process::Command;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let status = Command::new("lldb").args(&args).status();
    match status {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(error) => {
            eprintln!("could not launch lldb: {error}");
            std::process::exit(1);
        }
    }
}
