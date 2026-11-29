//! Spring physics & responsive window breakpoints for M3 Expressive motion.
//!
//! Provides both stateful [`Spring`] instances and context-persisted
//! interruptible springs (`spring`, `spring_reset`) following the MD3
//! egui implementation guide.

use eframe::egui::{Context, Id};

use crate::core::MotionProfile;

/// M3 5-step responsive window width classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowClass {
    /// `< 600 dp` — Bottom Navigation Bar, single column.
    Compact,
    /// `600..840 dp` — Collapsed Navigation Rail (`80 dp`).
    Medium,
    /// `840..1200 dp` — Expanded Navigation Rail (`220 dp`).
    Expanded,
    /// `1200..1600 dp` — Expanded Rail + generous two-column split.
    Large,
    /// `>= 1600 dp` — Extra-large desktop workspace.
    ExtraLarge,
}

impl WindowClass {
    #[must_use]
    pub fn from_width(width: f32) -> Self {
        if width < 600.0 {
            Self::Compact
        } else if width < 840.0 {
            Self::Medium
        } else if width < 1200.0 {
            Self::Expanded
        } else if width < 1600.0 {
            Self::Large
        } else {
            Self::ExtraLarge
        }
    }
}

/// Second-order spring parameters (damping ratio `d`, stiffness `k`).
#[derive(Debug, Clone, Copy)]
pub struct SpringSpec {
    pub damping: f32,
    pub stiffness: f32,
}

impl SpringSpec {
    /// Small control morph / switch / splash pop.
    pub const EXPRESSIVE_FAST_SPATIAL: Self = Self {
        damping: 0.6,
        stiffness: 800.0,
    };
    /// Shared sliding pill (Nav Rail / Connected Button Group).
    pub const EXPRESSIVE_SLIDE_PILL: Self = Self {
        damping: 0.68,
        stiffness: 680.0,
    };
    /// Standard restrained sliding pill.
    pub const STANDARD_SLIDE_PILL: Self = Self {
        damping: 0.92,
        stiffness: 520.0,
    };
    /// Local panel / sidebar expansion.
    pub const EXPRESSIVE_DEFAULT_SPATIAL: Self = Self {
        damping: 0.8,
        stiffness: 380.0,
    };
    /// Back-clipped dropdown reveal (Fast-Out Slow-In, near-zero overshoot).
    pub const DROPDOWN_REVEAL: Self = Self {
        damping: 0.96,
        stiffness: 360.0,
    };
    /// State layers / colors / opacity (critically damped, zero overshoot).
    pub const EXPRESSIVE_FAST_EFFECTS: Self = Self {
        damping: 1.0,
        stiffness: 3800.0,
    };

