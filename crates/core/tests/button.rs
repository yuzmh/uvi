#![cfg(feature = "button")]

use una_core::Button;

#[test]
fn press_is_reported_after_the_debounce_time() {
    let mut button = Button::new();

    button.update(true, 0);
    assert!(!button.is_pressed());
    assert!(!button.took_press());

    button.update(true, 20);
    assert!(button.is_pressed());
    assert!(button.took_press());
    assert!(!button.took_press());
}

#[test]
fn bouncing_does_not_create_a_false_press() {
    let mut button = Button::new();

    button.update(true, 0);
    button.update(false, 5);
    button.update(true, 10);
    assert!(!button.is_pressed());

    button.update(true, 29);
    assert!(!button.is_pressed());

    button.update(true, 30);
    assert!(button.is_pressed());
}

#[test]
fn release_is_reported_once() {
    let mut button = Button::new();

    button.update(true, 0);
    button.update(true, 20);
    button.update(false, 40);
    assert!(button.is_pressed());

    button.update(false, 60);
    assert!(!button.is_pressed());
    assert!(button.took_release());
    assert!(!button.took_release());
}

#[test]
fn long_press_fires_once() {
    let mut button = Button::new();
    button.set_hold_time(100);

    button.update(true, 0);
    button.update(true, 20);
    assert!(!button.took_hold());

    button.update(true, 120);
    assert!(button.took_hold());
    assert!(!button.took_hold());
}

#[test]
fn held_time_and_reset_behave() {
    let mut button = Button::new();

    button.update(true, 0);
    button.update(true, 20);
    assert_eq!(button.held_ms(70), 50);

    button.reset();
    assert!(!button.is_pressed());
    assert!(!button.took_press());
    assert!(!button.took_release());
    assert!(!button.took_hold());
}
