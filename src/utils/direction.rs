use super::theme::{rule, rules_from_pairs};

pub fn generate_display_utilities() -> String {
    let mut css = rules_from_pairs(
        "",
        "display",
        &[
            ("block", "block"),
            ("inline-block", "inline-block"),
            ("inline", "inline"),
            ("flex", "flex"),
            ("inline-flex", "inline-flex"),
            ("grid", "grid"),
            ("inline-grid", "inline-grid"),
            ("contents", "contents"),
            ("hidden", "none"),
            ("flow-root", "flow-root"),
            ("table", "table"),
            ("table-row", "table-row"),
            ("table-cell", "table-cell"),
        ],
    );
    css.push_str(&rule("sr-only", "position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0, 0, 0, 0); white-space: nowrap; border-width: 0;"));
    css.push_str(&rule("not-sr-only", "position: static; width: auto; height: auto; padding: 0; margin: 0; overflow: visible; clip: auto; white-space: normal;"));
    css
}

pub fn generate_flex_direction_utilities() -> String {
    let mut css = rules_from_pairs(
        "flex-",
        "flex-direction",
        &[
            ("row", "row"),
            ("col", "column"),
            ("row-reverse", "row-reverse"),
            ("col-reverse", "column-reverse"),
        ],
    );
    css.push_str(&rules_from_pairs(
        "flex-",
        "flex-wrap",
        &[
            ("wrap", "wrap"),
            ("wrap-reverse", "wrap-reverse"),
            ("nowrap", "nowrap"),
        ],
    ));
    css.push_str(&rule("flex-1", "flex: 1 1 0%;"));
    css.push_str(&rule("flex-auto", "flex: 1 1 auto;"));
    css.push_str(&rule("flex-initial", "flex: 0 1 auto;"));
    css.push_str(&rule("flex-none", "flex: none;"));
    css.push_str(&rule("grow", "flex-grow: 1;"));
    css.push_str(&rule("grow-0", "flex-grow: 0;"));
    css.push_str(&rule("shrink", "flex-shrink: 1;"));
    css.push_str(&rule("shrink-0", "flex-shrink: 0;"));
    css
}

pub fn generate_justify_content_utilities() -> String {
    let mut css = rules_from_pairs(
        "justify-",
        "justify-content",
        &[
            ("normal", "normal"),
            ("start", "flex-start"),
            ("end", "flex-end"),
            ("center", "center"),
            ("between", "space-between"),
            ("around", "space-around"),
            ("evenly", "space-evenly"),
            ("stretch", "stretch"),
        ],
    );
    css.push_str(&rules_from_pairs(
        "justify-items-",
        "justify-items",
        &[
            ("start", "start"),
            ("end", "end"),
            ("center", "center"),
            ("stretch", "stretch"),
        ],
    ));
    css
}

pub fn generate_align_items_utilities() -> String {
    let mut css = rules_from_pairs(
        "items-",
        "align-items",
        &[
            ("start", "flex-start"),
            ("end", "flex-end"),
            ("center", "center"),
            ("baseline", "baseline"),
            ("stretch", "stretch"),
        ],
    );
    css.push_str(&rules_from_pairs(
        "content-",
        "align-content",
        &[
            ("center", "center"),
            ("start", "flex-start"),
            ("end", "flex-end"),
            ("between", "space-between"),
            ("around", "space-around"),
            ("evenly", "space-evenly"),
            ("stretch", "stretch"),
        ],
    ));
    css.push_str(&rules_from_pairs(
        "self-",
        "align-self",
        &[
            ("auto", "auto"),
            ("start", "flex-start"),
            ("end", "flex-end"),
            ("center", "center"),
            ("stretch", "stretch"),
            ("baseline", "baseline"),
        ],
    ));
    css
}

pub fn generate_grid_utilities() -> String {
    let mut css = String::new();
    for n in 1..=12 {
        css.push_str(&rule(
            &format!("grid-cols-{n}"),
            &format!("grid-template-columns: repeat({n}, minmax(0, 1fr));"),
        ));
        css.push_str(&rule(
            &format!("grid-rows-{n}"),
            &format!("grid-template-rows: repeat({n}, minmax(0, 1fr));"),
        ));
        css.push_str(&rule(
            &format!("col-span-{n}"),
            &format!("grid-column: span {n} / span {n};"),
        ));
        css.push_str(&rule(
            &format!("row-span-{n}"),
            &format!("grid-row: span {n} / span {n};"),
        ));
    }
    css.push_str(&rule("grid-cols-none", "grid-template-columns: none;"));
    css.push_str(&rule("grid-rows-none", "grid-template-rows: none;"));
    css.push_str(&rule("col-span-full", "grid-column: 1 / -1;"));
    css.push_str(&rule("row-span-full", "grid-row: 1 / -1;"));
    css.push_str(&rule("col-auto", "grid-column: auto;"));
    css.push_str(&rule("row-auto", "grid-row: auto;"));
    css
}
