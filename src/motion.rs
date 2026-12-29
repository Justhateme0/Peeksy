use std::time::Instant;

pub struct Reveal {
    start: Instant,
    from: f32,
    closing: bool,
}

impl Reveal {
    pub fn open() -> Self {
        Self {
            start: Instant::now(),
            from: 0.,
            closing: false,
        }
    }

    pub fn fade_out(&mut self, now: Instant) {
        if !self.closing {
            self.from = self.value(now);
            self.closing = true;
            self.start = now;
        }
    }

    pub fn value(&self, now: Instant) -> f32 {
        let ms = now.saturating_duration_since(self.start).as_secs_f32() * 1000.;
        if self.closing {
            let t = (ms / 130.).min(1.);
            self.from * (1. - t * t)
        } else {
            let t = (ms / 200.).min(1.);
            1. - (1. - t).powi(3)
        }
    }

    pub fn closing(&self) -> bool {
        self.closing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn interrupt_without_jump() {
        let mut r = Reveal::open();
        let t = r.start + Duration::from_millis(70);
        let mid = r.value(t);
        assert!(mid > 0. && mid < 1.);
        r.fade_out(t);
        assert_eq!(r.value(t), mid);
        assert_eq!(r.value(t + Duration::from_millis(130)), 0.);
    }
}
