//! Generates the mdBook sources in `book/src` from the solution files.
//!
//! Every `<year>/src/bin/dayNN.rs` becomes one page: the leading `//!` doc
//! comment is rendered as markdown and the rest of the file as a code block.
//! If `<year>/inputs/dayNN.txt` exists it is copied next to the page and
//! linked under the title.
//! The home page lists all days, newest year first.

use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = root.join("book/src");
    if out.exists() {
        fs::remove_dir_all(&out).unwrap();
    }
    fs::create_dir_all(&out).unwrap();

    let mut summary = String::from("# Summary\n\n[Advent of Code](README.md)\n");
    let mut home = String::new();
    for year in years(&root) {
        summary += &format!("\n# {year}\n\n");
        let mut list = format!("## {year}\n\n");
        fs::create_dir_all(out.join(&year)).unwrap();
        for day in days(&root.join(&year).join("src/bin")) {
            let name = day.file_stem().unwrap().to_str().unwrap();
            let source = fs::read_to_string(&day).unwrap();
            let input = root.join(&year).join("inputs").join(format!("{name}.txt"));
            let input = fs::read_to_string(&input).ok().map(|text| {
                fs::write(out.join(&year).join(format!("{name}.txt")), &text).unwrap();
                format!(
                    "[📄 Input]({name}.txt) · {} lines · {:.1} KB",
                    text.lines().count(),
                    text.len() as f64 / 1024.0
                )
            });
            let (title, page) = render(&year, &source, input.as_deref());
            fs::write(out.join(&year).join(format!("{name}.md")), page).unwrap();
            summary += &format!("- [{title}]({year}/{name}.md)\n");
            list += &format!("- [{title}]({year}/{name}.md)\n");
        }
        home = format!("{list}\n{home}");
    }
    fs::write(out.join("SUMMARY.md"), summary).unwrap();
    fs::write(
        out.join("README.md"),
        format!("<div class=\"home\">\n\n{home}</div>\n"),
    )
    .unwrap();
}

fn years(root: &Path) -> Vec<String> {
    let mut years: Vec<String> = fs::read_dir(root)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| name.len() == 4 && name.chars().all(|c| c.is_ascii_digit()))
        .collect();
    years.sort();
    years
}

fn days(dir: &Path) -> Vec<PathBuf> {
    let mut days: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().unwrap().to_string_lossy();
            name.starts_with("day") && name.ends_with(".rs")
        })
        .collect();
    days.sort();
    days
}

fn render(year: &str, source: &str, input: Option<&str>) -> (String, String) {
    let mut lines = source.lines().peekable();
    let mut doc = Vec::new();
    while let Some(line) = lines.next_if(|l| l.starts_with("//!")) {
        let line = &line[3..];
        doc.push(line.strip_prefix(' ').unwrap_or(line));
    }
    let code: Vec<&str> = lines.skip_while(|l| l.trim().is_empty()).collect();

    let title = doc
        .first()
        .map(|l| l.trim_start_matches('#').trim())
        .unwrap_or("Untitled");
    let prefix = format!("Advent of Code {year} ");
    let title = title.strip_prefix(&prefix).unwrap_or(title).to_string();
    let mut body = doc.get(1..).unwrap_or_default().join("\n");
    if let Some(input) = input {
        body = format!("\n<div class=\"input-link\">\n\n{input}\n\n</div>\n{body}");
    }

    let gutter: Vec<String> = (1..=code.len().max(1)).map(|n| n.to_string()).collect();

    // The blank lines around the divs make mdBook render their content as
    // markdown.
    let page = format!(
        "<div class=\"day\">\n<div class=\"puzzle\">\n\n# {title}\n{body}\n\n</div>\n<div class=\"solution\">\n<pre class=\"gutter\" aria-hidden=\"true\">{}</pre>\n\n````rust,noplayground\n{}\n````\n\n</div>\n</div>\n",
        gutter.join("\n"),
        code.join("\n")
    );
    (title, page)
}
