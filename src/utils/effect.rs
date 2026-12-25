use super::theme::{rule, rules_from_pairs};

pub fn generate_position_utilities() -> String {
    let mut css = rules_from_pairs(
        "",
        "position",
        &[
            ("static", "static"),
            ("fixed", "fixed"),
            ("absolute", "absolute"),
            ("relative", "relative"),
            ("sticky", "sticky"),
        ],
    );

    let inset_spacing = [
        ("0", "0px"),
        ("1", "0.25rem"),
        ("2", "0.5rem"),
        ("3", "0.75rem"),
        ("4", "1rem"),
        ("6", "1.5rem"),
        ("8", "2rem"),
        ("10", "2.5rem"),
        ("12", "3rem"),
        ("16", "4rem"),
    ];

    for (name, value) in inset_spacing {
        css.push_str(&rule(&format!("inset-{name}"), &format!("inset: {value};")));
        css.push_str(&rule(&format!("top-{name}"), &format!("top: {value};")));
        css.push_str(&rule(&format!("right-{name}"), &format!("right: {value};")));
        css.push_str(&rule(
            &format!("bottom-{name}"),
            &format!("bottom: {value};"),
        ));
        css.push_str(&rule(&format!("left-{name}"), &format!("left: {value};")));
        css.push_str(&rule(
            &format!("inset-x-{name}"),
            &format!("left: {value}; right: {value};"),
        ));
        css.push_str(&rule(
            &format!("inset-y-{name}"),
            &format!("top: {value}; bottom: {value};"),
        ));
    }

    css.push_str(&rule("inset-auto", "inset: auto;"));
    css.push_str(&rule("inset-full", "inset: 100%;"));
    css.push_str(&rule("top-auto", "top: auto;"));
    css.push_str(&rule("right-auto", "right: auto;"));
    css.push_str(&rule("bottom-auto", "bottom: auto;"));
    css.push_str(&rule("left-auto", "left: auto;"));
    css.push_str(&rule("top-full", "top: 100%;"));
    css.push_str(&rule("right-full", "right: 100%;"));
    css.push_str(&rule("bottom-full", "bottom: 100%;"));
    css.push_str(&rule("left-full", "left: 100%;"));

    css.push_str(&rules_from_pairs(
        "z-",
        "z-index",
        &[
            ("0", "0"),
            ("10", "10"),
            ("20", "20"),
            ("30", "30"),
            ("40", "40"),
            ("50", "50"),
            ("auto", "auto"),
        ],
    ));
    css
}

pub fn generate_overflow_utilities() -> String {
    let mut css = String::new();
    for value in ["auto", "hidden", "clip", "visible", "scroll"] {
        css.push_str(&rule(
            &format!("overflow-{value}"),
            &format!("overflow: {value};"),
        ));
        css.push_str(&rule(
            &format!("overflow-x-{value}"),
            &format!("overflow-x: {value};"),
        ));
        css.push_str(&rule(
            &format!("overflow-y-{value}"),
            &format!("overflow-y: {value};"),
        ));
    }
    css
}

pub fn generate_opacity_utilities() -> String {
    rules_from_pairs(
        "opacity-",
        "opacity",
        &[
            ("0", "0"),
            ("5", "0.05"),
            ("10", "0.1"),
            ("20", "0.2"),
            ("25", "0.25"),
            ("30", "0.3"),
            ("40", "0.4"),
            ("50", "0.5"),
            ("60", "0.6"),
            ("70", "0.7"),
            ("75", "0.75"),
            ("80", "0.8"),
            ("90", "0.9"),
            ("95", "0.95"),
            ("100", "1"),
        ],
    )
}

pub fn generate_cursor_utilities() -> String {
    rules_from_pairs(
        "cursor-",
        "cursor",
        &[
            ("auto", "auto"),
            ("default", "default"),
            ("pointer", "pointer"),
            ("wait", "wait"),
            ("text", "text"),
            ("move", "move"),
            ("help", "help"),
            ("not-allowed", "not-allowed"),
            ("none", "none"),
            ("progress", "progress"),
            ("grab", "grab"),
        ],
    )
}

pub fn generate_transition_utilities() -> String {
    let mut css = String::new();
    css.push_str(&rule("transition-none", "transition-property: none;"));
    css.push_str(&rule(
        "transition-all",
        "transition-property: all; transition-timing-function: cubic-bezier(0.4, 0, 0.2, 1); transition-duration: 150ms;",
    ));
    css.push_str(&rule(
        "transition",
        "transition-property: color, background-color, border-color, text-decoration-color, fill, stroke, opacity, box-shadow, transform, filter, backdrop-filter; transition-timing-function: cubic-bezier(0.4, 0, 0.2, 1); transition-duration: 150ms;",
    ));
    css.push_str(&rule(
        "transition-colors",
        "transition-property: color, background-color, border-color, text-decoration-color, fill, stroke; transition-timing-function: cubic-bezier(0.4, 0, 0.2, 1); transition-duration: 150ms;",
    ));
    css.push_str(&rule(
        "transition-opacity",
        "transition-property: opacity; transition-timing-function: cubic-bezier(0.4, 0, 0.2, 1); transition-duration: 150ms;",
    ));
    css.push_str(&rule(
        "transition-shadow",
        "transition-property: box-shadow; transition-timing-function: cubic-bezier(0.4, 0, 0.2, 1); transition-duration: 150ms;",
    ));
    css.push_str(&rule(
        "transition-transform",
        "transition-property: transform; transition-timing-function: cubic-bezier(0.4, 0, 0.2, 1); transition-duration: 150ms;",
    ));
    css.push_str(&rules_from_pairs(
        "duration-",
        "transition-duration",
        &[
            ("75", "75ms"),
            ("100", "100ms"),
            ("150", "150ms"),
            ("200", "200ms"),
            ("300", "300ms"),
            ("500", "500ms"),
            ("700", "700ms"),
            ("1000", "1000ms"),
        ],
    ));
    css.push_str(&rules_from_pairs(
        "ease-",
        "transition-timing-function",
        &[
            ("linear", "linear"),
            ("in", "cubic-bezier(0.4, 0, 1, 1)"),
            ("out", "cubic-bezier(0, 0, 0.2, 1)"),
            ("in-out", "cubic-bezier(0.4, 0, 0.2, 1)"),
        ],
    ));
    css
}

