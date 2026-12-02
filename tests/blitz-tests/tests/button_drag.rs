//! As in browsers, a drag that starts inside a button selects no text, so releasing it
//! still clicks the button. A drag from outside can still select the button's text.

use blitz_test_harness::{Harness, mouse_pointer_event};
use blitz_traits::events::UiEvent;

const HTML: &str = r#"<body style="margin:0">
    <p id="before" style="margin:0">Before text</p>
    <button id="button" style="width:200px">Normal button</button>
</body>"#;

fn selected_text(harness: &Harness) -> String {
    harness.base().get_selected_text().unwrap_or_default()
}

#[test]
fn a_drag_inside_a_button_selects_nothing_and_clicks_it() {
    let mut harness = Harness::from_html(HTML);
    let button = harness.layout_rect("#button");
    let y = button.center().1;
    let events = harness.dispatch_recorded([
        UiEvent::PointerDown(mouse_pointer_event(button.x + 20.0, y)),
        UiEvent::PointerMove(mouse_pointer_event(button.x + 80.0, y)),
        UiEvent::PointerUp(mouse_pointer_event(button.x + 150.0, y)),
    ]);
    assert!(events.iter().any(|name| name == "click"), "{events:?}");
    assert_eq!(selected_text(&harness), "");
}

#[test]
fn a_drag_from_outside_still_selects_the_button_text() {
    let mut harness = Harness::from_html(HTML);
    let before = harness.layout_rect("#before");
    let button = harness.layout_rect("#button");
    harness.drag(
        (before.x + 2.0, before.center().1),
        (button.x + 190.0, button.center().1),
        10,
    );
    let text = selected_text(&harness);
    assert!(text.contains("Normal button"), "{text:?}");
}
