//! Moves Mavie from pose to pose, and lets them breathe, blink and wave in between.
//!
//! Everything that moves Mavie belongs in [`Motion`], so that [`move_mavie`] can keep it
//! cheap: nothing runs while the app is hidden or with reduced motion, and at rest it
//! draws only a few times a second.

use leptos::{ev, prelude::*};
use std::{f64::consts::PI, time::Duration};

/// How Mavie holds themselves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    dead_code,
    reason = "the first page to invite or console needs the others"
)]
pub enum Pose {
    ArmsUp,
    Standing,
    Waving,
    Sitting,
    Sleeping,
}

/// In Mavie's own square, 512 wide.
type Point = [f64; 2];

/// Where each part of Mavie is. Any shape in between two others can be drawn too.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shape {
    /// Left foot, left hand, waist, right hand, right foot: the line of the body.
    pub body: [Point; 5],
    pub head: Point,
    /// How far the head leans to the right, in degrees.
    pub tilt: f64,
}

impl Shape {
    fn numbers(&mut self) -> impl Iterator<Item = &mut f64> {
        let points = self.body.iter_mut().chain([&mut self.head]);
        points.flatten().chain([&mut self.tilt])
    }
}

impl Pose {
    #[rustfmt::skip]
    fn shape(self) -> Shape {
        let (body, head) = match self {
            Self::ArmsUp =>
                ([[142., 394.], [130., 150.], [256., 300.], [382., 150.], [370., 394.]], [256., 150.]),
            Self::Standing =>
                ([[150., 394.], [146., 232.], [256., 316.], [366., 232.], [362., 394.]], [256., 186.]),
            Self::Waving =>
                ([[150., 394.], [146., 236.], [256., 316.], [388., 150.], [362., 394.]], [250., 184.]),
            Self::Sitting =>
                ([[112., 394.], [156., 296.], [256., 356.], [356., 296.], [400., 394.]], [256., 236.]),
            Self::Sleeping =>
                ([[72., 394.], [150., 352.], [256., 384.], [362., 352.], [440., 394.]], [300., 304.]),
        };
        let tilt = if self == Self::Sleeping { 14. } else { 0. };
        Shape { body, head, tilt }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Smiling,
    Laughing,
    EyesClosed,
}

/// What to draw at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Figure {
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

/// Mavie between two moments. All times are in seconds.
struct Motion {
    pose: Pose,
    shape: Shape,
    /// How fast each number of `shape` changes.
    speed: Shape,
    is_moving: bool,
    /// The time spent being seen, which breathing and blinking go by.
    age: f64,
    /// `age` when the pose began.
    posed_at: f64,
}

impl Motion {
    fn new(pose: Pose) -> Self {
        Self {
            pose,
            shape: pose.shape(),
            speed: Shape::default(),
            is_moving: false,
            age: 0.,
            posed_at: 0.,
        }
    }

    fn take(&mut self, pose: Pose) {
        if pose != self.pose {
            self.pose = pose;
            self.is_moving = true;
            self.posed_at = self.age;
        }
    }

    /// Goes straight to the pose, for reduced motion.
    fn arrive(&mut self) {
        self.shape = self.pose.shape();
        self.speed = Shape::default();
        self.is_moving = false;
    }

    fn advance(&mut self, seconds: f64) {
        self.age += seconds;
        if !self.is_moving || seconds <= 0. {
            return;
        }
        let steps = (seconds / PULL_STEP).ceil();
        let step = seconds / steps;
        let mut goal = self.pose.shape();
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
            shape: self.shape,
            face,
        }
    }

    fn figure(&self) -> Figure {
        let Figure {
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
        Figure { shape, face }
    }

    /// How much of a wave is done, from 0 to 1, while there is one.
    fn waved(&self) -> Option<f64> {
        let waved = (self.age - self.posed_at) % WAVE_EVERY / WAVE_FOR;
        (self.pose == Pose::Waving && waved < 1.).then_some(waved)
    }

    fn pace(&self) -> Pace {
        if self.is_moving || self.waved().is_some() {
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
/// begin in the first pose and move to each one that follows.
pub fn move_mavie(pose: Signal<Pose>) -> ReadSignal<Figure> {
    let motion = Motion::new(pose.get_untracked());
    let (figure, set_figure) = signal(motion.still());
    let player = Player {
        motion: StoredValue::new(motion),
        figure: set_figure,
        drawn_at: StoredValue::new(None),
        next: StoredValue::new(None),
    };
    Effect::new(move |_| {
        let pose = pose.get();
        player.motion.update_value(|motion| motion.take(pose));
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
        self.stop();
        if document().hidden() {
            self.drawn_at.set_value(None);
            return;
        }
        let pace = if wants_stillness() {
            self.motion.update_value(Motion::arrive);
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
fn wants_stillness() -> bool {
    let query = window().match_media("(prefers-reduced-motion: reduce)");
    query.ok().flatten().is_some_and(|query| query.matches())
}

/// A clock that nobody can set.
fn seconds() -> f64 {
    window().performance().map_or(0., |clock| clock.now()) / 1000.
}
