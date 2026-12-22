use crate::cli::{unlock, CliResult};
use crate::theme::ansi::Paint;
use clap::Args;
use std::path::PathBuf;
use tofa_core::totp::{format_code, generate_code_now, seconds_remaining_now};
use tofa_core::VaultEntry;
use unicode_width::UnicodeWidthStr;

#[derive(Args)]
pub struct ListArgs {
    /// Also display current codes and time remaining
    #[arg(long)]
    pub codes: bool,
}

pub fn run(args: ListArgs, vault_path: PathBuf) -> CliResult {
    let (vault, _) = unlock(&vault_path)?;
    if args.codes {
        print_table(vault.entries());
    } else {
        let paint = Paint::stdout();
        for entry in vault.entries() {
            println!("{}  {}", paint.muted(&entry.id), entry.name);
        }
    }
    Ok(())
}

const TITLES: [&str; 4] = ["id", "name", "code", "expires"];

fn print_table(entries: &[VaultEntry]) {
    let paint = Paint::stdout();
    let rows: Vec<(u64, [String; 4])> = entries.iter().map(row).collect();
    let widths: [usize; 4] = std::array::from_fn(|column| {
        let cells = rows.iter().map(|(_, cells)| cells[column].width());
        cells.chain([TITLES[column].width()]).max().unwrap_or(0)
    });
    let line = |left: &str, middle: &str, right: &str| {
        let dashes = widths.map(|width| "─".repeat(width + 2));
        paint.frame(format!("{left}{}{right}", dashes.join(middle)))
    };
    // Padded before being coloured: a colour takes room in the text, not on screen.
    let cells = |cells: &[String; 4], colour: &dyn Fn(usize, String) -> String| {
        let bar = paint.frame("│");
        let padded = (0..4).map(|column| {
            let padding = " ".repeat(widths[column] - cells[column].width());
            let cell = colour(column, format!("{}{padding}", cells[column]));
            format!("{bar} {cell} ")
        });
        format!("{}{bar}", padded.collect::<String>())
    };

    println!("{}", line("┌", "┬", "┐"));
    println!(
        "{}",
        cells(&TITLES.map(String::from), &|_, title| paint.muted(title))
    );
    println!("{}", line("├", "┼", "┤"));
    for (seconds, row) in &rows {
        let colour = |column, cell| match column {
            0 => paint.muted(cell),
            1 => cell,
            2 => paint.brand(cell),
            _ => paint.timer(*seconds, cell),
        };
        println!("{}", cells(row, &colour));
    }
    println!("{}", line("└", "┴", "┘"));
}

fn row(entry: &VaultEntry) -> (u64, [String; 4]) {
    let seconds = seconds_remaining_now(entry);
    let code = generate_code_now(entry).unwrap_or_else(|_| "------".into());
    let cells = [
        entry.id.clone(),
        entry.name.clone(),
        format_code(&code),
        format!("{seconds}s"),
    ];
    (seconds, cells)
}