    /// Adapts a spatial spec to the active [`MotionProfile`].
    #[must_use]
    pub fn for_profile(self, profile: MotionProfile) -> Self {
        match profile {
            MotionProfile::Expressive => self,
            MotionProfile::Standard => Self {
                damping: self.damping.max(0.92),
                stiffness: self.stiffness,
            },
            MotionProfile::Reduced => Self {
                damping: 1.0,
                stiffness: 6000.0,
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct SpringState {
    value: f32,
    velocity: f32,
}

/// Resets a context-persisted spring to an explicit `(value, velocity)`.
pub fn spring_reset(ctx: &Context, id: Id, value: f32, velocity: f32) {
    ctx.data_mut(|d| {
        d.insert_temp(id, SpringState { value, velocity });
    });
}

/// Steps a context-persisted second-order interruptible spring and returns
/// `(value, velocity)`. Requests a repaint while moving.
pub fn spring_with_velocity(ctx: &Context, id: Id, target: f32, spec: SpringSpec) -> (f32, f32) {
    let dt = ctx.input(|i| i.stable_dt).clamp(1.0 / 240.0, 1.0 / 30.0);
    let mut s = ctx.data_mut(|d| {
        d.get_temp::<SpringState>(id).unwrap_or(SpringState {
            value: target,
            velocity: 0.0,
        })
    });
    let h = dt / 4.0;
    let c = 2.0 * spec.damping * spec.stiffness.sqrt();
    for _ in 0..4 {
        let acc = -spec.stiffness * (s.value - target) - c * s.velocity;
        s.velocity += acc * h;
        s.value += s.velocity * h;
    }
    let settled = (s.value - target).abs() < 0.0005 && s.velocity.abs() < 0.001;
    if settled {
        s.value = target;
        s.velocity = 0.0;
    } else {
        ctx.request_repaint();
    }
    ctx.data_mut(|d| d.insert_temp(id, s));
    (s.value, s.velocity)
}

/// Steps a context-persisted spring and returns its current value.
pub fn spring(ctx: &Context, id: Id, target: f32, spec: SpringSpec) -> f32 {
    spring_with_velocity(ctx, id, target, spec).0
}

/// A one-dimensional stateful spring.
#[derive(Clone, Copy, Debug)]
pub struct Spring {
    /// Current position.
    pub value: f32,
    /// Rest position.
    pub target: f32,
    /// Current velocity (units per second).
    pub velocity: f32,
    stiffness: f32,
    damping: f32,
}

impl Spring {
    /// Expressive spatial spring: stiffness 800, damping ratio 0.6.
    #[must_use]
    pub fn expressive(value: f32) -> Self {
        Self::new(value, 800.0, 0.6)
    }

    /// Standard spatial spring: stiffness 420, damping ratio 0.9.
    #[must_use]
    pub fn standard(value: f32) -> Self {
        Self::new(value, 420.0, 0.9)
    }

    /// A spring with explicit stiffness and damping ratio.
    #[must_use]
    pub fn new(value: f32, stiffness: f32, damping_ratio: f32) -> Self {
        Self {
            value,
            target: value,
            velocity: 0.0,
            stiffness,
            damping: 2.0 * damping_ratio * stiffness.sqrt(),
        }
    }

    /// Retargets the spring, keeping the current velocity.
    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    /// Jumps to `value` with no velocity, for initialization.
    pub fn reset(&mut self, value: f32) {
        self.value = value;
        self.target = value;
        self.velocity = 0.0;
    }

    /// Advances by `dt` seconds and returns the new value.
    pub fn step(&mut self, dt: f32) -> f32 {
        let dt = dt.clamp(0.0, 0.05);
        let substeps = (dt / (1.0 / 240.0)).ceil().max(1.0) as usize;
        let h = dt / substeps as f32;
        for _ in 0..substeps {
            let acceleration =
                self.stiffness * (self.target - self.value) - self.damping * self.velocity;
            self.velocity += acceleration * h;
            self.value += self.velocity * h;
        }
        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
        }
        self.value
    }

    /// True when the spring has effectively stopped.
    #[must_use]
    pub fn is_settled(&self) -> bool {
        (self.value - self.target).abs() < 0.001 && self.velocity.abs() < 0.01
    }

    /// Progress in `0..=1` for animating a `0 → 1` transition.
    #[must_use]
    pub fn progress(&self) -> f32 {
        self.value.clamp(0.0, 1.0)
    }
}

/// Cubic ease-out.
#[must_use]
pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Ease-in-out cubic.
#[must_use]
pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expressive_overshoots_before_settling() {
        let mut spring = Spring::expressive(0.0);
        spring.set_target(1.0);
        let mut peak: f32 = 0.0;
        for _ in 0..200 {
            peak = peak.max(spring.step(1.0 / 120.0));
        }
        assert!(peak > 1.0, "expressive spring should overshoot, peak {peak}");
        assert!(spring.is_settled());
        assert!((spring.value - 1.0).abs() < 0.01);
    }

    #[test]
    fn standard_stays_close() {
        let mut spring = Spring::standard(0.0);
        spring.set_target(1.0);
        let mut peak: f32 = 0.0;
        for _ in 0..200 {
            peak = peak.max(spring.step(1.0 / 120.0));
        }
        assert!(peak < 1.08, "standard spring overshoot too large: {peak}");
    }
}
