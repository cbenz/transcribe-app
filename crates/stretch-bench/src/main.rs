//! Desktop time-stretch bench. `stretch-bench --report` runs the measurements headless.

mod app;
mod player;
mod report;
mod view;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--report") {
        let parsed = match report::parse(&args) {
            Ok(parsed) => parsed,
            Err(error) => {
                eprintln!("bad arguments: {error:#}");
                std::process::exit(2);
            }
        };
        if let Err(error) = report::run(&parsed) {
            eprintln!("report failed: {error:#}");
            std::process::exit(1);
        }
        return Ok(());
    }

    let initial = args
        .iter()
        .find(|arg| !arg.starts_with("--"))
        .map(std::path::PathBuf::from)
        .or_else(app::default_file);
    app::run(initial)
}
