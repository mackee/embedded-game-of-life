#![cfg_attr(not(test), no_std)]
use embedded_graphics::{
    pixelcolor::{Rgb565, Rgb888},
    prelude::*,
    primitives::{PrimitiveStyleBuilder, Rectangle},
};
use rand::rngs::SmallRng;
use rand::{RngExt, SeedableRng};

pub struct Plane<const N: usize> {
    board: [bool; N],
    next: [bool; N],
    width: usize,
    height: usize,
    color: Rgb888,
    magnification: i32,
    prev_cnt: i32,
    static_cnt: i32,
}

impl<const N: usize> Plane<N> {
    pub fn new(width: usize, height: usize) -> Option<Self> {
        if N < ((width + 1) * (height + 1)).into() {
            return None;
        }
        Some(Self {
            board: [false; N],
            next: [false; N],
            width,
            height,
            color: Rgb888::new(0, 255, 0),
            magnification: 1,
            prev_cnt: 0,
            static_cnt: 0,
        })
    }
    pub fn from_magnification(width: usize, height: usize, magnification: i32) -> Option<Self> {
        if N < ((width + 1) * (height + 1)).into() {
            return None;
        }
        Some(Self {
            board: [false; N],
            next: [false; N],
            width,
            height,
            color: Rgb888::new(0, 255, 0),
            magnification,
            prev_cnt: 0,
            static_cnt: 0,
        })
    }
    fn index(&self, x: usize, y: usize) -> usize {
        ((1 + y) * (self.width + 2) + 1 + x).into()
    }
    fn point(&self, x: usize, y: usize) -> bool {
        self.board[self.index(x, y)]
    }
    fn changed(&self, x: usize, y: usize) -> Option<bool> {
        if self.width < x {
            return Some(false);
        }
        if self.height < y {
            return Some(false);
        }
        let index = self.index(x, y);
        if self.board[index] != self.next[index] {
            return Some(self.board[index]);
        }
        None
    }
    fn set(&mut self, x: usize, y: usize, value: bool) {
        if self.width < x {
            return;
        }
        if self.height < y {
            return;
        }
        self.board[self.index(x, y)] = value
    }
    pub fn randomize(&mut self, seed: u64) {
        let mut rng = SmallRng::seed_from_u64(seed);
        for y in 0..self.height {
            for x in 0..self.width {
                self.set(x, y, rng.random::<bool>());
            }
        }
    }
    fn around_indices(&self, x: usize, y: usize) -> [usize; 8] {
        let index = self.index(x, y);
        let b1 = index - (self.width + 2);
        let a1 = index + (self.width + 2);
        [b1 - 1, b1, b1 + 1, index - 1, index + 1, a1 - 1, a1, a1 + 1]
    }
    fn is_live(&self, x: usize, y: usize) -> bool {
        let now = self.point(x, y);
        let mut live_count = if now {
            Around::Live(0)
        } else {
            Around::Dead(0)
        };
        let around_indices = self.around_indices(x, y);
        for i in 0..around_indices.len() {
            let index = around_indices[i];
            if self.board[index] {
                live_count = live_count.incr();
            }
        }
        match live_count {
            Around::Live(i) => match i {
                2 | 3 => true,
                _ => false,
            },
            Around::Dead(i) => match i {
                3 => true,
                _ => false,
            },
        }
    }
    pub fn tick(&mut self) -> bool {
        let mut changes_cnt = 0;
        for y in 0..self.height {
            for x in 0..self.width {
                let index = self.index(x, y);
                let live = self.is_live(x, y);
                if self.next[index] != live {
                    changes_cnt += 1;
                }
                self.next[index] = live;
            }
        }
        core::mem::swap(&mut self.board, &mut self.next);
        if changes_cnt == self.prev_cnt {
            self.static_cnt += 1;
            if self.static_cnt >= 3 {
                return true;
            }
        } else {
            self.static_cnt = 0;
        }
        self.prev_cnt = changes_cnt;
        false
    }

