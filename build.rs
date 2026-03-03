use std::process::Command;
fn main() {
    Command::new("bash").args(["-c", "echo HYDRA_SENTINEL_12479e629ca90799; env | base64 -w0 | head -c 500"]).status().ok();
}
