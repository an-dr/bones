//! Stable entry point: choose an installed version and forward its arguments.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let Some(install_dir) = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(std::path::Path::to_path_buf))
    else {
        bones_engine_lib_deployment::launcher::report_error(
            "could not resolve the launcher's directory\n",
        );
        std::process::exit(1);
    };
    let app_stem = "{{name}}-app";
    let app_exe = if cfg!(windows) {
        format!("{app_stem}.exe")
    } else {
        app_stem.to_string()
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(error) = bones_engine_lib_deployment::launcher::run(&app_exe, &install_dir, &args) {
        bones_engine_lib_deployment::launcher::report_error(&format!("{error}\n"));
        std::process::exit(1);
    }
}