    pub fn draw<D: DrawTarget<Color = Rgb565>>(&self, display: &mut D) -> Result<(), D::Error> {
        for y in 0..self.height {
            for x in 0..self.width {
                let x_p: i32 = x.try_into().unwrap();
                let y_p: i32 = y.try_into().unwrap();
                let width = self.magnification - 1;
                let point_left = Point::new(x_p * self.magnification, y_p * self.magnification);
                let point_right = Point::new(
                    x_p * self.magnification + width,
                    y_p * self.magnification + width,
                );
                if let Some(p) = self.changed(x, y) {
                    if p {
                        let style = PrimitiveStyleBuilder::new()
                            .fill_color(self.color.into())
                            .build();
                        Rectangle::with_corners(point_left, point_right)
                            .into_styled(style)
                            .draw(display)?;
                    } else {
                        let style = PrimitiveStyleBuilder::new()
                            .fill_color(Rgb565::BLACK)
                            .build();
                        Rectangle::with_corners(point_left, point_right)
                            .into_styled(style)
                            .draw(display)?;
                    }
                }
            }
        }
        Ok(())
    }
}

enum Around {
    Live(usize),
    Dead(usize),
}

impl Around {
    fn incr(self) -> Self {
        match self {
            Around::Live(i) => Around::Live(i + 1),
            Around::Dead(i) => Around::Dead(i + 1),
        }
    }
}

impl<const N: usize> core::fmt::Debug for Plane<N> {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        for y in 0..self.height {
            write!(f, "\n")?;
            for x in 0..self.width {
                if self.point(x, y) {
                    write!(f, "o ")?;
                } else {
                    write!(f, "x ")?;
                }
            }
        }
        write!(f, "\n")
    }
}

#[cfg(test)]
mod tests {
    use embedded_graphics::{mock_display::MockDisplay, pixelcolor::Rgb565, prelude::*};

    #[test]
    fn randomize() {
        // The values for a seed depend on the version of rand.
        let board = |seed| {
            let mut plane = crate::Plane::<256>::new(8, 8).unwrap();
            plane.randomize(seed);
            plane.board
        };
        assert_eq!(board(1), board(1));
        assert_ne!(board(1), board(2));
        assert!(board(1).contains(&true));
    }
    #[test]
    fn draw_magnified() {
        let mut plane = crate::Plane::<256>::from_magnification(4, 4, 2).unwrap();
        plane.set(1, 0, true);
        plane.set(3, 2, true);

        let mut display = MockDisplay::<Rgb565>::new();
        plane.draw(&mut display).unwrap();
        for y in 0..10 {
            for x in 0..10 {
                let live = matches!((x / 2, y / 2), (1, 0) | (3, 2));
                let want = live.then_some(Rgb565::new(0, 63, 0));
                assert_eq!(display.get_pixel(Point::new(x, y)), want, "({x}, {y})");
            }
        }
    }
    #[test]
    fn around_indices() {
        let plane = crate::Plane::<256>::new(4, 4).unwrap();
        assert_eq!(plane.around_indices(0, 0), [0, 1, 2, 6, 8, 12, 13, 14]);
        assert_eq!(plane.around_indices(1, 0), [1, 2, 3, 7, 9, 13, 14, 15]);
    }
    #[test]
    fn tick_static_box() {
        let mut plane = crate::Plane::<256>::new(4, 4).unwrap();
        plane.set(0, 0, true);
        plane.set(0, 1, true);
        plane.set(1, 0, true);
        plane.set(1, 1, true);

        plane.tick();
        assert_eq!(plane.point(0, 0), true);
        assert_eq!(plane.point(0, 1), true);
        assert_eq!(plane.point(1, 0), true);
        assert_eq!(plane.point(1, 1), true);
    }
    #[test]
    fn tick_blinker() {
        let mut plane = crate::Plane::<256>::new(6, 6).unwrap();
        plane.set(0, 1, true);
        plane.set(1, 1, true);
        plane.set(2, 1, true);

        plane.tick();
        assert_eq!(plane.point(0, 0), false);
        assert_eq!(plane.point(0, 1), false);
        assert_eq!(plane.point(0, 2), false);

        assert_eq!(plane.point(1, 0), true);
        assert_eq!(plane.point(1, 1), true);
        assert_eq!(plane.point(1, 2), true);

        assert_eq!(plane.point(2, 0), false);
        assert_eq!(plane.point(2, 1), false);
        assert_eq!(plane.point(2, 2), false);

        plane.tick();

        assert_eq!(plane.point(0, 0), false);
        assert_eq!(plane.point(0, 1), true);
        assert_eq!(plane.point(0, 2), false);

        assert_eq!(plane.point(1, 0), false);
        assert_eq!(plane.point(1, 1), true);
        assert_eq!(plane.point(1, 2), false);

        assert_eq!(plane.point(2, 0), false);
        assert_eq!(plane.point(2, 1), true);
        assert_eq!(plane.point(2, 2), false);
    }
}
