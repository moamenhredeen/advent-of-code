//! Generates the mdBook sources in `book/src` from the solution files.
//!
//! Every `<year>/src/bin/dayNN.rs` becomes one page: the leading `//!` doc
//! comment is rendered as markdown and the rest of the file as a code block.
//! If `<year>/inputs/dayNN.txt` exists it is copied next to the page and
//! linked under the title.
//! The home page shows a grid of all days per year, newest year first.

use std::fs;
use std::path::{Path, PathBuf};

/// One solved day, as shown on the home page.
struct Day {
    name: String,
    number: String,
    title: String,
    input: Option<Input>,
}

struct Input {
    lines: usize,
    bytes: usize,
}

impl Input {
    fn summary(&self) -> String {
        let noun = if self.lines == 1 { "line" } else { "lines" };
        format!("{} {noun} · {:.1} KB", self.lines, self.bytes as f64 / 1024.0)
    }
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = root.join("book/src");
    if out.exists() {
        fs::remove_dir_all(&out).unwrap();
    }
    fs::create_dir_all(&out).unwrap();

    let mut summary = String::from("# Summary\n\n[Advent of Code](README.md)\n");
    let mut sections = String::new();
    let mut total = 0;
    let years = years(&root);
    for year in &years {
        summary += &format!("\n# {year}\n\n");
        fs::create_dir_all(out.join(year)).unwrap();
        let mut list = Vec::new();
        for file in days(&root.join(year).join("src/bin")) {
            let name = file.file_stem().unwrap().to_str().unwrap().to_string();
            let source = fs::read_to_string(&file).unwrap();
            let input_path = root.join(year).join("inputs").join(format!("{name}.txt"));
            let input = fs::read_to_string(&input_path).ok().map(|text| {
                fs::write(out.join(year).join(format!("{name}.txt")), &text).unwrap();
                Input {
                    lines: text.lines().count(),
                    bytes: text.len(),
                }
            });
            let (title, page) = render(year, &name, &source, input.as_ref());
            fs::write(out.join(year).join(format!("{name}.md")), page).unwrap();
            summary += &format!("- [{title}]({year}/{name}.md)\n");

            // "Day 1: Trebuchet" -> ("1", "Trebuchet")
            let (number, title) = match title.split_once(": ") {
                Some((day, rest)) => (day.trim_start_matches("Day ").to_string(), rest.to_string()),
                None => (name.trim_start_matches("day").to_string(), title),
            };
            list.push(Day {
                name,
                number,
                title,
                input,
            });
        }
        total += list.len();
        sections = home_section(year, &list) + &sections;
    }
    fs::write(out.join("SUMMARY.md"), summary).unwrap();

    // The home page is raw HTML. It must not contain blank lines, or
    // markdown would end the HTML block there and start parsing again.
    let span = match (years.first(), years.last()) {
        (Some(first), Some(last)) if first != last => format!("{first}–{last}"),
        (Some(year), _) => year.clone(),
        _ => String::new(),
    };
    let home = format!(
        "<div class=\"home\">\n\
         <div class=\"label\">// solutions · rust · {span}</div>\n\
         <h1 class=\"hero\">Puzzle solutions in Rust</h1>\n\
         <p class=\"lede\">{total} puzzles from <a href=\"https://adventofcode.com\">Advent of Code</a>, \
         each with the puzzle text, the solution and the input.</p>\n\
         {sections}</div>\n"
    );
    fs::write(out.join("README.md"), home).unwrap();
}

fn home_section(year: &str, days: &[Day]) -> String {
    let count = days.len();
    let noun = if count == 1 { "puzzle" } else { "puzzles" };
    let mut html = format!(
        "<section class=\"year\">\n\
         <div class=\"label\">// {year} · {count} {noun}</div>\n\
         <h2>{year}</h2>\n\
         <div class=\"grid\">\n"
    );
    for day in days {
        let meta = day.input.as_ref().map(Input::summary).unwrap_or_default();
        html += &format!(
            "<a class=\"cell\" href=\"{year}/{name}.html\">\
             <span class=\"label\">day {number:0>2}</span>\
             <span class=\"name\">{title}</span>\
             <span class=\"meta\">{meta}</span>\
             </a>\n",
            name = day.name,
            number = day.number,
            title = escape(&day.title),
        );
    }
    html + "</div>\n</section>\n"
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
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

fn render(year: &str, name: &str, source: &str, input: Option<&Input>) -> (String, String) {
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
    // The label row already says which day it is, so the heading only keeps
    // the puzzle name.
    let heading = title.split_once(": ").map_or(title.as_str(), |(_, rest)| rest);
    let number = name.trim_start_matches("day");
    let mut body = doc.get(1..).unwrap_or_default().join("\n");
    if let Some(input) = input {
        body = format!(
            "\n<div class=\"input-link\">\n\ninput · [{name}.txt]({name}.txt) · {}\n\n</div>\n{body}",
            input.summary()
        );
    }

    let gutter: Vec<String> = (1..=code.len().max(1)).map(|n| n.to_string()).collect();

    // The blank lines around the divs make mdBook render their content as
    // markdown.
    let page = format!(
        "<div class=\"day\">\n<div class=\"puzzle\">\n<div class=\"label\">// {year} · day {number}</div>\n\n# {heading}\n{body}\n\n</div>\n<div class=\"solution\">\n<div class=\"file-tab\">{year}/src/bin/{name}.rs</div>\n<div class=\"code\">\n<pre class=\"gutter\" aria-hidden=\"true\">{}</pre>\n\n````rust,noplayground\n{}\n````\n\n</div>\n</div>\n</div>\n",
        gutter.join("\n"),
        code.join("\n")
    );
    (title, page)
}
