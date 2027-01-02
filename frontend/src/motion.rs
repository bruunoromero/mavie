//! Moves Mavie from pose to pose, and lets them breathe, blink and wave in between.
//!
//! Everything that moves Mavie belongs in [`Motion`], so that [`move_mavie`] can keep it
//! cheap: nothing runs while the app is hidden, below an open page or with reduced motion, and
//! at rest it draws only a few times a second.

use leptos::{ev, prelude::*};
use mavie_rules::Celebration;
use std::{f64::consts::PI, time::Duration};

/// How Mavie holds themselves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    ArmsUp,
    Standing,
    Waving,
    Sitting,
    Sleeping,
}

/// In Mavie's own square, 512 wide, if nothing else is said.
pub type Point = [f64; 2];

/// Where Mavie is, with each of their parts. Any shape in between two others can be drawn too.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shape {
    /// Left foot, left hand, waist, right hand, right foot: the line of the body.
    pub body: [Point; 5],
    pub head: Point,
    /// How far the head leans to the right, in degrees.
    pub tilt: f64,
    /// The left top corner of their own square, in the scene's square of 400.
    pub at: Point,
}

impl Shape {
    fn numbers(&mut self) -> impl Iterator<Item = &mut f64> {
        let points = self.body.iter_mut().chain([&mut self.head, &mut self.at]);
        points.flatten().chain([&mut self.tilt])
    }
}

impl Pose {
    #[rustfmt::skip]
    fn shape(self, at: Point) -> Shape {
        let (body, head) = match self {
            Self::ArmsUp =>
                ([[142., 394.], [130., 150.], [256., 300.], [382., 150.], [370., 394.]], [256., 150.]),
            Self::Standing =>
                ([[150., 394.], [146., 232.], [256., 316.], [366., 232.], [362., 394.]], [256., 186.]),
            Self::Waving =>
                ([[150., 394.], [146., 236.], [256., 316.], [388., 157.], [362., 394.]], [250., 184.]),
            Self::Sitting =>
                ([[112., 394.], [156., 296.], [256., 356.], [356., 296.], [400., 394.]], [256., 236.]),
            Self::Sleeping =>
                ([[72., 394.], [150., 352.], [256., 384.], [362., 352.], [440., 394.]], [300., 304.]),
        };
        let tilt = if self == Self::Sleeping { 14. } else { 0. };
        Shape {
            body,
            head,
            tilt,
            at,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Smiling,
    Laughing,
    EyesClosed,
}

/// How far the whole of Mavie is from their place, above their shadow.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Leap {
    pub x: f64,
    pub y: f64,
    /// To the right, in degrees.
    pub turn: f64,
}

impl Leap {
    /// Where Mavie is once this much of a celebration is done, from 0 to 1. Each one begins
    /// and ends in their place.
    fn of(celebration: Celebration, done: f64) -> Self {
        match celebration {
            Celebration::Leaves | Celebration::Fireflies | Celebration::Birds => Self {
                y: -(done * 3. * PI).sin().abs() * 90. * (1. - done),
                ..Self::default()
            },
            Celebration::Dance => {
                let swing = (done * 6. * PI).sin();
                Self {
                    x: swing * 62. * (1. - done * 0.4),
                    y: -swing.abs() * 34.,
                    turn: swing * 13.,
                }
            }
            Celebration::Somersault => Self {
                y: -(done * PI).sin() * 210.,
                turn: 360. * done * done * (3. - 2. * done),
                ..Self::default()
            },
        }
    }

    /// The way back after `seconds`, if a celebration ended early.
    fn landing(self, seconds: f64) -> Self {
        let left = (-seconds / LANDING).exp();
        // The shorter way round.
        let turn = if self.turn > 180. {
            self.turn - 360.
        } else {
            self.turn
        };
        let next = Self {
            x: self.x * left,
            y: self.y * left,
            turn: turn * left,
        };
        let has_landed = [next.x, next.y, next.turn]
            .iter()
            .all(|distance| distance.abs() < ARRIVED);
        if has_landed { Self::default() } else { next }
    }
}

/// What to draw at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Figure {
    pub leap: Leap,
    pub shape: Shape,
    pub face: Face,
}

/// When to draw again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pace {
    /// At the next frame of the screen.
    Smooth,
    /// After [`REST`], which is enough for breathing.
    Resting,
    /// Not until something changes.
    Still,
}

const REST: Duration = Duration::from_millis(100);
/// Time that passed unseen, such as while the phone was busy, isn't caught up with.
const LONGEST_STEP: f64 = 0.1;

