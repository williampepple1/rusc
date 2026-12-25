use super::theme::{rule, rules_from_pairs};

pub fn generate_font_size_utilities() -> String {
    let sizes = [
        ("xs", "0.75rem", "1rem"),
        ("sm", "0.875rem", "1.25rem"),
        ("base", "1rem", "1.5rem"),
        ("lg", "1.125rem", "1.75rem"),
        ("xl", "1.25rem", "1.75rem"),
        ("2xl", "1.5rem", "2rem"),
        ("3xl", "1.875rem", "2.25rem"),
        ("4xl", "2.25rem", "2.5rem"),
        ("5xl", "3rem", "1"),
        ("6xl", "3.75rem", "1"),
        ("7xl", "4.5rem", "1"),
        ("8xl", "6rem", "1"),
        ("9xl", "8rem", "1"),
    ];

    let mut css = String::new();
    for (name, size, line_height) in sizes {
        css.push_str(&rule(
            &format!("text-{name}"),
            &format!("font-size: {size}; line-height: {line_height};"),
        ));
    }
    css
}

pub fn generate_font_weight_utilities() -> String {
    rules_from_pairs(
        "font-",
        "font-weight",
        &[
            ("thin", "100"),
            ("extralight", "200"),
            ("light", "300"),
            ("normal", "400"),
            ("medium", "500"),
            ("semibold", "600"),
            ("bold", "700"),
            ("extrabold", "800"),
            ("black", "900"),
        ],
    )
}

pub fn generate_font_style_utilities() -> String {
    let mut css = String::new();
    css.push_str(&rule("underline", "text-decoration-line: underline;"));
    css.push_str(&rule("overline", "text-decoration-line: overline;"));
    css.push_str(&rule("line-through", "text-decoration-line: line-through;"));
    css.push_str(&rule("no-underline", "text-decoration-line: none;"));
    css.push_str(&rule("italic", "font-style: italic;"));
    css.push_str(&rule("not-italic", "font-style: normal;"));
    css.push_str(&rule("uppercase", "text-transform: uppercase;"));
    css.push_str(&rule("lowercase", "text-transform: lowercase;"));
    css.push_str(&rule("capitalize", "text-transform: capitalize;"));
    css.push_str(&rule("normal-case", "text-transform: none;"));
    css.push_str(&rule(
        "truncate",
        "overflow: hidden; text-overflow: ellipsis; white-space: nowrap;",
    ));
    css.push_str(&rule("whitespace-normal", "white-space: normal;"));
    css.push_str(&rule("whitespace-nowrap", "white-space: nowrap;"));
    css.push_str(&rule("whitespace-pre", "white-space: pre;"));
    css.push_str(&rule("whitespace-pre-line", "white-space: pre-line;"));
    css.push_str(&rule("whitespace-pre-wrap", "white-space: pre-wrap;"));
    css.push_str(&rule("break-words", "overflow-wrap: break-word;"));
    css.push_str(&rule("break-all", "word-break: break-all;"));
    css.push_str(&rules_from_pairs(
        "tracking-",
        "letter-spacing",
        &[
            ("tighter", "-0.05em"),
            ("tight", "-0.025em"),
            ("normal", "0em"),
            ("wide", "0.025em"),
            ("wider", "0.05em"),
            ("widest", "0.1em"),
        ],
    ));
    css
}

pub fn generate_text_alignment_utilities() -> String {
    rules_from_pairs(
        "text-",
        "text-align",
        &[
            ("left", "left"),
            ("center", "center"),
            ("right", "right"),
            ("justify", "justify"),
            ("start", "start"),
            ("end", "end"),
        ],
    )
}

pub fn generate_line_height_utilities() -> String {
    let mut css = rules_from_pairs(
        "leading-",
        "line-height",
        &[
            ("none", "1"),
            ("tight", "1.25"),
            ("snug", "1.375"),
            ("normal", "1.5"),
            ("relaxed", "1.625"),
            ("loose", "2"),
        ],
    );
    css.push_str(&rules_from_pairs(
        "leading-",
        "line-height",
        &[
            ("3", ".75rem"),
            ("4", "1rem"),
            ("5", "1.25rem"),
            ("6", "1.5rem"),
            ("7", "1.75rem"),
            ("8", "2rem"),
            ("9", "2.25rem"),
            ("10", "2.5rem"),
        ],
    ));
    css
}

pub fn generate_font_family_utilities() -> String {
    let mut css = String::new();
    css.push_str(&rule(
        "font-sans",
        "font-family: ui-sans-serif, system-ui, sans-serif, \"Apple Color Emoji\", \"Segoe UI Emoji\";",
    ));
    css.push_str(&rule(
        "font-serif",
        "font-family: ui-serif, Georgia, Cambria, \"Times New Roman\", Times, serif;",
    ));
    css.push_str(&rule(
        "font-mono",
        "font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, \"Liberation Mono\", \"Courier New\", monospace;",
    ));
    css
}
