//! Decides, button event by button event, when the ring opens, what it
//! selects and when it runs, and which events reach the other apps.
//!
//! The ring is opened by holding a trigger: the middle button, or a
//! trackpad click made with three fingers.
//!
//! - A short trigger click is held back and replayed, so apps still get it.
//! - Moving with the trigger down before the ring opens is a normal drag
//!   (panning, autoscroll, selecting): the press is replayed and the rest
//!   passes through.
//! - Holding the trigger first shows a short progress circle around the
//!   pointer, then opens the ring there. Releasing it towards a slice runs
//!   that slice. Releasing it in the center closes the ring, or, with
//!   `stay_open`, keeps it open: a click then runs the slice the pointer
//!   points at, and a click in the center or a right click closes it.

use std::time::{Duration, Instant};

use crate::ring::slice_at;

/// How far the pointer may move during a middle press before it counts as
/// a drag instead of a hold.
pub const DRAG_SLOP: f64 = 6.0;

/// How long the middle button must be down before the progress circle
/// shows, so ordinary middle clicks never flash it.
pub const ARM_AFTER: Duration = Duration::from_millis(60);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
    /// The mouse button chosen to open the ring: the middle button unless
    /// the settings pick another one.
    Middle,
    /// A trackpad click made with three fingers. Apps see it as a left click.
    ThreeFinger,
    /// Any other mouse button; always passed through.
    Other,
}

impl Button {
    fn bit(self) -> u8 {
        match self {
            Button::Left => 1,
            Button::Right => 2,
            Button::Middle => 4,
            Button::ThreeFinger => 8,
            Button::Other => 0,
        }
    }

    /// Whether holding this button opens the ring.
    pub fn is_trigger(self) -> bool {
        matches!(self, Button::Middle | Button::ThreeFinger)
    }

    /// The button apps get when a press of this one is replayed.
    pub fn replayed_as(self) -> Button {
        match self {
            Button::ThreeFinger => Button::Left,
            other => other,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Down(Button),
    Up(Button),
    Moved,
}

/// What the platform layer should do after an input.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Effect {
    /// Post a press and release of `button` at `at`, for a click that was
    /// too short to open the ring.
    ReplayClick { button: Button, at: Point },
    /// Post a press of `button` at `at`; the drag that follows passes through.
    ReplayDown { button: Button, at: Point },
    /// Show the progress circle centered on this point; the ring opens there
    /// after `remaining`, unless the press turns out to be a click or a drag.
    Arm { center: Point, remaining: Duration },
    /// Show the ring centered on this point.
    Open(Point),
    Select(Option<usize>),
    /// Hide the ring and run this slice.
    Run(usize),
    /// Hide the ring or the progress circle without running anything.
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Idle,
    /// `armed` once the progress circle is showing.
    Pending { button: Button, origin: Point, since: Instant, armed: bool },
    /// A drag the ring stays out of until `button` is released.
    Dragging { button: Button },
    Open { center: Point, selected: Option<usize>, sticky: bool },
}

pub struct Trigger {
    state: State,
    /// Buttons whose press was held back, so their release is held back too
    /// and apps never see half a click.
    held_back: u8,
    stay_open: bool,
}

impl Default for Trigger {
    fn default() -> Self {
        Self::new()
    }
}

impl Trigger {
    pub const fn new() -> Self {
        Self { state: State::Idle, held_back: 0, stay_open: true }
    }

    /// Whether releasing the trigger in the center keeps the ring open.
    pub fn set_stay_open(&mut self, on: bool) {
        self.stay_open = on;
    }

    pub fn is_open(&self) -> bool {
        matches!(self.state, State::Open { .. })
    }