/// Pulls each part towards its place, and slows it down. It goes a little too far first.
const PULL: f64 = 250.;
const DRAG: f64 = 15.;
/// Short enough for the pull to stay stable, also on a slow phone.
const PULL_STEP: f64 = 1. / 120.;
/// Below this distance, and this speed per second, a part has arrived.
const ARRIVED: f64 = 0.3;
const STOPPED: f64 = 3.;

const BREATH_EVERY: f64 = 5.6;
const BREATH_DEPTH: f64 = 4.;

const BLINK_EVERY: f64 = 4.2;
const BLINK_FOR: f64 = 0.15;

/// They wave twice, and then hold the arm up for a while.
const WAVE_EVERY: f64 = 5.;
const WAVE_FOR: f64 = 2.1;
const WAVE_WIDTH: f64 = 24.;

/// First the arms go up, and then they leap.
const LEAP_AFTER: f64 = 0.1;
const LEAP_FOR: f64 = 1.5;
/// Two thirds of the way back to the ground take this long.
const LANDING: f64 = 0.06;

/// Mavie between two moments. All times are in seconds.
struct Motion {
    pose: Pose,
    /// Where they stand, or are going.
    at: Point,
    shape: Shape,
    /// How fast each number of `shape` changes.
    speed: Shape,
    is_moving: bool,
    /// The time spent being seen, which breathing and blinking go by.
    age: f64,
    /// `age` when the pose began.
    posed_at: f64,
    /// The one that is playing, and `age` when it began.
    celebration: Option<(Celebration, f64)>,
    leap: Leap,
}

impl Motion {
    fn new(pose: Pose, at: Point) -> Self {
        Self {
            pose,
            at,
            shape: pose.shape(at),
            speed: Shape::default(),
            is_moving: false,
            age: 0.,
            posed_at: 0.,
            celebration: None,
            leap: Leap::default(),
        }
    }

    fn take(&mut self, pose: Pose) {
        if pose != self.pose {
            self.pose = pose;
            self.is_moving = true;
            self.posed_at = self.age;
        }
    }

    fn go(&mut self, at: Point) {
        if at != self.at {
            self.at = at;
            self.is_moving = true;
        }
    }

    fn celebrate(&mut self, celebration: Option<Celebration>) {
        self.celebration = celebration.map(|celebration| (celebration, self.age));
    }

    /// Is back on the ground at once, and stays there.
    fn land(&mut self) {
        self.celebration = None;
        self.leap = Leap::default();
    }

    /// Goes straight to the pose.
    fn arrive(&mut self) {
        self.shape = self.pose.shape(self.at);
        self.speed = Shape::default();
        self.is_moving = false;
    }

    fn advance(&mut self, seconds: f64) {
        self.age += seconds;
        self.leap = match self.celebration {
            Some((celebration, began_at)) => {
                let done = (self.age - began_at - LEAP_AFTER) / LEAP_FOR;
                Leap::of(celebration, done.clamp(0., 1.))
            }
            None => self.leap.landing(seconds),
        };
        if !self.is_moving || seconds <= 0. {
            return;
        }
        let steps = (seconds / PULL_STEP).ceil();
        let step = seconds / steps;
        let mut goal = self.pose.shape(self.at);
        let mut has_arrived = true;
        let parts = self.shape.numbers().zip(self.speed.numbers());
        for ((at, speed), goal) in parts.zip(goal.numbers()) {
            for _ in 0..steps as u32 {
                *speed += ((*goal - *at) * PULL - *speed * DRAG) * step;
                *at += *speed * step;
            }
            has_arrived &= (*goal - *at).abs() < ARRIVED && speed.abs() < STOPPED;
        }
        if has_arrived {
            self.arrive();
        }
    }

    /// Mavie holding the pose, without breath or blink.
    fn still(&self) -> Figure {
        let face = match self.pose {
            Pose::ArmsUp => Face::Laughing,
            Pose::Standing | Pose::Waving | Pose::Sitting => Face::Smiling,
            Pose::Sleeping => Face::EyesClosed,
        };
        Figure {
            leap: self.leap,
            shape: self.shape,
            face,
        }
    }

    fn figure(&self) -> Figure {
        let Figure {
            leap,
            mut shape,
            mut face,
        } = self.still();

        // The feet stay on the ground.
        let breath = (self.age * 2. * PI / BREATH_EVERY).sin() * BREATH_DEPTH;
        let [_, left_hand, waist, right_hand, _] = &mut shape.body;
        for [_, y] in [left_hand, waist, right_hand, &mut shape.head] {
            *y += breath;
        }
        if let Some(waved) = self.waved() {
            // Starts and ends gently.
            let width = (waved * PI).sin() * WAVE_WIDTH;
            shape.body[3][0] += (waved * 4. * PI).sin() * width;
        }
        // Never right at the start.
        if face == Face::Smiling && self.age % BLINK_EVERY > BLINK_EVERY - BLINK_FOR {
            face = Face::EyesClosed;
        }
        Figure { leap, shape, face }
    }

