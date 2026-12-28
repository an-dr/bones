//! Snippets of Docs: Composing the kernel

use bones_engine::logging::Logger;
use bones_engine::tray::Tray;
use bones_engine::Kernel;

fn notes(logger: Logger, icon: Vec<u8>) -> bones_engine::Result<()> {
    // guide: chain
    Kernel::new()
        .window("Notes", 900, 600) // a window and the renderer that draws into it
        .ui() // desktop widgets
        .module(Tray::new(logger, icon, "Notes")) // any module, built in or yours
        .run()?; // the frame loop, until the window closes

    // guide: end
    Ok(())
}

mod hello {
    // guide: hello
    fn main() -> bones_engine::Result<()> {
        bones_engine::Kernel::new()
            .window("Hello", 800, 600)
            .ui()
            .run()
    }
    // guide: end
}

mod log_file {
    use std::path::Path;

    use bones_engine::Kernel;

    // guide: log-file
    use std::fs::File;
    use std::io::Write;
    use std::sync::{Arc, Mutex};

    use bones_engine::logging::{Level, LevelFilter, LogSink, Logger};

    struct LogFile(Mutex<File>);

    impl LogSink for LogFile {
        fn log(&self, level: Level, category: &str, message: &str) {
            if let Ok(mut file) = self.0.lock() {
                let _ = writeln!(file, "{level:?} {category}: {message}");
            }
        }
    }
    // guide: end

    fn compose(path: &Path) -> std::io::Result<Kernel> {
        // guide: logger
        // To the terminal, as without a logger of your own, and to the file.
        // The debug level is left out: an extension may log every frame in it.
        let file = LogFile(Mutex::new(File::create(path)?));
        let file = LevelFilter::new(Arc::new(file), Level::Info);
        let logger = Logger::default().tee(Arc::new(file));
        let kernel = Kernel::new().logger(logger); // modules find it as a service

        // guide: end
        Ok(kernel)
    }
}
