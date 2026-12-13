/*
In Rust, float numbers are not considered fully ordered. The simulation time must have
a total ordering. the Time struct is defined to take care of this by implementing a
fixed point number.
*/

use core::cmp::Ordering;
use std::ops::{Add, AddAssign, Sub, SubAssign};

pub const RESOLUTION: usize = 10_000_000;

#[derive(Copy, Clone, PartialEq, Hash)]
pub enum Sign {
    Pos,
    Neg,
}

impl Eq for Sign {}

impl PartialOrd for Sign {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Sign {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Pos, Self::Pos) | (Self::Neg, Self::Neg) => Ordering::Equal,
            (Self::Pos, Self::Neg) => Ordering::Greater,
            (Self::Neg, Self::Pos) => Ordering::Less,
        }
    }
}

impl Default for Sign {
    fn default() -> Self {
        Sign::Pos
    }
}

impl Sign {
    pub fn from(neg: bool) -> Sign {
        if neg { Sign::Neg } else { Sign::Pos }
    }
    pub fn neg(self) -> Self {
        if self == Sign::Pos {
            Sign::Neg
        } else {
            Sign::Pos
        }
    }
}

#[derive(Copy, Clone, PartialEq, Default, Hash)]
pub struct FixedPoint {
    pub sign: Sign,
    pub whole: usize,
    pub fract: usize,
}

impl std::fmt::Debug for FixedPoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let flo: f32 = self.as_f32();
        write!(f, "Time {{ {} }}", flo)
    }
}

impl std::fmt::Display for FixedPoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let flo: f32 = self.as_f32();
        write!(f, "{}", flo)
    }
}

impl FixedPoint {
    pub fn zero() -> FixedPoint {
        FixedPoint {
            sign: Sign::Pos,
            whole: 0usize,
            fract: 0usize,
        }
    }

    pub fn one() -> FixedPoint {
        FixedPoint {
            sign: Sign::Pos,
            whole: 1usize,
            fract: 0usize,
        }
    }
    pub fn is_zero(&self) -> bool {
        self.whole == 0 && self.fract == 0
    }
    pub fn as_f32(&self) -> f32 {
        let f = self.whole as f32;
        let mut fp = self.fract as f32;
        fp = fp / RESOLUTION as f32;
        return if self.sign == Sign::Neg { -1.0 } else { 1.0 } * f + fp;
    }

    pub fn as_f64(&self) -> f64 {
        let f = self.whole as f64;
        let mut fp = self.fract as f64;
        fp = fp / RESOLUTION as f64;
        return if self.sign == Sign::Neg { -1.0 } else { 1.0 } * f + fp;
    }

    pub fn as_f32_multi(&self, multiplier: f32) -> f32 {
        let f = self.whole as f32;
        let mut fp = self.fract as f32;
        fp = fp / RESOLUTION as f32;
        return if self.sign == Sign::Neg { -1.0 } else { 1.0 } * (f + fp) * multiplier;
    }
    pub fn cmp_unsigned(&self, other: &FixedPoint) -> Ordering {
        if self.whole > other.whole {
            Ordering::Greater
        } else if self.whole == other.whole {
            if self.fract > other.fract {
                Ordering::Greater
            } else if self.fract == other.fract {
                Ordering::Equal
            } else {
                Ordering::Less
            }
        } else {
            Ordering::Less
        }
    }
    pub fn neg(&mut self) {
        self.sign = self.sign.neg();
    }
    pub fn add_unsigned(self, other: FixedPoint, sign: Sign) -> FixedPoint {
        let mut t = self.whole + other.whole;
        let mut p = self.fract + other.fract;
        if p >= RESOLUTION {
            t += 1;
            p -= RESOLUTION;
        }
        FixedPoint {
            sign: sign,
            whole: t,
            fract: p,
        }
    }
    pub fn sub_unsigned(self, other: FixedPoint, sign: Sign) -> FixedPoint {
        if self.whole < other.whole {
            panic!("Wrong usage, cant unsigned_substract larger number from smaller number");
        }
        let mut sp = self.fract as i64;
        let op = other.fract as i64;
        let mut t = self.whole - other.whole;
        sp -= op;
        if sp < 0 {
            sp += RESOLUTION as i64;
            t -= 1;
        }
        FixedPoint {
            sign: sign,
            whole: t,
            fract: sp as usize,
        }
    }
}

