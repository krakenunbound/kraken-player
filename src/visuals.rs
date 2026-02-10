use rand::Rng;

// ───────────────────── Particles ─────────────────────
#[derive(Clone, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub radius: f32,
    pub alpha: f32,
    pub hue_shift: f32, // 0.0 - 1.0 for color variation
    pub life: f32,
    pub max_life: f32,
}

pub struct ParticleSystem {
    pub particles: Vec<Particle>,
    pub enabled: bool,
    pub max_particles: usize,
}

impl ParticleSystem {
    pub fn new() -> Self {
        Self {
            particles: Vec::new(),
            enabled: true,
            max_particles: 60,
        }
    }

    pub fn update(&mut self, width: f32, height: f32, is_playing: bool) {
        if !self.enabled {
            self.particles.clear();
            return;
        }

        let dt: f32 = 0.033;
        let mut rng = rand::thread_rng();

        // Spawn
        if is_playing && self.particles.len() < self.max_particles && rng.gen_bool(0.35) {
            self.particles.push(Particle {
                x: rng.gen_range(0.0..width),
                y: rng.gen_range(height * 0.5..height),
                vx: rng.gen_range(-0.5..0.5),
                vy: rng.gen_range(-1.5..-0.3),
                radius: rng.gen_range(1.5..4.0),
                alpha: rng.gen_range(0.3..0.7),
                hue_shift: rng.gen_range(0.0..0.1),
                life: rng.gen_range(2.0..5.0),
                max_life: 0.0, // will be set below
            });
            if let Some(p) = self.particles.last_mut() {
                p.max_life = p.life;
            }
        }

        // Update
        for p in &mut self.particles {
            p.x += p.vx;
            p.y += p.vy;
            p.life -= dt;
        }

        // Remove dead or out-of-bounds
        self.particles.retain(|p| p.life > 0.0 && p.x >= 0.0 && p.x <= width);
    }
}

// ───────────────────── Visualizer Style ─────────────────────
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisStyle {
    Bars,
    Wave,
    Circle,
}

impl VisStyle {
    pub fn cycle(self) -> Self {
        match self {
            VisStyle::Bars => VisStyle::Wave,
            VisStyle::Wave => VisStyle::Circle,
            VisStyle::Circle => VisStyle::Bars,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            VisStyle::Bars => "Bars",
            VisStyle::Wave => "Wave",
            VisStyle::Circle => "Circle",
        }
    }
}
