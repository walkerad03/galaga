use winit::event::{ElementState, KeyEvent};
use winit::keyboard::{KeyCode as WinitKey, PhysicalKey};

#[allow(dead_code)]
#[derive(PartialEq)]
pub enum KeyCode {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    Select,
    Start,
    Space,
    Escape,
    Coin,
    P1,
    P2,
    Raw(u32),
}

#[derive(PartialEq)]
pub enum InputEvent {
    KeyDown(KeyCode),
    KeyUp(KeyCode),
}

pub(crate) fn translate_winit_key(event: &KeyEvent) -> Option<InputEvent> {
    let key = match event.physical_key {
        PhysicalKey::Code(WinitKey::ArrowUp | WinitKey::KeyW) => KeyCode::Up,
        PhysicalKey::Code(WinitKey::ArrowDown | WinitKey::KeyS) => KeyCode::Down,
        PhysicalKey::Code(WinitKey::ArrowLeft | WinitKey::KeyA) => KeyCode::Left,
        PhysicalKey::Code(WinitKey::ArrowRight | WinitKey::KeyD) => KeyCode::Right,
        PhysicalKey::Code(WinitKey::KeyZ | WinitKey::KeyJ) => KeyCode::A,
        PhysicalKey::Code(WinitKey::KeyX | WinitKey::KeyK) => KeyCode::B,
        PhysicalKey::Code(WinitKey::Enter) => KeyCode::Start,
        PhysicalKey::Code(WinitKey::ShiftRight) => KeyCode::Select,
        PhysicalKey::Code(WinitKey::Space) => KeyCode::Space,
        PhysicalKey::Code(WinitKey::Escape) => KeyCode::Escape,
        PhysicalKey::Code(WinitKey::KeyC) => KeyCode::Coin,
        PhysicalKey::Code(WinitKey::Digit1) => KeyCode::P1,
        PhysicalKey::Code(WinitKey::Digit2) => KeyCode::P2,
        _ => return None,
    };

    match event.state {
        ElementState::Pressed => Some(InputEvent::KeyDown(key)),
        ElementState::Released => Some(InputEvent::KeyUp(key)),
    }
}
