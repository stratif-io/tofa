//! The zip that "Save all" writes: one PNG per account, and a page to print them.

use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Deserialize;
use std::io::Write;
use tofa_core::qr::sanitize_filename;
use zip::write::SimpleFileOptions;

/// A QR code as the page shows it.
#[derive(Deserialize)]
pub struct QrZipItem {
    pub name: String,
    pub data_uri: String,
}

/// Bundle QR codes into a zip:
/// - `<NN>-<sanitized-name>.png` per item
/// - `print.html`, a page that lists them all in a grid and prints well (open
///   it in any browser, hit Cmd-P, print or save as PDF).
pub fn build_qr_zip(items: &[QrZipItem]) -> Result<Vec<u8>, String> {
    let mut buf = std::io::Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut buf);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    let mut filenames = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let png = item
            .data_uri
            .strip_prefix("data:image/png;base64,")
            .ok_or_else(|| format!("item {} is not a PNG data URI", i))?;
        let png_bytes = STANDARD
            .decode(png)
            .map_err(|e| format!("base64 decode failed for item {}: {}", i, e))?;

        let filename = format!("{:02}-{}.png", i + 1, sanitize_filename(&item.name));
        zip.start_file(&filename, opts).map_err(|e| e.to_string())?;
        zip.write_all(&png_bytes).map_err(|e| e.to_string())?;
        filenames.push((filename, item.name.clone()));
    }

    zip.start_file("print.html", opts)
        .map_err(|e| e.to_string())?;
    zip.write_all(build_print_html(&filenames).as_bytes())
        .map_err(|e| e.to_string())?;

    zip.finish().map_err(|e| e.to_string())?;
    Ok(buf.into_inner())
}

fn build_print_html(items: &[(String, String)]) -> String {
    let cells: String = items
        .iter()
        .map(|(filename, label)| {
            format!(
                r#"<figure><img src="{}" alt="{}"><figcaption>{}</figcaption></figure>"#,
                html_escape(filename),
                html_escape(label),
                html_escape(label),
            )
        })
        .collect();

    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Tofa QR codes</title>
<style>
  :root {{ color-scheme: light; }}
  body {{
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
    margin: 24px;
    color: #111;
    background: #fff;
  }}
  h1 {{ font-size: 18px; margin: 0 0 4px; }}
  p.intro {{ font-size: 12px; color: #666; margin: 0 0 24px; }}
  .grid {{
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
    gap: 24px;
  }}
  figure {{
    margin: 0;
    border: 1px solid #ddd;
    border-radius: 6px;
    padding: 12px;
    page-break-inside: avoid;
    break-inside: avoid;
    text-align: center;
  }}
  figure img {{
    width: 100%;
    max-width: 180px;
    height: auto;
    image-rendering: pixelated;
    background: #fff;
  }}
  figcaption {{
    font-family: ui-monospace, "SF Mono", Menlo, monospace;
    font-size: 11px;
    word-break: break-all;
    margin-top: 8px;
  }}
  @media print {{
    body {{ margin: 12mm; }}
    .grid {{ gap: 12px; }}
    figure {{ border-color: #000; }}
  }}
</style>
</head>
<body>
<h1>Tofa OTP backup</h1>
<p class="intro">Each QR encodes an otpauth:// URI for one account. Scan with any authenticator app.</p>
<div class="grid">{}</div>
</body>
</html>
"#,
        cells
    )
}

fn html_escape(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '&' => "&amp;".to_string(),
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '"' => "&quot;".to_string(),
            '\'' => "&#39;".to_string(),
            c => c.to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn item(name: &str) -> QrZipItem {
        // 1x1 transparent PNG, base64-encoded — not a valid QR but a valid PNG
        // for the encoder's "decode this base64" path.
        let png_b64 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";
        QrZipItem {
            name: name.to_string(),
            data_uri: format!("data:image/png;base64,{png_b64}"),
        }
    }

    fn zip_filenames(zip_bytes: &[u8]) -> Vec<String> {
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip_bytes)).expect("read zip");
        (0..archive.len())
            .map(|i| archive.by_index(i).unwrap().name().unwrap().into_owned())
            .collect()
    }

    fn zip_file_contents(zip_bytes: &[u8], name: &str) -> Vec<u8> {
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip_bytes)).expect("read zip");
        let mut file = archive.by_name(name).expect("file in zip");
        let mut buf = Vec::new();
        file.read_to_end(&mut buf).expect("read file");
        buf
    }

    #[test]
    fn build_qr_zip_writes_one_png_per_item_plus_print_html() {
        let items = vec![item("Foo:alice"), item("Bar:bob"), item("Baz:carol")];
        let zip = build_qr_zip(&items).expect("build zip");
        let names = zip_filenames(&zip);
        assert!(names.contains(&"01-Foo_alice.png".to_string()));
        assert!(names.contains(&"02-Bar_bob.png".to_string()));
        assert!(names.contains(&"03-Baz_carol.png".to_string()));
        assert!(names.contains(&"print.html".to_string()));
    }

    #[test]
    fn build_qr_zip_print_html_references_each_png() {
        let items = vec![item("Foo:alice"), item("Bar:bob")];
        let zip = build_qr_zip(&items).expect("build zip");
        let html = String::from_utf8(zip_file_contents(&zip, "print.html")).expect("utf8");
        assert!(html.contains("<img src=\"01-Foo_alice.png\""));
        assert!(html.contains("<img src=\"02-Bar_bob.png\""));
        assert!(html.contains("Foo:alice"));
        assert!(html.contains("Bar:bob"));
    }

    #[test]
    fn build_qr_zip_html_escapes_entry_names() {
        // Names with HTML-special characters must not break the page or open
        // an injection vector when the user opens print.html in a browser.
        let evil_item = QrZipItem {
            name: "Evil <script>".to_string(),
            data_uri: item("x").data_uri,
        };
        let zip = build_qr_zip(&[evil_item]).expect("build zip");
        let html = String::from_utf8(zip_file_contents(&zip, "print.html")).expect("utf8");
        assert!(!html.contains("<script>"), "raw <script> found in html");
        assert!(html.contains("Evil &lt;script&gt;"));
    }

    #[test]
    fn build_qr_zip_rejects_non_png_data_uri() {
        let bad = QrZipItem {
            name: "x".to_string(),
            data_uri: "data:text/plain;base64,aGVsbG8=".to_string(),
        };
        assert!(build_qr_zip(&[bad]).is_err());
    }
}
