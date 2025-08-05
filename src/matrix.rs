use std::sync::{
    OnceLock,
    atomic::{AtomicUsize, Ordering},
};

static LOADS: OnceLock<AtomicUsize> = OnceLock::new();
static STORES: OnceLock<AtomicUsize> = OnceLock::new();
static MULS: OnceLock<AtomicUsize> = OnceLock::new();

pub trait MatrixElement:
    std::fmt::Display
    + std::clone::Clone
    + std::default::Default
    + std::ops::Add<Output = Self>
    + std::ops::Mul<Output = Self>
{
}

impl<T> MatrixElement for T where
    T: std::fmt::Display
        + std::clone::Clone
        + std::default::Default
        + std::ops::Add<Output = Self>
        + std::ops::Mul<Output = Self>
{
}

enum MatrixData<'a, T> {
    Owned(Vec<T>),
    Borrowed(&'a [T]),
}

pub struct Matrix<'a, T>
where
    T: MatrixElement,
{
    cols: usize,
    lines: usize,
    data: MatrixData<'a, T>,
}

pub struct Stats {
    pub loads: usize,
    pub stores: usize,
    pub muls: usize,
}

impl<'a, T> Matrix<'a, T>
where
    T: MatrixElement,
{
    #[allow(unused)]
    pub fn dim(&self) -> (usize, usize) {
        (self.cols, self.lines)
    }

    #[allow(unused)]
    pub fn stats() -> Stats {
        let lc = LOADS.get_or_init(|| AtomicUsize::new(0));
        let sc = STORES.get_or_init(|| AtomicUsize::new(0));
        let mc = MULS.get_or_init(|| AtomicUsize::new(0));
        Stats {
            loads: lc.load(Ordering::Relaxed),
            stores: sc.load(Ordering::Relaxed),
            muls: mc.load(Ordering::Relaxed),
        }
    }

    #[inline(never)]
    #[allow(unused)]
    pub fn from(data: &'a [T], cols: usize, lines: usize) -> Self {
        let size = cols * lines;
        assert!(data.len() == size);
        Self {
            cols,
            lines,
            data: MatrixData::Borrowed(data),
        }
    }

    #[allow(unused)]
    pub fn new(cols: usize, lines: usize) -> Self {
        let size = cols * lines;
        let v = vec![T::default(); size];
        Self {
            cols,
            lines,
            data: MatrixData::Owned(v),
        }
    }

    #[allow(unused)]
    fn get(&self, c: usize, l: usize) -> T {
        let data = self.as_slice();
        let lc = LOADS.get_or_init(|| AtomicUsize::new(0));
        lc.fetch_add(1, Ordering::Relaxed);
        data[l * self.cols + c].clone()
    }

    #[allow(unused)]
    fn set(&mut self, c: usize, l: usize, v: T) {
        let cols = self.cols;
        let sc = STORES.get_or_init(|| AtomicUsize::new(0));
        sc.fetch_add(1, Ordering::Relaxed);
        self.as_mut_slice().unwrap()[l * cols + c] = v;
    }

    #[allow(unused)]
    fn size(&self) -> usize {
        return self.cols * self.lines;
    }

    #[allow(unused)]
    fn as_slice(&self) -> &[T] {
        match &self.data {
            MatrixData::Owned(vec) => vec.as_slice(),
            MatrixData::Borrowed(slice) => slice,
        }
    }

    #[allow(unused)]
    fn as_mut_slice(&mut self) -> Option<&mut [T]> {
        match &mut self.data {
            MatrixData::Owned(vec) => Some(vec.as_mut_slice()),
            MatrixData::Borrowed(_) => None, // slice empruntée = pas mutable ici
        }
    }
}

impl<'a, T> std::clone::Clone for Matrix<'a, T>
where
    T: MatrixElement,
{
    fn clone(&self) -> Self {
        let mut r = Self::new(self.cols, self.lines);
        for l in 0..self.lines {
            for c in 0..self.cols {
                r.set(c, l, self.get(c, l))
            }
        }
        r
    }
}

impl<'a, T> std::ops::Add for Matrix<'a, T>
where
    T: MatrixElement,
{
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        let c1 = self.cols;
        let l1 = self.lines;
        let c2 = rhs.cols;
        let l2 = rhs.lines;

        assert!(c1 == c2);
        assert!(l1 == l2);

        let mut r = Self::new(c1, l1);
        for l in 0..l1 {
            for c in 0..c1 {
                r.set(c, l, self.get(c, l) + rhs.get(c, l));
            }
        }

        r
    }
}

impl<'a, T> std::ops::Mul for Matrix<'a, T>
where
    T: MatrixElement,
{
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        let mc = MULS.get_or_init(|| AtomicUsize::new(0));
        mc.fetch_add(1, Ordering::Relaxed);

        let c1 = self.cols;
        let l1 = self.lines;
        let c2 = rhs.cols;
        let l2 = rhs.lines;

        assert!(l1 == c2);

        let mut r = Self::new(c1, l2); // C: (c1, l2)

        for i in 0..c1 {
            for j in 0..l2 {
                let mut sum = T::default();
                for k in 0..l1 {
                    let a = self.get(i, k); // A[col, k]
                    let b = rhs.get(k, j); // B[k, line]
                    sum = sum + (a * b);
                }
                r.set(i, j, sum);
            }
        }

        r
    }
}

impl<'a, T> std::fmt::Display for Matrix<'a, T>
where
    T: MatrixElement,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for l in 0..self.lines {
            if l > 0 {
                write!(f, "\n")?;
            }
            for c in 0..self.cols {
                if c > 0 {
                    write!(f, " ")?;
                }
                let item = self.get(c, l);
                write!(f, "{:.3}", item)?;
            }
        }
        Ok(())
    }
}
