mod app;
mod approve;
mod baseline;
mod content_edit;
mod import_script;
mod input;
mod package;
mod qc;
mod render;
mod retouch;
mod scan;
mod writer;

fn main() -> std::process::ExitCode {
    app::run()
}
