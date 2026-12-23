//! What search engines read of the documentation: the title, the description and the one address
//! of each page, and the list of them all. mdBook describes every page as the book and gives no
//! address, so each page starts with two comments, and this puts them in place in the built book.

use anyhow::{bail, Context, Result};
use std::fs;
use std::path::Path;

const SITE: &str = "https://docs.tofa.stratif.io/";
const NAME: &str = "TOFA docs";
const PICTURE: &str = "https://tofa.stratif.io/og.png";
/// To search engines, the documentation is a site of its own, and its home page names it.
const HOME: &str = "<script type=\"application/ld+json\">\
     {\"@context\":\"https://schema.org\",\"@type\":\"WebSite\",\
     \"name\":\"TOFA docs\",\"url\":\"https://docs.tofa.stratif.io/\"}</script>\n";

pub fn finish(book: &Path) -> Result<()> {
    let mut sitemap = String::new();
    for name in names(&book.join("src"), "")? {
        let source = fs::read_to_string(book.join(format!("src/{name}.md")))?;
        let title = escaped(comment(&name, &source, "title")?);
        let description = escaped(comment(&name, &source, "description")?);
        // mdBook writes the first page twice, the second time as the home page.
        let (address, files, home) = match name.as_str() {
            "introduction" => (SITE.to_string(), vec!["introduction", "index"], HOME),
            _ => (format!("{SITE}{name}.html"), vec![name.as_str()], ""),
        };
        for file in files {
            let path = book.join(format!("dist/{file}.html"));
            let built = fs::read_to_string(&path)
                .with_context(|| format!("reading {}: is the book built?", path.display()))?;
            let title_tag = format!("<title>{title}</title>");
            let built = put(file, &built, "<title>", "</title>", &title_tag)?;
            let more = format!(
                "<meta name=\"description\" content=\"{description}\">\n\
                 <link rel=\"canonical\" href=\"{address}\">\n\
                 {home}\
                 <meta property=\"og:site_name\" content=\"{NAME}\">\n\
                 <meta property=\"og:title\" content=\"{title}\">\n\
                 <meta property=\"og:description\" content=\"{description}\">\n\
                 <meta property=\"og:url\" content=\"{address}\">\n\
                 <meta property=\"og:image\" content=\"{PICTURE}\">"
            );
            let built = put(file, &built, "<meta name=\"description\"", ">", &more)?;
            // The name of the book is on every page: as a title, search engines take it for theirs.
            let menu = format!("<div class=\"menu-title\">{NAME}</div>");
            let built = put(file, &built, "<h1 class=\"menu-title\">", "</h1>", &menu)?;
            fs::write(path, built)?;
        }
        sitemap.push_str(&format!("<url><loc>{address}</loc></url>\n"));
    }
    fs::write(
        book.join("dist/sitemap.xml"),
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{sitemap}</urlset>\n"
        ),
    )?;
    Ok(())
}

/// Every page under a folder of `src`, in order, such as `reference/code`.
fn names(src: &Path, folder: &str) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(src.join(folder))? {
        let entry = entry?;
        let name = format!("{folder}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            names.extend(self::names(src, &format!("{name}/"))?);
        } else if let Some(page) = name.strip_suffix(".md").filter(|page| *page != "SUMMARY") {
            names.push(page.to_string());
        }
    }
    names.sort();
    Ok(names)
}

/// What a page says of itself in `<!-- title: … -->`.
fn comment<'a>(name: &str, source: &'a str, what: &str) -> Result<&'a str> {
    source
        .lines()
        .take_while(|line| line.starts_with("<!--"))
        .find_map(|line| {
            line.strip_prefix(&format!("<!-- {what}: "))?
                .strip_suffix(" -->")
        })
        .with_context(|| format!("{name}.md: it has to start with <!-- {what}: … -->"))
}

/// The page with something else in place of what goes from `start` to `end`.
fn put(name: &str, built: &str, start: &str, end: &str, new: &str) -> Result<String> {
    if let Some((before, rest)) = built.split_once(start) {
        if let Some((_, after)) = rest.split_once(end) {
            return Ok(format!("{before}{new}{after}"));
        }
    }
    bail!("{name}.html: mdBook has not written {start} as expected")
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
