//! Spring physics for M3 Expressive motion.
//!
//! Material 3 replaced fixed-duration easing with spring tokens. The two
//! profiles used here map to the spec's Expressive (visible overshoot) and
//! Standard (barely any) spatial springs. Values are integrated with a
//! semi-implicit Euler step, sub-stepped so a dropped frame cannot explode the
//! spring.

/// A one-dimensional spring.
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

    /// Retargets the spring, keeping the current velocity (so a reversal
    /// carries momentum instead of snapping).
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
            let acceleration = self.stiffness * (self.target - self.value) - self.damping * self.velocity;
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

/// Cubic ease-out, for fades where a spring would be overkill.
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
