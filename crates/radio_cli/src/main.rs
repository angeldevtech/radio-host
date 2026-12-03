mod app;
mod baseline;
mod import_script;
mod input;
mod package;
mod render;
mod retouch;
mod scan;

fn main() -> std::process::ExitCode {
    app::run()
}
