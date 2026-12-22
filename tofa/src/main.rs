use clap::Parser;
use std::time::Duration;
use tofa_core::memory::Erasing;

#[global_allocator]
static ALLOCATOR: Erasing = Erasing(std::alloc::System);

fn main() {
    #[cfg(target_os = "linux")]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == tofa::clipboard::HOLD)
    {
        let held = tofa::clipboard::hold();
        std::process::exit(i32::from(held.is_err()));
    }

    let report = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        if !tofa_core::qr::recovers_from(panic) {
            report(panic);
        }
    }));

    let cli = tofa::cli::Cli::parse();
    let outcome = match cli.command {
        None => {
            let lock_after = (cli.lock_after > 0).then_some(Duration::from_secs(cli.lock_after));
            tofa::tui::run(tofa::cli::resolve_vault_path(cli.vault), lock_after).map_err(Into::into)
        }
        Some(command) => tofa::cli::dispatch(command, cli.vault),
    };
    if let Err(e) = outcome {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
