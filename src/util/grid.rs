use std::fmt::Display;

use crate::util::point2i::Point2i;
use crate::util::vec2i::Vec2i;

pub trait Grid<T> {
    fn height(&self) -> usize;
    fn width(&self) -> usize;

    /// Set the offset of the top-left corner. I.e. the coordinate that iteration starts from
    fn set_top_left_corner_offset(&mut self, offset: Point2i);

    /// The top left corner of the grid. (0, 0) by default, but adjusted by the offset.
    fn top_left_corner(&self) -> Point2i;
    /// The bottom right corner of the grid. (width - 1, heigh - 1) by default, but adjusted by the offset.
    fn bottom_right_corner(&self) -> Point2i {
        self.top_left_corner() + Vec2i::new((self.width() - 1) as i64, (self.height() - 1) as i64)
    }

    fn get(&self, pos: &Point2i) -> Option<&T>;
    fn get_mut(&mut self, pos: &Point2i) -> Option<&mut T>;

    fn get_xy(&self, x: i64, y: i64) -> Option<&T>;
    fn get_xy_mut(&mut self, x: i64, y: i64) -> Option<&mut T>;

    fn in_bounds(&self, pos: &Point2i) -> bool {
        self.in_bounds_xy(pos.x, pos.y)
    }
    fn in_bounds_xy(&self, x: i64, y: i64) -> bool {
        self.top_left_corner().x <= x
            && x <= self.bottom_right_corner().x
            && self.top_left_corner().y <= y
            && y <= self.bottom_right_corner().y
    }

    fn pos_iter(&self) -> impl Iterator<Item = Point2i> {
        (self.top_left_corner().y..=self.bottom_right_corner().y).flat_map(|y| {
            (self.top_left_corner().x..=self.bottom_right_corner().x)
                .map(move |x| Point2i::new(x, y))
        })
    }
    /// Iterate the entire map content with an attached coordinate
    fn enumerated_iter<'a>(&'a self) -> impl Iterator<Item = (Point2i, &'a T)>
    where
        T: 'a,
    {
        self.pos_iter().map(|p| (p, self.get(&p).unwrap()))
    }

    fn swap(&mut self, pos1: &Point2i, pos2: &Point2i);
}

#[derive(Clone)]
pub struct VectorGrid<T> {
    width: usize,
    height: usize,

    data: Vec<T>,
    offset: Point2i,
}
impl<T> VectorGrid<T> {
    pub fn from_2d_vec(vec: Vec<Vec<T>>) -> Self {
        let width = vec[0].len();
        let height = vec.len();

        assert!(
            vec.iter().all(|x| x.len() == width),
            "Attempted to construct grid from vector with inconsistent string lengths."
        );

        let data = vec.into_iter().flatten().collect();

        Self {
            width,
            height,
            data,
            offset: Point2i::new(0, 0),
        }
    }
    pub fn from_vec(width: usize, height: usize, data: Vec<T>) -> Self {
        assert_eq!(
            data.len(),
            width * height,
            "Data size does not match indicated dimensions"
        );
        Self {
            width,
            height,
            data,
            offset: Point2i::new(0, 0),
        }
    }

    fn index(&self, pos: &Point2i) -> usize {
        self.index_xy(pos.x, pos.y)
    }
    fn index_xy(&self, x: i64, y: i64) -> usize {
        (y - self.offset.y) as usize * self.width + (x - self.offset.x) as usize
    }
}
impl<T> VectorGrid<T>
where
    T: Copy,
{
    pub fn new(width: usize, height: usize, default: T) -> Self {
        VectorGrid {
            width,
            height,
            data: vec![default; width * height],
            offset: Point2i::new(0, 0),
        }
    }
}
impl VectorGrid<char> {
    pub fn from_str_vec(vec: Vec<&str>) -> Self {
        let width = vec[0].chars().count();
        let height = vec.len();

        assert!(
            vec.iter().all(|x| x.len() == width),
            "Attempted to construct grid from vector with inconsistent string lengths."
        );

        let data = vec.into_iter().flat_map(|s| s.chars()).collect();

        Self {
            width,
            height,
            data,
            offset: Point2i::new(0, 0),
        }
    }
}
impl<T> Grid<T> for VectorGrid<T> {
    fn height(&self) -> usize {
        self.height
    }
    fn width(&self) -> usize {
        self.width
    }

    fn set_top_left_corner_offset(&mut self, offset: Point2i) {
        self.offset = offset;
    }

    fn top_left_corner(&self) -> Point2i {
        self.offset
    }

    fn get(&self, pos: &Point2i) -> Option<&T> {
        if !self.in_bounds(pos) {
            None
        } else {
            self.data.get(self.index(pos))
        }
    }
    fn get_mut(&mut self, pos: &Point2i) -> Option<&mut T> {
        if !self.in_bounds(pos) {
            None
        } else {
            let index = self.index(pos);
            self.data.get_mut(index)
        }
    }

    fn get_xy(&self, x: i64, y: i64) -> Option<&T> {
        if !self.in_bounds_xy(x, y) {
            None
        } else {
            self.data.get(self.index_xy(x, y))
        }
    }
    fn get_xy_mut(&mut self, x: i64, y: i64) -> Option<&mut T> {
        if !self.in_bounds_xy(x, y) {
            None
        } else {
            let index = self.index_xy(x, y);
            self.data.get_mut(index)
        }
    }

    fn swap(&mut self, pos1: &Point2i, pos2: &Point2i) {
        let i1 = self.index(pos1);
        let i2 = self.index(pos2);
        self.data.swap(i1, i2);
    }
}
impl<T> Display for VectorGrid<T>
where
    T: Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in self.top_left_corner().y..=self.bottom_right_corner().y {
            for x in self.top_left_corner().x..=self.bottom_right_corner().x {
                let e = self.get_xy(x, y).unwrap();
                e.fmt(f)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
