//! The three wheel models the ticket 08 prototype compares, driven from GPUI's raw
//! `ScrollWheelEvent` deltas the same way the egui prototype drives its own.
//!
//! The interesting part for the toolkit comparison is who owns time: egui repaints every frame, so
//! the prototype's easing runs from `frame()`. GPUI repaints on demand, so a glide needs a driver
//! of its own — here a 16 ms timer task that stops as soon as nothing moves, which is also how the
//! idle cost stays at zero.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScrollModel {
    Instant,
    Smooth,
    Inertia,
}

impl ScrollModel {
    pub fn all() -> [ScrollModel; 3] {
        [ScrollModel::Instant, ScrollModel::Smooth, ScrollModel::Inertia]
    }

    pub fn label(self) -> &'static str {
        match self {
            ScrollModel::Instant => "Instant",
            ScrollModel::Smooth => "Smooth",
            ScrollModel::Inertia => "Inertia",
        }
    }

    pub fn next(self) -> Self {
        match self {
            ScrollModel::Instant => ScrollModel::Smooth,
            ScrollModel::Smooth => ScrollModel::Inertia,
            ScrollModel::Inertia => ScrollModel::Instant,
        }
    }
}

pub struct Scroll {
    pub model: ScrollModel,
    pub offset: f32,
    target: f32,
    velocity: f32,
}

impl Scroll {
    pub fn new(model: ScrollModel) -> Self {
        Self {
            model,
            offset: 0.0,
            target: 0.0,
            velocity: 0.0,
        }
    }

    pub fn set_model(&mut self, model: ScrollModel) {
        self.model = model;
        self.target = self.offset;
        self.velocity = 0.0;
    }

    /// A wheel notch, in pixels. GPUI reports the scroll as a delta with the same sign as a
    /// trackpad swipe, so a positive `dy` scrolls towards the end of the piece.
    pub fn wheel(&mut self, dy: f32) {
        match self.model {
            ScrollModel::Instant => {
                self.offset += dy;
                self.target = self.offset;
                self.velocity = 0.0;
            }
            ScrollModel::Smooth => {
                self.target += dy;
            }
            ScrollModel::Inertia => {
                // The notch moves the view at once, then the velocity carries it: a notch the
                // other way has to reverse immediately, so the velocity is replaced, not added.
                self.offset += dy;
                self.target = self.offset;
                self.velocity = dy * 1.4;
            }
        }
    }

    /// Advance one frame. Returns whether another frame is needed.
    pub fn tick(&mut self) -> bool {
        match self.model {
            ScrollModel::Instant => {
                self.target = self.offset;
                false
            }
            ScrollModel::Smooth => {
                let delta = self.target - self.offset;
                if delta.abs() < 0.5 {
                    self.offset = self.target;
                    return false;
                }
                self.offset += delta * 0.35;
                true
            }
            ScrollModel::Inertia => {
                if self.velocity.abs() < 0.3 {
                    self.velocity = 0.0;
                    return false;
                }
                self.offset += self.velocity;
                self.velocity *= 0.88;
                true
            }
        }
    }

    pub fn clamp(&mut self, max: f32) {
        let max = max.max(0.0);
        self.offset = self.offset.clamp(0.0, max);
        self.target = self.target.clamp(0.0, max);
        if self.offset != self.target && matches!(self.model, ScrollModel::Smooth) {
            return;
        }
        self.velocity = 0.0;
    }

    pub fn jump_to(&mut self, offset: f32) {
        self.offset = offset;
        self.target = offset;
        self.velocity = 0.0;
    }
}
