use super::colors::color_utilities;
use super::theme::rule;

pub fn generate_border_radius_utilities() -> String {
    let radii = [
        ("none", "0px"),
        ("sm", "0.125rem"),
        ("", "0.25rem"),
        ("md", "0.375rem"),
        ("lg", "0.5rem"),
        ("xl", "0.75rem"),
        ("2xl", "1rem"),
        ("3xl", "1.5rem"),
        ("full", "9999px"),
    ];

    let mut css = String::new();
    for (name, value) in radii {
        if name.is_empty() {
            css.push_str(&rule("rounded", &format!("border-radius: {value};")));
        } else {
            css.push_str(&rule(
                &format!("rounded-{name}"),
                &format!("border-radius: {value};"),
            ));
        }
    }
    css
}

pub fn generate_border_corner_radius_utilities() -> String {
    let radii = [
        ("none", "0px"),
        ("sm", "0.125rem"),
        ("", "0.25rem"),
        ("md", "0.375rem"),
        ("lg", "0.5rem"),
        ("xl", "0.75rem"),
        ("2xl", "1rem"),
        ("3xl", "1.5rem"),
        ("full", "9999px"),
    ];

    let corners = [
        (
            "t",
            "border-top-left-radius: {v}; border-top-right-radius: {v};",
        ),
        (
            "r",
            "border-top-right-radius: {v}; border-bottom-right-radius: {v};",
        ),
        (
            "b",
            "border-bottom-right-radius: {v}; border-bottom-left-radius: {v};",
        ),
        (
            "l",
            "border-top-left-radius: {v}; border-bottom-left-radius: {v};",
        ),
        ("tl", "border-top-left-radius: {v};"),
        ("tr", "border-top-right-radius: {v};"),
        ("br", "border-bottom-right-radius: {v};"),
        ("bl", "border-bottom-left-radius: {v};"),
    ];

    let mut css = String::new();
    for (name, value) in radii {
        for (corner, template) in corners {
            let class = if name.is_empty() {
                format!("rounded-{corner}")
            } else {
                format!("rounded-{corner}-{name}")
            };
            css.push_str(&rule(&class, &template.replace("{v}", value)));
        }
    }
    css
}

pub fn generate_border_width_utilities() -> String {
    let mut css = String::new();
    css.push_str(&rule("border", "border-width: 1px; border-style: solid;"));
    css.push_str(&rule("border-0", "border-width: 0px;"));
    css.push_str(&rule("border-2", "border-width: 2px;"));
    css.push_str(&rule("border-4", "border-width: 4px;"));
    css.push_str(&rule("border-8", "border-width: 8px;"));

    for (side, property) in [
        ("t", "border-top-width"),
        ("r", "border-right-width"),
        ("b", "border-bottom-width"),
        ("l", "border-left-width"),
    ] {
        css.push_str(&rule(
            &format!("border-{side}"),
            &format!("{property}: 1px;"),
        ));
        for width in ["0", "2", "4", "8"] {
            css.push_str(&rule(
                &format!("border-{side}-{width}"),
                &format!("{property}: {width}px;"),
            ));
        }
    }

    css.push_str(&rule(
        "border-x",
        "border-left-width: 1px; border-right-width: 1px;",
    ));
    css.push_str(&rule(
        "border-y",
        "border-top-width: 1px; border-bottom-width: 1px;",
    ));
    for width in ["0", "2", "4", "8"] {
        css.push_str(&rule(
            &format!("border-x-{width}"),
            &format!("border-left-width: {width}px; border-right-width: {width}px;"),
        ));
        css.push_str(&rule(
            &format!("border-y-{width}"),
            &format!("border-top-width: {width}px; border-bottom-width: {width}px;"),
        ));
    }

    css
}

pub fn generate_border_color_utilities() -> String {
    color_utilities("border-", "border-color")
}

pub fn generate_border_style_utilities() -> String {
    let mut css = String::new();
    for style in ["solid", "dashed", "dotted", "double", "hidden", "none"] {
        css.push_str(&rule(
            &format!("border-{style}"),
            &format!("border-style: {style};"),
        ));
    }
    css
}

pub fn generate_shadow_utilities() -> String {
    let shadows = [
        ("sm", "0 1px 2px 0 rgb(0 0 0 / 0.05)"),
        (
            "",
            "0 1px 3px 0 rgb(0 0 0 / 0.1), 0 1px 2px -1px rgb(0 0 0 / 0.1)",
        ),
        (
            "md",
            "0 4px 6px -1px rgb(0 0 0 / 0.1), 0 2px 4px -2px rgb(0 0 0 / 0.1)",
        ),
        (
            "lg",
            "0 10px 15px -3px rgb(0 0 0 / 0.1), 0 4px 6px -4px rgb(0 0 0 / 0.1)",
        ),
        (
            "xl",
            "0 20px 25px -5px rgb(0 0 0 / 0.1), 0 8px 10px -6px rgb(0 0 0 / 0.1)",
        ),
        ("2xl", "0 25px 50px -12px rgb(0 0 0 / 0.25)"),
        ("inner", "inset 0 2px 4px 0 rgb(0 0 0 / 0.05)"),
        ("none", "none"),
    ];

    let mut css = String::new();
    for (name, value) in shadows {
        if name.is_empty() {
            css.push_str(&rule("shadow", &format!("box-shadow: {value};")));
        } else {
            css.push_str(&rule(
                &format!("shadow-{name}"),
                &format!("box-shadow: {value};"),
            ));
        }
    }
    css
}

pub fn generate_outline_utilities() -> String {
    let mut css = String::new();
    css.push_str(&rule(
        "outline-none",
        "outline: 2px solid transparent; outline-offset: 2px;",
    ));
    css.push_str(&rule("outline", "outline-style: solid;"));
    css.push_str(&rule("outline-dashed", "outline-style: dashed;"));
    css.push_str(&rule("outline-0", "outline-width: 0px;"));
    css.push_str(&rule("outline-1", "outline-width: 1px;"));
    css.push_str(&rule("outline-2", "outline-width: 2px;"));
    css.push_str(&rule("outline-4", "outline-width: 4px;"));
    css
}
