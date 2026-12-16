//! Headless TextureWaraq command line. Never opens a window. See the library crate for the commands.
#![forbid(unsafe_code)]

mod licence_lock;

/// The command-line program: a thin shell around [`texturewaraq_cli::run`], behind the licence lock.
fn main() {
    // `args_os`, not `args`: a non-Unicode argument must reach clap, not panic before anything is printed.
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    if let Some(message) = licence_lock::refusal(&args) {
        eprintln!("{message}");
        std::process::exit(licence_lock::REFUSED);
    }
    let code = texturewaraq_cli::run(args, &mut std::io::stdout(), &mut std::io::stderr());
    std::process::exit(code);
}
