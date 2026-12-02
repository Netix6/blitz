//! As in browsers, text whose used `user-select` is `none` is never selected, even by a
//! drag that starts outside it. The used value comes from the nearest ancestor that
//! isn't `auto`, since the property isn't inherited.

use blitz_test_harness::Harness;

const HTML: &str = r#"<body style="margin:0">
    <p id="before" style="margin:0">Before text</p>
    <button style="user-select:none">Unselectable button</button>
    <div style="user-select:none"><p id="deep" style="margin:0"><b>Unselectable deep text</b></p></div>
    <p id="after" style="margin:0">After text</p>
</body>"#;

fn selected_text(harness: &Harness) -> String {
    harness.base().get_selected_text().unwrap_or_default()
}

#[test]
fn a_drag_across_the_page_skips_user_select_none_text() {
    let mut harness = Harness::from_html(HTML);
    let before = harness.layout_rect("#before");
    let after = harness.layout_rect("#after");
    harness.drag(
        (before.x + 2.0, before.center().1),
        (after.x + 40.0, after.center().1),
        10,
    );
    let text = selected_text(&harness);
    assert!(text.contains("Before text"), "{text:?}");
    assert!(!text.contains("Unselectable"), "{text:?}");
}

#[test]
fn a_drag_inside_a_descendant_of_user_select_none_selects_nothing() {
    let mut harness = Harness::from_html(HTML);
    let deep = harness.layout_rect("#deep");
    let y = deep.center().1;
    harness.drag((deep.x + 2.0, y), (deep.x + 100.0, y), 5);
    assert_eq!(selected_text(&harness), "");
}
