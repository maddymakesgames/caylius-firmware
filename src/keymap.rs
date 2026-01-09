use rmk::types::action::{Action, KeyAction, MorseMode, MorseProfile};
use rmk::types::keycode::KeyCode;
use rmk::types::modifier::ModifierCombination as MC;
use rmk::{a, k, tg, th, tt, wm};
pub(crate) const COL: usize = 12;
pub(crate) const ROW: usize = 5;
pub(crate) const NUM_LAYER: usize = 6;

type Matrix = [[[KeyAction; COL]; ROW]; NUM_LAYER];

const MORSE_PROFILE: MorseProfile =
    MorseProfile::const_default().with_mode(Some(MorseMode::PermissiveHold));

macro_rules! s {
    ($k: ident) => {
        wm!($k, MC::LSHIFT)
    };
}

macro_rules! c {
    ($k: ident) => {
        wm!($k, MC::LCTRL)
    };
}

macro_rules! smt {
    ($k: ident, $m: ident) => {
        KeyAction::TapHold(
            Action::KeyWithModifier(KeyCode::$k, MC::LSHIFT),
            Action::Modifier(MC::$m),
            MORSE_PROFILE,
        )
    };
}

macro_rules! mt {
    ($k: ident, $m: ident) => {
        KeyAction::TapHold(
            Action::Key(KeyCode::$k),
            Action::Modifier(MC::$m),
            MORSE_PROFILE,
        )
    };
}

macro_rules! ___ {
    () => {
        KeyAction::Transparent
    };
}

const fn screenshot_macro() -> KeyAction {
    KeyAction::Single(Action::KeyWithModifier(
        KeyCode::PrintScreen,
        MC::new().with_left_ctrl(true).with_left_shift(true),
    ))
}

#[rustfmt::skip]
pub const fn get_default_keymap() -> Matrix {
    [
        [
            [k!(Kc1), k!(Kc2),        k!(Kc3),       k!(Kc4),        k!(Kc5),           a!(No),       a!(No), k!(Kc6),            k!(Kc7),        k!(Kc8),       k!(Kc9),        k!(Kc0) ],
            [k!(Q),   k!(W),          k!(F),         k!(P),          k!(G),             c!(C),        tg!(3), k!(J),              k!(L),          k!(U),         k!(Y),          k!(Semicolon)],
            [k!(A),   mt!(R, LALT),   mt!(S, LCTRL), mt!(T, LSHIFT), k!(D),             c!(V),        tg!(2), th!(H, Backspace),  mt!(N, LSHIFT), mt!(E, LCTRL), mt!(I, LALT),   k!(O)],
            [k!(Z),   k!(X),          k!(C),         k!(V),          k!(B),             k!(LGui),     tg!(5), k!(K),              k!(M),          k!(Comma),     k!(Dot),        k!(Slash)],
            [a!(No),  a!(No),         a!(No),        k!(Tab),        k!(Space),         tt!(1),       tt!(4), th!(Enter, Escape), k!(Backspace),  a!(No),        a!(No),         a!(No)]
        ],
        [
            [___!(), ___!(),   ___!(),   ___!(),    ___!(), ___!(), ___!(), ___!(), ___!(), ___!(), ___!(), ___!()],
            [___!(), ___!(),   k!(Up),   ___!(),    ___!(), ___!(), ___!(), ___!(), ___!(), ___!(), ___!(), ___!()],
            [___!(), k!(Left), k!(Down), k!(Right), ___!(), ___!(), ___!(), ___!(), ___!(), ___!(), ___!(), ___!()],
            [___!(), ___!(),   ___!(),   ___!(),    ___!(), ___!(), ___!(), ___!(), ___!(), ___!(), ___!(), ___!()],
            [___!(), ___!(),   ___!(),   ___!(),    ___!(), tg!(1), ___!(), ___!(), ___!(), ___!(), ___!(), ___!()]
        ],
       [
           [___!(); COL],
           [___!(), ___!(),   k!(Up),   ___!(),    ___!(), ___!(), ___!(), ___!(),     k!(A),  k!(S),  k!(D),  k!(F)],
           [___!(), k!(Left), k!(Down), k!(Right), ___!(), ___!(), ___!(), k!(LShift), k!(Z),  k!(X),  k!(C),  k!(V)],
           [___!(); COL],
           [___!(); COL]
       ],
        [
            [___!(); COL],
            [k!(Q),  k!(W),  k!(E),  k!(R),      k!(T),  ___!(),     ___!(), k!(Y),  k!(U),  k!(I),     k!(O),   k!(P)],
            [k!(A),  k!(S),  k!(D),  k!(F),      k!(G),  ___!(),     ___!(), k!(H),  k!(J),  k!(K),     k!(L),   k!(Semicolon)],
            [k!(Z),  k!(X),  k!(C),  k!(V),      k!(B),  ___!(),     ___!(), k!(N),  k!(M),  k!(Comma), k!(Dot), k!(Slash)],
            [___!(), ___!(), ___!(), k!(LCtrl),  ___!(), k!(LShift), ___!(), ___!(), ___!(), ___!(),    ___!(),  ___!()]
        ],
        [
            [k!(F1),  k!(F2),  k!(F3),          k!(F4),             k!(F5),        ___!(), ___!(), k!(F6),         k!(F7),               k!(F8),  k!(F9),  th!(F10, NumLock)],
            [s!(Kc1), s!(Kc2), s!(LeftBracket), s!(RightBracket),   k!(Backslash), ___!(), ___!(), s!(Backslash),  k!(Kp7),              k!(Kp8), k!(Kp9), k!(KpAsterisk)],
            [s!(Kc3), s!(Kc4), s!(Kc9),         smt!(Kc0, LSHIFT),  k!(Grave),     ___!(), ___!(), k!(Minus),      mt!(Kp4, LSHIFT), k!(Kp5), k!(Kp6), k!(KpPlus)],
            [s!(Kc5), s!(Kc6), k!(LeftBracket), k!(RightBracket),   k!(Quote),     ___!(), ___!(), k!(Kp0),        k!(Kp1),              k!(Kp2), k!(Kp3), k!(Equal)],
            [___!(),  ___!(),  ___!(),          ___!(),             ___!(),        ___!(), tg!(4), ___!(),         ___!(),               ___!(),  ___!(),  ___!()]
        ],
        [
            [a!(No), a!(No),           a!(No),        a!(No),             a!(No), ___!(), ___!(), a!(No),             a!(No),             a!(No),             a!(No), k!(User10)],
            [a!(No), k!(MouseWheelUp), k!(MouseUp),   k!(MouseWheelDown), a!(No), ___!(), ___!(), k!(KbVolumeDown),   k!(KbMute),         k!(KbVolumeUp),     a!(No), a!(No)],
            [a!(No), k!(MouseLeft),    k!(MouseDown), k!(MouseRight),     a!(No), ___!(), tg!(5), k!(MediaPrevTrack), k!(MediaPlayPause), k!(MediaNextTrack), a!(No), a!(No)],
            [a!(No), k!(MouseBtn1),    k!(MouseBtn3), k!(MouseBtn2),      a!(No), ___!(), ___!(), a!(No),             a!(No),             a!(No),             a!(No), a!(No)],
            [___!(); COL]
        ]
    ]
}