    /// Feeds one mouse event at pointer position `at`. `count` is the number
    /// of slices. Returns whether the event should reach other apps.
    pub fn handle(&mut self, input: Input, at: Point, now: Instant, count: usize, effects: &mut Vec<Effect>) -> bool {
        match input {
            Input::Moved => {
                self.moved(at, count, effects);
                true
            }
            Input::Down(button) => {
                let hold_back = self.down(button, at, now, effects);
                if hold_back {
                    self.held_back |= button.bit();
                }
                !hold_back
            }
            Input::Up(button) => {
                self.up(button, effects);
                let held_back = self.held_back & button.bit() != 0;
                self.held_back &= !button.bit();
                !held_back
            }
        }
    }

    /// Called regularly; shows the progress circle, then opens the ring once
    /// the middle button has been held for `hold` without moving.
    pub fn tick(&mut self, now: Instant, hold: Duration, effects: &mut Vec<Effect>) {
        if let State::Pending { origin, since, ref mut armed, .. } = self.state {
            let held = now.duration_since(since);
            if held >= hold {
                self.state = State::Open { center: origin, selected: None, sticky: false };
                effects.push(Effect::Open(origin));
            } else if !*armed && held >= ARM_AFTER {
                *armed = true;
                effects.push(Effect::Arm { center: origin, remaining: hold - held });
            }
        }
    }

    /// Closes the ring and forgets a pending press, e.g. when disabled.
    pub fn cancel(&mut self, effects: &mut Vec<Effect>) {
        if self.is_open() || matches!(self.state, State::Pending { armed: true, .. }) {
            effects.push(Effect::Close);
        }
        self.state = State::Idle;
    }

    fn moved(&mut self, at: Point, count: usize, effects: &mut Vec<Effect>) {
        match &mut self.state {
            State::Pending { button, origin, armed, .. } => {
                if (at.x - origin.x).hypot(at.y - origin.y) > DRAG_SLOP {
                    if *armed {
                        effects.push(Effect::Close);
                    }
                    let button = *button;
                    effects.push(Effect::ReplayDown { button: button.replayed_as(), at: *origin });
                    self.held_back &= !button.bit();
                    self.state = State::Dragging { button };
                }
            }
            State::Open { center, selected, .. } => {
                let now = slice_at(at.x - center.x, at.y - center.y, count);
                if now != *selected {
                    *selected = now;
                    effects.push(Effect::Select(now));
                }
            }
            State::Idle | State::Dragging { .. } => {}
        }
    }

    /// Returns whether the press is held back.
    fn down(&mut self, button: Button, at: Point, now: Instant, effects: &mut Vec<Effect>) -> bool {
        match self.state {
            State::Idle if button.is_trigger() => {
                self.state = State::Pending { button, origin: at, since: now, armed: false };
                true
            }
            State::Open { selected, .. } if button != Button::Other => {
                self.state = State::Idle;
                effects.push(match selected {
                    Some(i) if button != Button::Right => Effect::Run(i),
                    _ => Effect::Close,
                });
                true
            }
            _ => false,
        }
    }

