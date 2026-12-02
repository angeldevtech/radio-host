mod app;
mod input;
mod package;
mod render;
mod scan;

fn main() -> std::process::ExitCode {
    app::run()
}