impl PartialOrd for FixedPoint {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for FixedPoint {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.sign.cmp(&other.sign) {
            Ordering::Greater => return Ordering::Greater,
            Ordering::Less => return Ordering::Less,
            Ordering::Equal => (),
        }
        if self.whole > other.whole {
            Ordering::Greater
        } else if self.whole == other.whole {
            if self.fract > other.fract {
                Ordering::Greater
            } else if self.fract == other.fract {
                Ordering::Equal
            } else {
                Ordering::Less
            }
        } else {
            Ordering::Less
        }
    }
}
impl Eq for FixedPoint {}

impl From<f32> for FixedPoint {
    fn from(val: f32) -> Self {
        let sign = Sign::from(val.is_sign_negative());
        let val = val.abs();
        let h = val.floor();
        let t = h as usize;
        let val = (val - h) * RESOLUTION as f32;
        let p = val.floor();
        let p = p as usize;
        FixedPoint {
            sign: sign,
            whole: t,
            fract: p,
        }
    }
}

impl From<f64> for FixedPoint {
    fn from(val: f64) -> Self {
        let sign = Sign::from(val.is_sign_negative());
        let val = val.abs();
        let h = val.floor();
        let t = h as usize;
        let val = (val - h) * RESOLUTION as f64;
        let p = val.floor();
        let p = p as usize;
        FixedPoint {
            sign: sign,
            whole: t,
            fract: p,
        }
    }
}

impl From<usize> for FixedPoint {
    fn from(val: usize) -> Self {
        FixedPoint {
            sign: Sign::Pos,
            whole: val,
            fract: 0,
        }
    }
}
impl From<i32> for FixedPoint {
    fn from(val: i32) -> Self {
        FixedPoint {
            sign: Sign::from(val.is_negative()),
            whole: val as usize,
            fract: 0,
        }
    }
}

impl Add for FixedPoint {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        match (self.sign, other.sign) {
            (Sign::Pos, Sign::Pos) => self.add_unsigned(other, Sign::Pos),
            (Sign::Neg, Sign::Neg) => self.add_unsigned(other, Sign::Neg),
            (Sign::Pos, Sign::Neg) => match self.cmp_unsigned(&other) {
                Ordering::Greater => self.sub_unsigned(other, Sign::Pos),
                Ordering::Less => other.sub_unsigned(self, Sign::Neg),
                _ => FixedPoint::zero(),
            },
            (Sign::Neg, Sign::Pos) => match self.cmp_unsigned(&other) {
                Ordering::Greater => self.sub_unsigned(other, Sign::Neg),
                Ordering::Less => other.sub_unsigned(self, Sign::Pos),
                _ => FixedPoint::zero(),
            },
        }
    }
}

impl AddAssign for FixedPoint {
    fn add_assign(&mut self, other: Self) {
        let mem = std::mem::take(self);
        *self = mem.add(other);
    }
}

impl Sub for FixedPoint {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        match (self.sign, other.sign) {
            (Sign::Pos, Sign::Neg) => self.add_unsigned(other, Sign::Pos),
            (Sign::Neg, Sign::Pos) => self.add_unsigned(other, Sign::Neg),
            (Sign::Pos, Sign::Pos) => match self.cmp_unsigned(&other) {
                Ordering::Greater => self.sub_unsigned(other, Sign::Pos),
                Ordering::Less => other.sub_unsigned(self, Sign::Neg),
                _ => FixedPoint::zero(),
            },
            (Sign::Neg, Sign::Neg) => match self.cmp_unsigned(&other) {
                Ordering::Greater => self.sub_unsigned(other, Sign::Neg),
                Ordering::Less => other.sub_unsigned(self, Sign::Pos),
                _ => FixedPoint::zero(),
            },
        }
    }
}

impl SubAssign for FixedPoint {
    fn sub_assign(&mut self, other: Self) {
        let mem = std::mem::take(self);
        *self = mem.sub(other);
    }
}

impl From<FixedPoint> for f32 {
    fn from(value: FixedPoint) -> f32 {
        value.as_f32()
    }
}

impl From<FixedPoint> for f64 {
    fn from(value: FixedPoint) -> f64 {
        value.as_f64()
    }
}