    fn up(&mut self, released: Button, effects: &mut Vec<Effect>) {
        if !released.is_trigger() {
            return;
        }
        match self.state {
            State::Pending { button, origin, armed, .. } if button == released => {
                if armed {
                    effects.push(Effect::Close);
                }
                effects.push(Effect::ReplayClick { button: button.replayed_as(), at: origin });
                self.state = State::Idle;
            }
            State::Dragging { button } if button == released => self.state = State::Idle,
            State::Open { selected: Some(i), sticky: false, .. } => {
                effects.push(Effect::Run(i));
                self.state = State::Idle;
            }
            State::Open { ref mut sticky, .. } if self.stay_open => *sticky = true,
            State::Open { sticky: false, .. } => {
                effects.push(Effect::Close);
                self.state = State::Idle;
            }
            State::Open { .. } => {}
            State::Pending { .. } | State::Dragging { .. } | State::Idle => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOLD: Duration = Duration::from_millis(250);
    const N: usize = 8;

    struct Sim {
        trigger: Trigger,
        t0: Instant,
        now: Instant,
        at: Point,
        effects: Vec<Effect>,
    }

    impl Sim {
        fn new() -> Self {
            let t0 = Instant::now();
            Self { trigger: Trigger::new(), t0, now: t0, at: Point { x: 500.0, y: 500.0 }, effects: vec![] }
        }
        fn send(&mut self, input: Input) -> bool {
            self.trigger.handle(input, self.at, self.now, N, &mut self.effects)
        }
        fn wait(&mut self, ms: u64) {
            self.now += Duration::from_millis(ms);
            self.trigger.tick(self.now, HOLD, &mut self.effects);
        }
        fn move_by(&mut self, dx: f64, dy: f64) -> bool {
            self.at = Point { x: self.at.x + dx, y: self.at.y + dy };
            self.send(Input::Moved)
        }
        fn take(&mut self) -> Vec<Effect> {
            std::mem::take(&mut self.effects)
        }
    }

    const ORIGIN: Point = Point { x: 500.0, y: 500.0 };

    #[test]
    fn short_click_is_replayed() {
        let mut s = Sim::new();
        assert!(!s.send(Input::Down(Button::Middle)));
        s.wait(40);
        assert!(!s.send(Input::Up(Button::Middle)));
        assert_eq!(s.take(), vec![Effect::ReplayClick { button: Button::Middle, at: ORIGIN }], "too short to show the progress circle");
        // Nothing left over: the next left click passes untouched.
        assert!(s.send(Input::Down(Button::Left)));
        assert!(s.send(Input::Up(Button::Left)));
    }

    #[test]
    fn progress_circle_shows_then_grows_into_the_ring() {
        let mut s = Sim::new();
        s.send(Input::Down(Button::Middle));
        s.wait(30);
        assert!(s.take().is_empty());
        s.wait(70);
        assert_eq!(s.take(), vec![Effect::Arm { center: ORIGIN, remaining: Duration::from_millis(150) }]);
        s.wait(50);
        assert!(s.take().is_empty(), "armed only once");
        s.wait(150);
        assert_eq!(s.take(), vec![Effect::Open(ORIGIN)]);
    }

    #[test]
    fn progress_circle_hides_on_click_or_drag() {
        let mut s = Sim::new();
        s.send(Input::Down(Button::Middle));
        s.wait(100);
        s.take();
        s.send(Input::Up(Button::Middle));
        assert_eq!(s.take(), vec![Effect::Close, Effect::ReplayClick { button: Button::Middle, at: ORIGIN }]);

        let mut s = Sim::new();
        s.send(Input::Down(Button::Middle));
        s.wait(100);
        s.take();
        s.move_by(20.0, 0.0);
        assert_eq!(s.take(), vec![Effect::Close, Effect::ReplayDown { button: Button::Middle, at: ORIGIN }]);
    }

    #[test]
    fn early_move_becomes_a_normal_drag() {
        let mut s = Sim::new();
        assert!(!s.send(Input::Down(Button::Middle)));
        assert!(s.move_by(3.0, 0.0));
        assert!(s.take().is_empty());
        assert!(s.move_by(10.0, 0.0));
        assert_eq!(s.take(), vec![Effect::ReplayDown { button: Button::Middle, at: ORIGIN }]);
        s.wait(500);
        assert!(s.take().is_empty(), "the ring never opens during a drag");
        assert!(s.send(Input::Up(Button::Middle)), "the release matches the replayed press");
    }

    #[test]
    fn hold_flick_release_runs_the_slice() {
        let mut s = Sim::new();
        s.send(Input::Down(Button::Middle));
        s.wait(260);
        assert_eq!(s.take(), vec![Effect::Open(ORIGIN)]);
        s.move_by(80.0, 0.0);
        assert_eq!(s.take(), vec![Effect::Select(Some(2))]);
        s.move_by(5.0, 0.0);
        assert!(s.take().is_empty(), "no repeat while the slice stays the same");
        assert!(!s.send(Input::Up(Button::Middle)));
        assert_eq!(s.take(), vec![Effect::Run(2)]);
        assert!(!s.trigger.is_open());
    }

    #[test]
    fn release_in_center_keeps_ring_open_for_a_click() {
        let mut s = Sim::new();
        s.send(Input::Down(Button::Middle));
        s.wait(300);
        s.send(Input::Up(Button::Middle));
        assert_eq!(s.take(), vec![Effect::Open(ORIGIN)]);
        assert!(s.trigger.is_open());

        s.move_by(0.0, -90.0);
        assert_eq!(s.take(), vec![Effect::Select(Some(0))]);
        assert!(!s.send(Input::Down(Button::Left)), "the click is not seen by apps");
        assert!(!s.send(Input::Up(Button::Left)));
        assert_eq!(s.take(), vec![Effect::Run(0)]);
    }

    #[test]
    fn without_stay_open_release_in_center_closes() {
        let mut s = Sim::new();
        s.trigger.set_stay_open(false);
        s.send(Input::Down(Button::Middle));
        s.wait(300);
        assert!(!s.send(Input::Up(Button::Middle)));
        assert_eq!(s.take(), vec![Effect::Open(ORIGIN), Effect::Close]);
        assert!(!s.trigger.is_open());
        assert!(s.send(Input::Down(Button::Left)), "the next click reaches apps");
    }

    #[test]
    fn click_in_center_or_right_click_closes() {
        for button in [Button::Left, Button::Middle, Button::Right] {
            let mut s = Sim::new();
            s.send(Input::Down(Button::Middle));
            s.wait(300);
            s.send(Input::Up(Button::Middle));
            if button == Button::Right {
                s.move_by(80.0, 0.0);
            }
            s.take();
            assert!(!s.send(Input::Down(button)));
            assert!(!s.send(Input::Up(button)));
            assert_eq!(s.take(), vec![Effect::Close], "{button:?}");
        }
    }

    #[test]
    fn three_finger_click_opens_the_ring_and_replays_as_left() {
        let mut s = Sim::new();
        assert!(!s.send(Input::Down(Button::ThreeFinger)));
        s.wait(40);
        assert!(!s.send(Input::Up(Button::ThreeFinger)));
        assert_eq!(s.take(), vec![Effect::ReplayClick { button: Button::Left, at: ORIGIN }]);

        s.send(Input::Down(Button::ThreeFinger));
        s.move_by(20.0, 0.0);
        assert_eq!(s.take(), vec![Effect::ReplayDown { button: Button::Left, at: ORIGIN }]);
        assert!(s.send(Input::Up(Button::ThreeFinger)), "the release matches the replayed press");

        let mut s = Sim::new();
        s.send(Input::Down(Button::ThreeFinger));
        s.wait(300);
        s.move_by(0.0, 80.0);
        assert!(!s.send(Input::Up(Button::ThreeFinger)));
        assert_eq!(s.take(), vec![Effect::Open(ORIGIN), Effect::Select(Some(4)), Effect::Run(4)]);
    }

    #[test]
    fn releasing_another_trigger_does_not_end_a_press() {
        let mut s = Sim::new();
        s.send(Input::Down(Button::ThreeFinger));
        s.send(Input::Up(Button::Middle));
        s.wait(300);
        assert_eq!(s.take(), vec![Effect::Open(ORIGIN)]);
    }

    #[test]
    fn other_buttons_always_pass() {
        let mut s = Sim::new();
        s.send(Input::Down(Button::Middle));
        s.wait(300);
        assert!(s.send(Input::Down(Button::Other)));
        assert!(s.send(Input::Up(Button::Other)));
        assert!(s.trigger.is_open());
    }

    #[test]
    fn cancel_closes_an_open_ring() {
        let mut s = Sim::new();
        s.send(Input::Down(Button::Middle));
        s.wait(300);
        s.take();
        s.trigger.cancel(&mut s.effects);
        assert_eq!(s.take(), vec![Effect::Close]);
        assert!(!s.send(Input::Up(Button::Middle)), "the held-back press still swallows its release");
    }
}
