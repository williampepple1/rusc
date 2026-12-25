use super::theme::{parse_rule, unescaped_colon};

fn is_simple_selector(selector: &str) -> bool {
    !selector.contains(' ') && !selector.contains('>') && unescaped_colon(selector).is_none()
}

pub fn generate_pseudo_variants(css: &str, variant: &str, pseudo: &str) -> String {
    let mut out = String::new();
    for line in css.lines() {
        if let Some((selector, decls)) = parse_rule(line) {
            if !is_simple_selector(selector) {
                continue;
            }
            let class = selector.trim_start_matches('.');
            out.push_str(&format!(".{variant}\\:{class}{pseudo} {{ {decls} }}\n"));
        }
    }
    out
}

pub fn generate_hover_variants(css: &str) -> String {
    generate_pseudo_variants(css, "hover", ":hover")
}

pub fn generate_focus_variants(css: &str) -> String {
    generate_pseudo_variants(css, "focus", ":focus")
}

pub fn generate_active_variants(css: &str) -> String {
    generate_pseudo_variants(css, "active", ":active")
}

pub fn generate_dark_variants(css: &str) -> String {
    let mut media = String::from("@media (prefers-color-scheme: dark) {\n");
    let mut classed = String::new();

    for line in css.lines() {
        if let Some((selector, decls)) = parse_rule(line) {
            if !is_simple_selector(selector) {
                continue;
            }
            let class = selector.trim_start_matches('.');
            media.push_str(&format!("    .dark\\:{class} {{ {decls} }}\n"));
            classed.push_str(&format!(".dark .dark\\:{class} {{ {decls} }}\n"));
        }
    }

    media.push_str("}\n");
    format!("{media}{classed}")
}
