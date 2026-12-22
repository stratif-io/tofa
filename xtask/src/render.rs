use clap::{Arg, Command};

pub fn render_help_block(cmd: &Command) -> String {
    let usage = cmd
        .clone()
        .bin_name(format!("tofa {}", cmd.get_name()))
        .render_usage()
        .to_string();
    let synopsis = usage.trim_start_matches("Usage: ");
    let mut out = format!("**Synopsis**\n\n```\n{synopsis}\n```\n");

    // `--help` is on every command, and overview.md describes the global options.
    let rows: String = cmd
        .get_arguments()
        .filter(|arg| !arg.is_global_set())
        .map(|arg| {
            let help = arg.get_help().map(ToString::to_string).unwrap_or_default();
            format!("| `{}` | {help} |\n", render_arg(arg))
        })
        .collect();
    if !rows.is_empty() {
        out.push_str("\n**Options**\n\n| Option | Description |\n|---|---|\n");
        out.push_str(&rows);
    }
    out
}

/// `<FILE>`, `--copy` or `--name <NAME>`.
fn render_arg(arg: &Arg) -> String {
    let flag = arg.get_long().map(|long| format!("--{long}"));
    let value = arg
        .get_action()
        .takes_values()
        .then(|| match arg.get_value_names() {
            Some([name, ..]) => format!("<{name}>"),
            _ => format!("<{}>", arg.get_id().as_str().to_uppercase()),
        });
    [flag, value]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn replace_block(content: &str, new_inner: &str) -> String {
    const BEGIN: &str = "<!-- BEGIN auto:help -->";
    const END: &str = "<!-- END auto:help -->";
    if let Some(b) = content.find(BEGIN) {
        let begin_end = b + BEGIN.len();
        if let Some(rel) = content[begin_end..].find(END) {
            let e = begin_end + rel;
            let before = &content[..begin_end];
            let after = &content[e..];
            return format!("{before}\n{new_inner}\n{after}");
        }
    }
    // Markers missing: append after first H1, or at end.
    let mut out = String::new();
    let mut inserted = false;
    for line in content.lines() {
        out.push_str(line);
        out.push('\n');
        if !inserted && line.starts_with("# ") {
            out.push_str(&format!("\n{BEGIN}\n{new_inner}\n{END}\n"));
            inserted = true;
        }
    }
    if !inserted {
        out.push_str(&format!("\n{BEGIN}\n{new_inner}\n{END}\n"));
    }
    out
}

pub fn scaffold_page(cmd_name: &str, help_block: &str) -> String {
    format!(
        "<!-- title: tofa {cmd_name}: fill in -->\n\
         <!-- description: Fill in. -->\n\n\
         # tofa {cmd_name}\n\n\
         _Brief intent — fill in._\n\n\
         <!-- BEGIN auto:help -->\n{help_block}\n<!-- END auto:help -->\n\n\
         ## Examples\n\n_TBD — fill in._\n\n\
         ## Notes\n\n_TBD — fill in._\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::ArgAction;

    #[test]
    fn synopsis_for_command_with_no_args() {
        let cmd = Command::new("rekey");
        let out = render_help_block(&cmd);
        assert!(out.contains("**Synopsis**"));
        assert!(out.contains("tofa rekey"));
        assert!(!out.contains("**Options**"));
    }

    #[test]
    fn every_option_is_described() {
        let cmd = Command::new("add")
            .arg(
                Arg::new("name")
                    .long("name")
                    .value_name("NAME")
                    .help("Account name"),
            )
            .arg(
                Arg::new("secret")
                    .long("secret")
                    .value_name("BASE32")
                    .help("TOTP secret"),
            );
        let out = render_help_block(&cmd);
        assert!(out.contains("**Options**"));
        assert!(out.contains("| `--name <NAME>` | Account name |"));
        assert!(out.contains("| `--secret <BASE32>` | TOTP secret |"));
        assert!(out.contains("tofa add [OPTIONS]"));
    }

    #[test]
    fn the_synopsis_is_the_one_that_help_prints() {
        let cmd = Command::new("code")
            .arg(Arg::new("name").value_name("NAME").required(true))
            .arg(Arg::new("copy").long("copy").action(ArgAction::SetTrue));
        assert!(render_help_block(&cmd).contains("```\ntofa code [OPTIONS] <NAME>\n```"));
    }

    #[test]
    fn an_argument_without_a_flag_is_described_too() {
        let cmd = Command::new("import").arg(
            Arg::new("file")
                .value_name("FILE")
                .required(true)
                .help("What to import"),
        );
        assert!(render_help_block(&cmd).contains("| `<FILE>` | What to import |"));
    }

    #[test]
    fn a_switch_is_shown_without_a_value() {
        let cmd = Command::new("code").arg(
            Arg::new("copy")
                .long("copy")
                .value_name("COPY")
                .action(ArgAction::SetTrue)
                .help("Copy it"),
        );
        assert!(render_help_block(&cmd).contains("| `--copy` | Copy it |"));
    }

    #[test]
    fn global_options_are_left_out() {
        let cmd = Command::new("list").arg(
            Arg::new("vault")
                .long("vault")
                .global(true)
                .help("Vault path"),
        );
        let out = render_help_block(&cmd);
        assert!(!out.contains("--vault"));
        assert!(!out.contains("**Options**"));
    }

    #[test]
    fn replace_block_swaps_inner_content() {
        let before = "# tofa add\n\nIntent.\n\n<!-- BEGIN auto:help -->\nold\n<!-- END auto:help -->\n\n## Examples\n\nstuff\n";
        let new = "NEW BLOCK";
        let after = replace_block(before, new);
        assert!(after.contains("Intent."));
        assert!(after.contains("## Examples"));
        assert!(after.contains("stuff"));
        assert!(after.contains("<!-- BEGIN auto:help -->\nNEW BLOCK\n<!-- END auto:help -->"));
        assert!(!after.contains("\nold\n"));
    }

    #[test]
    fn replace_block_inserts_after_h1_when_markers_absent() {
        let before = "# tofa add\n\nSome prose.\n";
        let after = replace_block(before, "INNER");
        assert!(after.contains("# tofa add"));
        assert!(after.contains("<!-- BEGIN auto:help -->"));
        assert!(after.contains("INNER"));
        assert!(after.contains("<!-- END auto:help -->"));
        assert!(after.contains("Some prose."));
    }

    #[test]
    fn replace_block_anchors_end_search_after_begin() {
        // A literal mention of the END marker in prose appears before the real block.
        let before = "# tofa add\n\n<!-- END auto:help --> (mentioned in prose)\n\n<!-- BEGIN auto:help -->\nold\n<!-- END auto:help -->\n\nTrailing.\n";
        let after = replace_block(before, "NEW");
        // The block is correctly replaced
        assert!(after.contains("<!-- BEGIN auto:help -->\nNEW\n<!-- END auto:help -->"));
        // The prose mentioning END is preserved (not slurped into the slice)
        assert!(after.contains("(mentioned in prose)"));
        // Trailing content survives
        assert!(after.contains("Trailing."));
        // Old inner content is gone
        assert!(!after.contains("\nold\n"));
    }

    #[test]
    fn scaffold_page_includes_all_required_sections() {
        let out = scaffold_page("add", "BLOCK");
        assert!(out.starts_with(
            "<!-- title: tofa add: fill in -->\n<!-- description: Fill in. -->\n\n# tofa add\n"
        ));
        assert!(out.contains("<!-- BEGIN auto:help -->\nBLOCK\n<!-- END auto:help -->"));
        assert!(out.contains("## Examples"));
        assert!(out.contains("## Notes"));
    }
}
