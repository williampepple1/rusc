mod utils;

use utils::bg::{generate_background_gradient_utilities, generate_bg_color_utilities};
use utils::border::{
    generate_border_color_utilities, generate_border_corner_radius_utilities,
    generate_border_radius_utilities, generate_border_style_utilities,
    generate_border_width_utilities, generate_outline_utilities, generate_shadow_utilities,
};
use utils::direction::{
    generate_align_items_utilities, generate_display_utilities, generate_flex_direction_utilities,
    generate_grid_utilities, generate_justify_content_utilities,
};
use utils::effect::{
    generate_container_utilities, generate_cursor_utilities, generate_interactivity_utilities,
    generate_object_utilities, generate_opacity_utilities, generate_overflow_utilities,
    generate_position_utilities, generate_transform_utilities, generate_transition_utilities,
};
use utils::font::{
    generate_font_family_utilities, generate_font_size_utilities, generate_font_style_utilities,
    generate_font_weight_utilities, generate_line_height_utilities,
    generate_text_alignment_utilities,
};
use utils::layout::{
    generate_gap_utilities, generate_height_utilities, generate_margin_utilities,
    generate_max_height_utilities, generate_max_width_utilities, generate_min_height_utilities,
    generate_min_width_utilities, generate_padding_utilities, generate_space_utilities,
    generate_width_utilities,
};
use utils::preflight::generate_preflight;
use utils::responsive::wrap_with_responsive_variants;
use utils::text::generate_text_color_utilities;
use utils::variants::{
    generate_active_variants, generate_dark_variants, generate_focus_variants,
    generate_hover_variants,
};

fn generate_base_utilities() -> String {
    [
        generate_display_utilities(),
        generate_position_utilities(),
        generate_flex_direction_utilities(),
        generate_justify_content_utilities(),
        generate_align_items_utilities(),
        generate_grid_utilities(),
        generate_gap_utilities(),
        generate_padding_utilities(),
        generate_margin_utilities(),
        generate_space_utilities(),
        generate_width_utilities(),
        generate_min_width_utilities(),
        generate_max_width_utilities(),
        generate_height_utilities(),
        generate_min_height_utilities(),
        generate_max_height_utilities(),
        generate_font_family_utilities(),
        generate_font_size_utilities(),
        generate_font_weight_utilities(),
        generate_font_style_utilities(),
        generate_text_alignment_utilities(),
        generate_line_height_utilities(),
        generate_text_color_utilities(),
        generate_bg_color_utilities(),
        generate_background_gradient_utilities(),
        generate_border_radius_utilities(),
        generate_border_corner_radius_utilities(),
        generate_border_width_utilities(),
        generate_border_color_utilities(),
        generate_border_style_utilities(),
        generate_shadow_utilities(),
        generate_outline_utilities(),
        generate_overflow_utilities(),
        generate_opacity_utilities(),
        generate_cursor_utilities(),
        generate_transition_utilities(),
        generate_transform_utilities(),
        generate_object_utilities(),
        generate_interactivity_utilities(),
    ]
    .concat()
}

fn generate_color_utilities() -> String {
    [
        generate_text_color_utilities(),
        generate_bg_color_utilities(),
        generate_border_color_utilities(),
        generate_background_gradient_utilities(),
    ]
    .concat()
}

fn generate_interactive_utilities() -> String {
    [
        generate_color_utilities(),
        generate_shadow_utilities(),
        generate_opacity_utilities(),
        generate_font_style_utilities(),
        generate_transform_utilities(),
        generate_cursor_utilities(),
        generate_outline_utilities(),
        generate_border_style_utilities(),
        generate_border_width_utilities(),
    ]
    .concat()
}

fn generate_dark_utilities() -> String {
    [
        generate_color_utilities(),
        generate_display_utilities(),
        generate_shadow_utilities(),
        generate_opacity_utilities(),
    ]
    .concat()
}

pub fn minify_css(css: &str) -> String {
    css.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("")
}

