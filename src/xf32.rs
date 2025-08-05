use std::sync::{
    OnceLock,
    atomic::{AtomicUsize, Ordering},
};

static ADDS: OnceLock<AtomicUsize> = OnceLock::new();
static MULS: OnceLock<AtomicUsize> = OnceLock::new();

#[derive(Clone, Default)]
pub struct Xf32 {
    f: f32,
}

pub struct Stats {
    pub adds: usize,
    pub muls: usize,
}

impl Xf32 {
    pub fn new(f: f32) -> Self {
        Self { f }
    }

    #[allow(unused)]
    pub fn stats() -> Stats {
        let ac = ADDS.get_or_init(|| AtomicUsize::new(0));
        let mc = MULS.get_or_init(|| AtomicUsize::new(0));
        Stats {
            adds: ac.load(Ordering::Relaxed),
            muls: mc.load(Ordering::Relaxed),
        }
    }
}

impl std::fmt::Display for Xf32 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.3}", self.f)
    }
}

impl std::ops::Add for Xf32 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        let ac = ADDS.get_or_init(|| AtomicUsize::new(0));
        ac.fetch_add(1, Ordering::Relaxed);
        Self { f: self.f + rhs.f }
    }
}

impl std::ops::Mul for Xf32 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        let mc = MULS.get_or_init(|| AtomicUsize::new(0));
        mc.fetch_add(1, Ordering::Relaxed);
        Self { f: self.f * rhs.f }
    }
}
