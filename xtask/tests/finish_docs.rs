use std::fs;
use tempfile::{tempdir, TempDir};

const SOURCE: &str = "\
<!-- title: tofa code: print a 2FA code -->
<!-- description: Its digits, for a \"script\". -->

# tofa code
";
const BUILT: &str = "\
<title>tofa code - tofa</title>
<meta name=\"description\" content=\"The book\">
<h1 class=\"menu-title\">The book</h1>
";

/// A book as mdBook leaves it: what each page was written from, and what became of it.
fn book(pages: &[(&str, &str, &str)]) -> TempDir {
    let book = tempdir().unwrap();
    for (name, source, built) in pages {
        for (file, content) in [
            (format!("src/{name}.md"), source),
            (format!("dist/{name}.html"), built),
        ] {
            let path = book.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
    }
    book
}

fn read(book: &TempDir, file: &str) -> String {
    fs::read_to_string(book.path().join(file)).unwrap()
}

#[test]
fn a_page_says_its_title_its_description_and_its_address() {
    let book = book(&[("reference/code", SOURCE, BUILT)]);
    xtask::pages::finish(book.path()).unwrap();
    assert_eq!(
        read(&book, "dist/reference/code.html"),
        "\
<title>tofa code: print a 2FA code</title>
<meta name=\"description\" content=\"Its digits, for a &quot;script&quot;.\">
<link rel=\"canonical\" href=\"https://docs.tofa.stratif.io/reference/code.html\">
<meta property=\"og:site_name\" content=\"TOFA docs\">
<meta property=\"og:title\" content=\"tofa code: print a 2FA code\">
<meta property=\"og:description\" content=\"Its digits, for a &quot;script&quot;.\">
<meta property=\"og:url\" content=\"https://docs.tofa.stratif.io/reference/code.html\">
<meta property=\"og:image\" content=\"https://tofa.stratif.io/og.png\">
<div class=\"menu-title\">TOFA docs</div>
"
    );
}

#[test]
fn the_introduction_is_the_home_page_under_another_name() {
    let book = book(&[("introduction", SOURCE, BUILT)]);
    fs::write(book.path().join("dist/index.html"), BUILT).unwrap();
    xtask::pages::finish(book.path()).unwrap();
    let home = read(&book, "dist/index.html");
    assert!(home.contains("<link rel=\"canonical\" href=\"https://docs.tofa.stratif.io/\">"));
    assert_eq!(home, read(&book, "dist/introduction.html"));
}

#[test]
fn the_home_page_gives_the_name_of_the_site_to_search_engines() {
    let book = book(&[("introduction", SOURCE, BUILT)]);
    fs::write(book.path().join("dist/index.html"), BUILT).unwrap();
    xtask::pages::finish(book.path()).unwrap();
    assert!(read(&book, "dist/index.html").contains(
        "<script type=\"application/ld+json\">\
         {\"@context\":\"https://schema.org\",\"@type\":\"WebSite\",\
         \"name\":\"TOFA docs\",\"url\":\"https://docs.tofa.stratif.io/\"}</script>"
    ));
}

#[test]
fn the_sitemap_lists_every_page_and_not_the_summary() {
    let book = book(&[
        ("security", SOURCE, BUILT),
        ("reference/code", SOURCE, BUILT),
        ("SUMMARY", "- [Security](./security.md)", ""),
    ]);
    xtask::pages::finish(book.path()).unwrap();
    assert_eq!(
        read(&book, "dist/sitemap.xml"),
        "\
<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">
<url><loc>https://docs.tofa.stratif.io/reference/code.html</loc></url>
<url><loc>https://docs.tofa.stratif.io/security.html</loc></url>
</urlset>
"
    );
}

#[test]
fn a_page_without_a_description_is_refused() {
    let book = book(&[("security", "<!-- title: Security -->\n# Security\n", BUILT)]);
    let error = xtask::pages::finish(book.path()).unwrap_err().to_string();
    assert_eq!(
        error,
        "security.md: it has to start with <!-- description: … -->"
    );
}

#[test]
fn a_page_that_mdbook_wrote_in_another_way_is_refused() {
    let book = book(&[("security", SOURCE, "<title lang=\"en\">Security</title>")]);
    let error = xtask::pages::finish(book.path()).unwrap_err().to_string();
    assert_eq!(
        error,
        "security.html: mdBook has not written <title> as expected"
    );
}
