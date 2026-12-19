use std::time::Instant;
use colored::Colorize;
use crate::models::api::{ApiRequestRecord, ApiResponseRecord};
use super::theme;

pub fn print_banner() {
    let banner = [
        "███████╗██╗███╗   ███╗██╗  ██╗",
        "██╔════╝██║████╗ ████║╚██╗██╔╝",
        "███████╗██║██╔████╔██║ ╚███╔╝ ",
        "╚════██║██║██║╚██╔╝██║ ██╔██╗ ",
        "███████║██║██║ ╚═╝ ██║██╔╝ ██╗",
        "╚══════╝╚═╝╚═╝     ╚═╝╚═╝  ╚═╝",
    ];

    println!();

    for (line, (r, g, b)) in banner.iter().zip(theme::BANNER_GRADIENT.iter()) {
        println!("{}", line.truecolor(*r, *g, *b).bold());
    }

    println!();
    println!("{}", theme::heading_bold("HTTP Workflow Engine"));
    println!("{}", theme::muted("YAML-driven API orchestration"));
    println!();
}

pub fn print_section(title: &str) {
    let divider = "────────────────────────────────────────────────";

    println!("{}", theme::muted(divider));
    println!("{}", theme::heading_bold(title));
    println!("{}", theme::muted(divider));
}

pub fn info(message: &str) {
    println!("{} {}", theme::accent_bold("[INFO]"), message);
}

pub fn success(message: &str) {
    println!("{} {}", theme::success_bold("[SUCCESS]"), message);
}

pub fn warning(message: &str) {
    println!("{} {}", theme::warning_bold("[WARNING]"), message);
}

pub fn error(message: &str) {
    eprintln!("{} {}", theme::danger_bold("[ERROR]"), message);
}

pub fn step_start(step_id: &str) {
    println!(
        "{} {}",
        theme::heading_bold("[STEP]"),
        theme::accent(step_id)
    );
}

pub fn key_value(key: &str, value: &str) {
    println!(
        "  {} {}",
        theme::muted(&format!("{:<14}", key)),
        value
    );
}

pub fn file_link(path: &std::path::Path) -> String {
    let path_text = path.to_string_lossy();
    let path_uri = path_text
        .replace('\\', "/")
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b':' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            _ => format!("%{:02X}", byte),
        })
        .collect::<String>();

    format!("\x1b]8;;file://{}\x1b\\{}\x1b]8;;\x1b\\", path_uri, path_text)
}

pub fn log_step_start(step_id: &str, iteration: Option<usize>) -> Instant {
    match iteration {
        Some(i) => println!(
            "\n{} {} {}",
            theme::heading_bold("[RUNNING]"),
            theme::accent(step_id),
            theme::muted(&format!("| Iteration: {}", i))
        ),
        None => println!(
            "\n{} {}",
            theme::heading_bold("[RUNNING]"),
            theme::accent(step_id)
        ),
    }

    Instant::now()
}

pub fn log_step_success(step_id: &str, start: Instant) {
    println!(
        "{} {} {}",
        theme::success_bold("[SUCCESS]"),
        theme::accent(step_id),
        theme::muted(&format!("| Duration: {:?}", start.elapsed()))
    );
}

pub fn log_step_failure(step_id: &str, start: Instant, error: &str) {
    eprintln!(
        "{} {} {}",
        theme::danger_bold("[FAILED]"),
        theme::accent(step_id),
        theme::muted(&format!("| Duration: {:?}", start.elapsed()))
    );

    eprintln!("  {} {}", theme::danger_bold("Error:"), error);
}

pub fn log_request(request: &ApiRequestRecord) {
    log_http_section("HTTP REQUEST");

    println!(
        "  {} {}",
        theme::muted("Method:"),
        theme::accent_bold(&request.method)
    );

    println!(
        "  {} {}",
        theme::muted("URL:"),
        theme::accent(&request.base_url)
    );

    println!("  {}", theme::heading_bold("Headers:"));
    println!("{:#?}", request.headers);

    println!("  {}", theme::heading_bold("Query Params:"));
    println!("{:#?}", request.query_params);

    println!("  {}", theme::heading_bold("Body:"));
    println!("{:#?}", request.body);

    log_http_separator();
}

pub fn log_response(response: &ApiResponseRecord) {
    log_http_section("HTTP RESPONSE");

    let status = response.status;

    let status_text = status.to_string();

    if (200..300).contains(&status) {
        println!(
            "  {} {}",
            theme::muted("Status:"),
            theme::success_bold(&status_text)
        );
    } else {
        println!(
            "  {} {}",
            theme::muted("Status:"),
            theme::danger_bold(&status_text)
        );
    }

    println!("  {}", theme::heading_bold("Body:"));
    println!("{:#?}", response.body);

    log_http_separator();
}

fn log_http_section(title: &str) {
    println!();
    println!(
        "{}",
        theme::muted("════════════════════════════════════════════")
    );
    println!("{}", theme::heading_bold(title));
    println!(
        "{}",
        theme::muted("════════════════════════════════════════════")
    );
}

fn log_http_separator() {
    println!(
        "{}",
        theme::muted("════════════════════════════════════════════")
    );
}
