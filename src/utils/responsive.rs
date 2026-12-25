use super::theme::{BREAKPOINTS, parse_rule, unescaped_colon};

fn prefix_selector(selector: &str, prefix: &str) -> String {
    let selector = selector.trim();

    if let Some(stripped) = selector.strip_prefix(".dark .dark\\:") {
        return format!(".dark .{}\\:dark\\:{}", prefix, stripped);
    }

    if selector.contains('>') {
        let class = selector
            .trim_start_matches('.')
            .split_whitespace()
            .next()
            .unwrap_or("");
        let rest = selector
            .trim_start_matches('.')
            .strip_prefix(class)
            .unwrap_or("");
        return format!(".{}\\:{}{}", prefix, class, rest);
    }

    if let Some(stripped) = selector.strip_prefix('.') {
        if let Some(colon) = unescaped_colon(selector) {
            let class = &selector[1..colon];
            let pseudo = &selector[colon..];
            return format!(".{}\\:{}{}", prefix, class, pseudo);
        }
        return format!(".{}\\:{}", prefix, stripped);
    }

    selector.to_string()
}

pub fn wrap_with_responsive_variants(css: &str) -> String {
    let mut responsive_css = String::new();

    for (prefix, min_width) in BREAKPOINTS {
        responsive_css.push_str(&format!("@media (min-width: {min_width}) {{\n"));

        let mut in_nested_media = false;
        for line in css.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            if trimmed.starts_with("@media (prefers-color-scheme: dark)") {
                in_nested_media = true;
                responsive_css.push_str("    @media (prefers-color-scheme: dark) {\n");
                continue;
            }

            if in_nested_media {
                if trimmed == "}" {
                    in_nested_media = false;
                    responsive_css.push_str("    }\n");
                    continue;
                }
                if let Some((selector, decls)) = parse_rule(trimmed) {
                    responsive_css.push_str(&format!(
                        "        {} {{ {} }}\n",
                        prefix_selector(selector, prefix),
                        decls
                    ));
                }
                continue;
            }

            if trimmed.starts_with("@media") || trimmed == "}" {
                continue;
            }

            if let Some((selector, decls)) = parse_rule(trimmed) {
                responsive_css.push_str(&format!(
                    "    {} {{ {} }}\n",
                    prefix_selector(selector, prefix),
                    decls
                ));
            }
        }

        responsive_css.push_str("}\n");
    }

    responsive_css
}
