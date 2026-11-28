use rand::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    X1,
    X2,
}

impl MouseButton {
    pub const ALL: [MouseButton; 5] = [
        MouseButton::Left,
        MouseButton::Right,
        MouseButton::Middle,
        MouseButton::X1,
        MouseButton::X2,
    ];

    pub fn label(self) -> &'static str {
        match self {
            MouseButton::Left => "Левая (ЛКМ)",
            MouseButton::Right => "Правая (ПКМ)",
            MouseButton::Middle => "Средняя (СКМ)",
            MouseButton::X1 => "Боковая 1 (X1)",
            MouseButton::X2 => "Боковая 2 (X2)",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputTarget {
    Mouse(MouseButton),
    Keyboard(u16),
}

#[derive(Clone, Debug)]
pub struct ClickerConfig {
    pub target: InputTarget,
    pub hold_ms: u64,
    pub interval_ms: u64,
    pub jitter_ms: u64,
    pub max_clicks: u64,
    pub hotkey_vk: u16,
}

impl Default for ClickerConfig {
    fn default() -> Self {
        Self {
            target: InputTarget::Mouse(MouseButton::Left),
            hold_ms: 20,
            interval_ms: 100,
            jitter_ms: 0,
            max_clicks: 0,
            hotkey_vk: 0x75, // VK_F6
        }
    }
}

/// Computes a randomized delay around `base_ms` within `±jitter_ms`, clamped at 0.
pub fn compute_delay_ms(base_ms: u64, jitter_ms: u64, rng: &mut impl Rng) -> u64 {
    if jitter_ms == 0 {
        return base_ms;
    }
    let min = base_ms.saturating_sub(jitter_ms);
    let max = base_ms.saturating_add(jitter_ms);
    rng.gen_range(min..=max)
}

/// Estimates clicks per second from hold duration and inter-click interval.
pub fn estimated_cps(hold_ms: u64, interval_ms: u64) -> f64 {
    let cycle = hold_ms.saturating_add(interval_ms);
    if cycle == 0 {
        0.0
    } else {
        1000.0 / cycle as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    #[test]
    fn delay_without_jitter_is_exact() {
        let mut rng = StdRng::seed_from_u64(42);
        assert_eq!(compute_delay_ms(100, 0, &mut rng), 100);
        assert_eq!(compute_delay_ms(0, 0, &mut rng), 0);
    }

    #[test]
    fn delay_with_jitter_stays_within_bounds() {
        let mut rng = StdRng::seed_from_u64(7);
        for _ in 0..200 {
            let d = compute_delay_ms(15, 30, &mut rng);
            assert!(d <= 45);
        }
    }

    #[test]
    fn cps_estimation_handles_zero_and_normal_values() {
        assert_eq!(estimated_cps(0, 0), 0.0);
        assert!((estimated_cps(20, 80) - 10.0).abs() < 1e-6);
    }
}
