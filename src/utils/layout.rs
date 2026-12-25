use super::theme::{HEIGHT_EXTRAS, SIZING_EXTRAS, SPACING, rule};

fn spacing_box(prefix: &str, properties: &[&str]) -> String {
    let mut css = String::new();
    for (name, value) in SPACING {
        let decls = properties
            .iter()
            .map(|property| format!("{property}: {value};"))
            .collect::<Vec<_>>()
            .join(" ");
        css.push_str(&rule(&format!("{prefix}-{name}"), &decls));
    }
    css
}

pub fn generate_margin_utilities() -> String {
    let mut css = String::new();
    css.push_str(&spacing_box("m", &["margin"]));
    css.push_str(&spacing_box("mt", &["margin-top"]));
    css.push_str(&spacing_box("mr", &["margin-right"]));
    css.push_str(&spacing_box("mb", &["margin-bottom"]));
    css.push_str(&spacing_box("ml", &["margin-left"]));
    css.push_str(&spacing_box("mx", &["margin-left", "margin-right"]));
    css.push_str(&spacing_box("my", &["margin-top", "margin-bottom"]));
    css.push_str(&rule("mx-auto", "margin-left: auto; margin-right: auto;"));
    css.push_str(&rule("my-auto", "margin-top: auto; margin-bottom: auto;"));
    css.push_str(&rule("mt-auto", "margin-top: auto;"));
    css.push_str(&rule("mr-auto", "margin-right: auto;"));
    css.push_str(&rule("mb-auto", "margin-bottom: auto;"));
    css.push_str(&rule("ml-auto", "margin-left: auto;"));
    css.push_str(&rule("m-auto", "margin: auto;"));
    css
}

pub fn generate_padding_utilities() -> String {
    let mut css = String::new();
    css.push_str(&spacing_box("p", &["padding"]));
    css.push_str(&spacing_box("pt", &["padding-top"]));
    css.push_str(&spacing_box("pr", &["padding-right"]));
    css.push_str(&spacing_box("pb", &["padding-bottom"]));
    css.push_str(&spacing_box("pl", &["padding-left"]));
    css.push_str(&spacing_box("px", &["padding-left", "padding-right"]));
    css.push_str(&spacing_box("py", &["padding-top", "padding-bottom"]));
    css
}

fn size_utilities(prefix: &str, property: &str, extras: &[(&str, &str)]) -> String {
    let mut css = String::new();
    for (name, value) in SPACING {
        css.push_str(&rule(
            &format!("{prefix}-{name}"),
            &format!("{property}: {value};"),
        ));
    }
    for (name, value) in extras {
        css.push_str(&rule(
            &format!("{prefix}-{name}"),
            &format!("{property}: {value};"),
        ));
    }
    css
}

pub fn generate_height_utilities() -> String {
    size_utilities("h", "height", HEIGHT_EXTRAS)
}

pub fn generate_max_height_utilities() -> String {
    let mut css = size_utilities("max-h", "max-height", HEIGHT_EXTRAS);
    css.push_str(&rule("max-h-none", "max-height: none;"));
    css
}

pub fn generate_width_utilities() -> String {
    size_utilities("w", "width", SIZING_EXTRAS)
}

pub fn generate_max_width_utilities() -> String {
    let mut css = String::new();
    let sizes = [
        ("none", "none"),
        ("xs", "20rem"),
        ("sm", "24rem"),
        ("md", "28rem"),
        ("lg", "32rem"),
        ("xl", "36rem"),
        ("2xl", "42rem"),
        ("3xl", "48rem"),
        ("4xl", "56rem"),
        ("5xl", "64rem"),
        ("6xl", "72rem"),
        ("7xl", "80rem"),
        ("full", "100%"),
        ("min", "min-content"),
        ("max", "max-content"),
        ("fit", "fit-content"),
        ("prose", "65ch"),
        ("screen-sm", "640px"),
        ("screen-md", "768px"),
        ("screen-lg", "1024px"),
        ("screen-xl", "1280px"),
        ("screen-2xl", "1536px"),
    ];

    for (name, value) in sizes {
        css.push_str(&rule(
            &format!("max-w-{name}"),
            &format!("max-width: {value};"),
        ));
    }
    css
}

pub fn generate_min_width_utilities() -> String {
    let mut css = String::new();
    css.push_str(&rule("min-w-0", "min-width: 0px;"));
    css.push_str(&rule("min-w-full", "min-width: 100%;"));
    css.push_str(&rule("min-w-min", "min-width: min-content;"));
    css.push_str(&rule("min-w-max", "min-width: max-content;"));
    css.push_str(&rule("min-w-fit", "min-width: fit-content;"));
    css
}

pub fn generate_min_height_utilities() -> String {
    let mut css = String::new();
    css.push_str(&rule("min-h-0", "min-height: 0px;"));
    css.push_str(&rule("min-h-full", "min-height: 100%;"));
    css.push_str(&rule("min-h-screen", "min-height: 100vh;"));
    css.push_str(&rule("min-h-min", "min-height: min-content;"));
    css.push_str(&rule("min-h-max", "min-height: max-content;"));
    css.push_str(&rule("min-h-fit", "min-height: fit-content;"));
    css
}

pub fn generate_gap_utilities() -> String {
    let mut css = String::new();
    for (name, value) in SPACING {
        css.push_str(&rule(&format!("gap-{name}"), &format!("gap: {value};")));
        css.push_str(&rule(
            &format!("gap-x-{name}"),
            &format!("column-gap: {value};"),
        ));
        css.push_str(&rule(
            &format!("gap-y-{name}"),
            &format!("row-gap: {value};"),
        ));
    }
    css
}

pub fn generate_space_utilities() -> String {
    let mut css = String::new();
    for (name, value) in SPACING {
        if *name == "0" {
            css.push_str(&rule("space-x-0", "margin-left: 0px;"));
            css.push_str(&rule("space-y-0", "margin-top: 0px;"));
            continue;
        }
        css.push_str(&format!(
            ".space-x-{} > :not([hidden]) ~ :not([hidden]) {{ margin-left: {}; }}\n",
            super::theme::escape_class(name),
            value
        ));
        css.push_str(&format!(
            ".space-y-{} > :not([hidden]) ~ :not([hidden]) {{ margin-top: {}; }}\n",
            super::theme::escape_class(name),
            value
        ));
    }
    css
}