    /// How much of a wave is done, from 0 to 1, while there is one.
    fn waved(&self) -> Option<f64> {
        let waved = (self.age - self.posed_at) % WAVE_EVERY / WAVE_FOR;
        (self.pose == Pose::Waving && waved < 1.).then_some(waved)
    }

    fn pace(&self) -> Pace {
        let is_leaping = self.celebration.is_some() || self.leap != Leap::default();
        if self.is_moving || is_leaping || self.waved().is_some() {
            Pace::Smooth
        } else {
            Pace::Resting
        }
    }
}

enum Next {
    Frame(AnimationFrameRequestHandle),
    Timeout(TimeoutHandle),
}

impl Next {
    fn cancel(self) {
        match self {
            Self::Frame(frame) => frame.cancel(),
            Self::Timeout(timeout) => timeout.clear(),
        }
    }
}

/// What to draw from now on, for as long as the component that asks is on the page. They
/// begin in the first pose, at the first place, and move to each one that follows. They leap for
/// as long as `celebration` says how, and stop while `is_covered`.
pub fn move_mavie(
    pose: Signal<Pose>,
    at: Signal<Point>,
    celebration: Signal<Option<Celebration>>,
    is_covered: Signal<bool>,
) -> ReadSignal<Figure> {
    let motion = Motion::new(pose.get_untracked(), at.get_untracked());
    let (figure, set_figure) = signal(motion.still());
    let player = Player {
        motion: StoredValue::new(motion),
        figure: set_figure,
        is_covered,
        drawn_at: StoredValue::new(None),
        next: StoredValue::new(None),
    };
    Effect::new(move |_| {
        let (pose, at) = (pose.get(), at.get());
        player.motion.update_value(|motion| {
            motion.take(pose);
            motion.go(at);
        });
        player.play();
    });
    Effect::new(move |_| {
        let celebration = celebration.get();
        player
            .motion
            .update_value(|motion| motion.celebrate(celebration));
        player.play();
    });
    Effect::new(move |_| {
        is_covered.track();
        player.play();
    });
    let visibility = window_event_listener(ev::visibilitychange, move |_| player.play());
    on_cleanup(move || {
        visibility.remove();
        player.stop();
    });
    figure
}

#[derive(Clone, Copy)]
struct Player {
    motion: StoredValue<Motion>,
    figure: WriteSignal<Figure>,
    is_covered: Signal<bool>,
    /// When it was last drawn, unless it has stopped since.
    drawn_at: StoredValue<Option<f64>>,
    /// The one thing that is waiting to draw again.
    next: StoredValue<Option<Next>>,
}

impl Player {
    fn stop(self) {
        if let Some(next) = self.next.try_update_value(Option::take).flatten() {
            next.cancel();
        }
    }

    /// Draws, and goes on for as long as something moves. Call it when that may have begun
    /// or ended.
    fn play(self) {
        // An effect may still run once after its page was closed. What it began could never be
        // stopped.
        if self.next.is_disposed() {
            return;
        }
        self.stop();
        if document().hidden() || self.is_covered.get_untracked() {
            self.motion.update_value(Motion::land);
            // This is what the owner sees first when they come back.
            self.figure.set(self.motion.with_value(Motion::figure));
            self.drawn_at.set_value(None);
            return;
        }
        let pace = if wants_stillness() {
            self.motion.update_value(|motion| {
                motion.land();
                motion.arrive();
            });
            self.figure.set(self.motion.with_value(Motion::still));
            Pace::Still
        } else {
            let now = seconds();
            let before = self.drawn_at.get_value().unwrap_or(now);
            let passed = (now - before).clamp(0., LONGEST_STEP);
            self.drawn_at.set_value(Some(now));
            self.motion.update_value(|motion| motion.advance(passed));
            self.figure.set(self.motion.with_value(Motion::figure));
            self.motion.with_value(Motion::pace)
        };
        let play = move || self.play();
        self.next.set_value(match pace {
            Pace::Smooth => request_animation_frame_with_handle(play)
                .ok()
                .map(Next::Frame),
            Pace::Resting => set_timeout_with_handle(play, REST).ok().map(Next::Timeout),
            Pace::Still => {
                self.drawn_at.set_value(None);
                None
            }
        });
    }
}

/// Whether the owner's phone asks for reduced motion.
pub fn wants_stillness() -> bool {
    let query = window().match_media("(prefers-reduced-motion: reduce)");
    query.ok().flatten().is_some_and(|query| query.matches())
}

/// A clock that nobody can set.
fn seconds() -> f64 {
    window().performance().map_or(0., |clock| clock.now()) / 1000.
}
