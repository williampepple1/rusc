use super::colors::{color_utilities, for_each_color};
use super::theme::rule;

pub fn generate_bg_color_utilities() -> String {
    color_utilities("bg-", "background-color")
}

pub fn generate_background_gradient_utilities() -> String {
    let mut css = String::new();

    css.push_str(&rule("bg-none", "background-image: none;"));

    let directions = [
        ("bg-gradient-to-t", "to top"),
        ("bg-gradient-to-tr", "to top right"),
        ("bg-gradient-to-r", "to right"),
        ("bg-gradient-to-br", "to bottom right"),
        ("bg-gradient-to-b", "to bottom"),
        ("bg-gradient-to-bl", "to bottom left"),
        ("bg-gradient-to-l", "to left"),
        ("bg-gradient-to-tl", "to top left"),
    ];

    for (class, direction) in directions {
        css.push_str(&rule(
            class,
            &format!(
                "background-image: linear-gradient({direction}, var(--rusc-gradient-from, transparent), var(--rusc-gradient-via, var(--rusc-gradient-to, transparent)), var(--rusc-gradient-to, transparent));"
            ),
        ));
    }

    for_each_color(|name, value| {
        css.push_str(&rule(
            &format!("from-{name}"),
            &format!("--rusc-gradient-from: {value};"),
        ));
        css.push_str(&rule(
            &format!("via-{name}"),
            &format!("--rusc-gradient-via: {value};"),
        ));
        css.push_str(&rule(
            &format!("to-{name}"),
            &format!("--rusc-gradient-to: {value};"),
        ));
    });

    css
}