pub fn generate_css() -> String {
    let base_css = generate_base_utilities();
    let interactive_css = generate_interactive_utilities();
    let color_css = generate_color_utilities();
    let hover_css = generate_hover_variants(&interactive_css);
    let focus_css = generate_focus_variants(&interactive_css);
    let active_css = generate_active_variants(&interactive_css);
    let dark_css = generate_dark_variants(&generate_dark_utilities());
    let hover_color_css = generate_hover_variants(&color_css);

    let responsive_css =
        wrap_with_responsive_variants(&format!("{base_css}{hover_color_css}{dark_css}"));

    format!(
        "{}{}{}{}{}{}{}{}",
        generate_preflight(),
        generate_container_utilities(),
        base_css,
        hover_css,
        focus_css,
        active_css,
        dark_css,
        responsive_css
    )
}

#[cfg(test)]
mod tests {
    use super::{generate_css, minify_css};

    #[test]
    fn generates_core_utilities() {
        let css = generate_css();
        assert!(css.contains(".bg-red-500 { background-color: #ef4444; }"));
        assert!(css.contains(".text-blue-600 { color: #2563eb; }"));
        assert!(css.contains(".p-4 { padding: 1rem; }"));
        assert!(css.contains(".mt-4 { margin-top: 1rem; }"));
        assert!(css.contains(".w-full { width: 100%; }"));
        assert!(css.contains(".min-h-screen { min-height: 100vh; }"));
        assert!(css.contains(".hidden { display: none; }"));
        assert!(css.contains(".flex { display: flex; }"));
        assert!(css.contains(".grid-cols-3 { grid-template-columns: repeat(3, minmax(0, 1fr)); }"));
        assert!(css.contains(".gap-4 { gap: 1rem; }"));
    }

    #[test]
    fn borders_include_style_so_they_render() {
        let css = generate_css();
        assert!(css.contains(".border { border-width: 1px; border-style: solid; }"));
        assert!(css.contains(".border-gray-200 { border-color: #e5e7eb; }"));
    }

    #[test]
    fn hover_focus_and_active_variants_are_valid_css() {
        let css = generate_css();
        assert!(css.contains(".hover\\:bg-red-500:hover { background-color: #ef4444; }"));
        assert!(css.contains(".focus\\:text-blue-600:focus { color: #2563eb; }"));
        assert!(css.contains(".active\\:opacity-75:active { opacity: 0.75; }"));
        assert!(!css.contains(".hover:bg { :hover; }"));
        assert!(!css.contains("background-color: red-500;"));
    }

    #[test]
    fn dark_mode_and_gradients_work() {
        let css = generate_css();
        assert!(css.contains(".dark\\:bg-gray-900 { background-color: #111827; }"));
        assert!(css.contains(".dark .dark\\:text-white { color: #ffffff; }"));
        assert!(css.contains(".from-red-400 { --rusc-gradient-from: #f87171; }"));
        assert!(css.contains(".to-blue-500 { --rusc-gradient-to: #3b82f6; }"));
        assert!(css.contains("--rusc-gradient-from"));
        assert!(!css.contains("--tw-gradient-stops"));
    }

    #[test]
    fn responsive_variants_escape_class_names() {
        let css = generate_css();
        assert!(css.contains(".md\\:flex { display: flex; }"));
        assert!(
            css.contains(".lg\\:grid-cols-3 { grid-template-columns: repeat(3, minmax(0, 1fr)); }")
        );
        assert!(css.contains(".sm\\:hover\\:bg-blue-500:hover { background-color: #3b82f6; }"));
        assert!(css.contains("@media (min-width: 768px)"));
        assert!(css.contains(".p-0\\.5 { padding: 0.125rem; }"));
        assert!(css.contains(".w-1\\/2 { width: 50%; }"));
        assert!(!css.contains(".hover\\:p-4:hover"));
        assert!(!css.contains(".dark\\:p-4"));
    }

    #[test]
    fn stylesheet_stays_cdn_sized() {
        let css = minify_css(&generate_css());
        assert!(
            css.len() < 2_500_000,
            "minified CSS is {} bytes, expected a lighter CDN build",
            css.len()
        );
    }
}
