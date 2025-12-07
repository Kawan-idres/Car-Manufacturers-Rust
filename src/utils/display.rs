pub fn print_header(title: &str) {
    println!("\n╔════════════════════════════════════════╗");
    println!("║  {:<36}  ║", title);
    println!("╚════════════════════════════════════════╝");
}

pub fn print_divider() {
    println!("─────────────────────────────────────────");
}

pub fn print_section(title: &str) {
    println!("\n📍 {}", title);
}

pub fn print_success(message: &str) {
    println!("  ✓ {}", message);
}

pub fn print_error(message: &str) {
    println!("  ✗ {}", message);
}

pub fn print_stats(label: &str, value: impl std::fmt::Display) {
    println!("  {}: {}", label, value);
}