pub fn generate_transform_utilities() -> String {
    let mut css = String::new();
    css.push_str(&rule("scale-0", "transform: scale(0);"));
    css.push_str(&rule("scale-50", "transform: scale(.5);"));
    css.push_str(&rule("scale-75", "transform: scale(.75);"));
    css.push_str(&rule("scale-90", "transform: scale(.9);"));
    css.push_str(&rule("scale-95", "transform: scale(.95);"));
    css.push_str(&rule("scale-100", "transform: scale(1);"));
    css.push_str(&rule("scale-105", "transform: scale(1.05);"));
    css.push_str(&rule("scale-110", "transform: scale(1.1);"));
    css.push_str(&rule("scale-125", "transform: scale(1.25);"));
    css.push_str(&rule("scale-150", "transform: scale(1.5);"));
    css.push_str(&rule("rotate-0", "transform: rotate(0deg);"));
    css.push_str(&rule("rotate-45", "transform: rotate(45deg);"));
    css.push_str(&rule("rotate-90", "transform: rotate(90deg);"));
    css.push_str(&rule("rotate-180", "transform: rotate(180deg);"));
    css.push_str(&rule("-rotate-45", "transform: rotate(-45deg);"));
    css.push_str(&rule("-rotate-90", "transform: rotate(-90deg);"));
    css.push_str(&rule("translate-x-0", "transform: translateX(0px);"));
    css.push_str(&rule("translate-y-0", "transform: translateY(0px);"));
    css.push_str(&rule("translate-x-full", "transform: translateX(100%);"));
    css.push_str(&rule("translate-y-full", "transform: translateY(100%);"));
    css.push_str(&rule("-translate-x-full", "transform: translateX(-100%);"));
    css.push_str(&rule("-translate-y-full", "transform: translateY(-100%);"));
    css.push_str(&rule("translate-x-1/2", "transform: translateX(50%);"));
    css.push_str(&rule("translate-y-1/2", "transform: translateY(50%);"));
    css.push_str(&rule("-translate-x-1/2", "transform: translateX(-50%);"));
    css.push_str(&rule("-translate-y-1/2", "transform: translateY(-50%);"));
    css
}

pub fn generate_object_utilities() -> String {
    let mut css = rules_from_pairs(
        "object-",
        "object-fit",
        &[
            ("contain", "contain"),
            ("cover", "cover"),
            ("fill", "fill"),
            ("none", "none"),
            ("scale-down", "scale-down"),
        ],
    );
    css.push_str(&rules_from_pairs(
        "object-",
        "object-position",
        &[
            ("center", "center"),
            ("top", "top"),
            ("bottom", "bottom"),
            ("left", "left"),
            ("right", "right"),
        ],
    ));
    css
}

pub fn generate_interactivity_utilities() -> String {
    let mut css = String::new();
    css.push_str(&rule("pointer-events-none", "pointer-events: none;"));
    css.push_str(&rule("pointer-events-auto", "pointer-events: auto;"));
    css.push_str(&rule("select-none", "user-select: none;"));
    css.push_str(&rule("select-text", "user-select: text;"));
    css.push_str(&rule("select-all", "user-select: all;"));
    css.push_str(&rule("select-auto", "user-select: auto;"));
    css.push_str(&rule("resize-none", "resize: none;"));
    css.push_str(&rule("resize", "resize: both;"));
    css.push_str(&rule("resize-x", "resize: horizontal;"));
    css.push_str(&rule("resize-y", "resize: vertical;"));
    css.push_str(&rule("appearance-none", "appearance: none;"));
    css.push_str(&rule("invisible", "visibility: hidden;"));
    css.push_str(&rule("visible", "visibility: visible;"));
    css.push_str(&rule("collapse", "visibility: collapse;"));
    css
}

pub fn generate_container_utilities() -> String {
    let mut css = String::new();
    css.push_str(".container { width: 100%; margin-left: auto; margin-right: auto; }\n");
    css.push_str("@media (min-width: 640px) { .container { max-width: 640px; } }\n");
    css.push_str("@media (min-width: 768px) { .container { max-width: 768px; } }\n");
    css.push_str("@media (min-width: 1024px) { .container { max-width: 1024px; } }\n");
    css.push_str("@media (min-width: 1280px) { .container { max-width: 1280px; } }\n");
    css.push_str("@media (min-width: 1536px) { .container { max-width: 1536px; } }\n");
    css
}
