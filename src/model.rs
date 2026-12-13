use crate::fixedpoint::{self, FixedPoint, Sign};
use crate::random::Rng;
use anyhow::{Context, Result};
use core::cmp::Ordering;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::ops::{Add, AddAssign, Sub, SubAssign};

#[macro_export]
macro_rules! create_sub_type {
    ($name: ident) => {
        #[derive(Debug, Copy, Clone, PartialEq, Hash)]
        pub struct $name(FixedPoint);

        #[allow(unused)]
        impl $name {
            pub fn zero() -> Self {
                Self(FixedPoint::zero())
            }

            pub fn one() -> Self {
                Self(FixedPoint::one())
            }
            pub fn is_zero(&self) -> bool {
                self.0.whole == 0 && self.0.fract == 0
            }
            pub fn as_f32(&self) -> f32 {
                self.0.as_f32()
            }
            pub fn as_f64(&self) -> f64 {
                self.0.as_f64()
            }
        }

        #[allow(unused)]
        impl PartialOrd for $name {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.0.cmp(&other.0))
            }
        }

        #[allow(unused)]
        impl Ord for $name {
            fn cmp(&self, other: &Self) -> Ordering {
                self.0.cmp(&other.0)
            }
        }
        #[allow(unused)]
        impl Eq for $name {}

        #[allow(unused)]
        impl From<f32> for $name {
            fn from(val: f32) -> Self {
                Self(val.into())
            }
        }

        #[allow(unused)]
        impl From<f64> for $name {
            fn from(val: f64) -> Self {
                Self(val.into())
            }
        }

        #[allow(unused)]
        impl From<usize> for $name {
            fn from(val: usize) -> Self {
                Self(val.into())
            }
        }
        #[allow(unused)]
        impl From<i32> for $name {
            fn from(val: i32) -> Self {
                Self(val.into())
            }
        }
        #[allow(unused)]
        impl Add for $name {
            type Output = Self;
            fn add(self, other: Self) -> Self {
                Self(self.0 + other.0)
            }
        }
        #[allow(unused)]
        impl Sub for $name {
            type Output = Self;
            fn sub(self, other: Self) -> Self {
                Self(self.0 - other.0)
            }
        }
        #[allow(unused)]
        impl AddAssign for $name {
            fn add_assign(&mut self, other: Self) {
                self.0 += other.0
            }
        }
        #[allow(unused)]
        impl SubAssign for $name {
            fn sub_assign(&mut self, other: Self) {
                self.0 -= other.0
            }
        }
        impl From<$name> for f32 {
            fn from(value: $name) -> f32 {
                value.0.as_f32()
            }
        }

        impl From<$name> for f64 {
            fn from(value: $name) -> f64 {
                value.0.as_f64()
            }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                let flo: f32 = self.as_f32();
                write!(f, "{}", flo)
            }
        }
    };
}

create_sub_type!(Time);
create_sub_type!(Position);
create_sub_type!(Speed);

#[derive(Debug, Copy, Clone)]
pub struct Ant {
    prev_theta: Position,
    pub theta: Position,
    non_norm_theta: Position,
    pub speed: Speed,
}

impl PartialEq for Ant {
    fn eq(&self, other: &Self) -> bool {
        self.theta == other.theta
    }
}

impl Eq for Ant {}

impl Hash for Ant {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.theta.hash(state);
    }
}

fn multiply(speed: &Speed, time: &Time) -> Position {
    if time.0.sign == Sign::Neg {
        panic!("negative time delta not supported");
    }
    let whole = speed.0.whole as u128 * time.0.whole as u128;
    let fract =
        speed.0.whole as u128 * time.0.fract as u128 + speed.0.fract as u128 * time.0.whole as u128;
    let fract_fract = speed.0.fract as u128 * time.0.fract as u128;
    let fract_fract = fract_fract / fixedpoint::RESOLUTION as u128;
    let q = fract / fixedpoint::RESOLUTION as u128;
    let r = fract % fixedpoint::RESOLUTION as u128;
    let whole = (whole + q) as u64;
    let fract = (r + fract_fract) as u64;
    Position(FixedPoint {
        sign: speed.0.sign,
        whole: whole as usize,
        fract: fract as usize,
    })
}

fn multiply2(p1: Position, p2: Position) -> Position {
    if p2.0.sign == Sign::Neg {
        panic!("negative time delta not supported");
    }
    let whole = p1.0.whole as u128 * p2.0.whole as u128;
    let fract = p1.0.whole as u128 * p2.0.fract as u128 + p1.0.fract as u128 * p2.0.whole as u128;
    let fract_fract = p1.0.fract as u128 * p2.0.fract as u128;
    let fract_fract = fract_fract / fixedpoint::RESOLUTION as u128;
    let q = fract / fixedpoint::RESOLUTION as u128;
    let r = fract % fixedpoint::RESOLUTION as u128;
    let whole = (whole + q) as u64;
    let fract = (r + fract_fract) as u64;
    Position(FixedPoint {
        sign: if p1.0.sign == p2.0.sign {
            Sign::Pos
        } else {
            Sign::Neg
        },
        whole: whole as usize,
        fract: fract as usize,
    })
}

fn divide(p1: Position, p2: Position) -> Position {
    // Im too lazy to do this the safe way. Nothing fills a u128 anyway...
    let r = fixedpoint::RESOLUTION as u128;
    let a = p1.0.whole as u128 * r + p1.0.fract as u128;
    let b = p2.0.whole as u128 * r + p2.0.fract as u128;

    assert!(b != 0, "division by zero");

    // (a / R) / (b / R), represented as a scaled fixed-point value.
    let scaled = a * r / b;
    let whole = scaled / r;
    let fract = scaled % r;

    let sign = if p1.0.sign == p2.0.sign {
        Sign::Pos
    } else {
        Sign::Neg
    };

    Position(FixedPoint {
        sign,
        whole: whole as usize,
        fract: fract as usize,
    })
}

impl Ant {
    pub fn new(theta: Position, speed: Speed) -> Ant {
        Ant {
            prev_theta: theta,
            theta: theta,
            non_norm_theta: theta,
            speed: speed,
        }
    }

    pub fn advance(&mut self, time_delta: &Time) -> Position {
        let position_delta = multiply(&self.speed, time_delta);
        let mut result = self.theta + position_delta;
        self.non_norm_theta = result;
        if result >= 100.into() {
            result -= 100.into();
        }
        if result < 0.into() {
            result += 100.into();
        }
        self.prev_theta = self.theta;
        self.theta = result;
        return result;
    }

    pub fn set_theta_and_normalize(&mut self, mut theta: Position) {
        if theta > 100.into() {
            theta -= 100.into();
        }
        if theta < 0.into() {
            theta += 100.into();
        }
        self.theta = theta;
    }

    /**
     * learn math idiots hehehe.
     */
    pub fn collide(&self, other: &Ant) -> Option<(FixedPoint, Position, Position, Position)> {
        if self.speed == other.speed {
            return None; //parallel trajectory
        }
        let self_start = self.prev_theta;
        let self_end = self.non_norm_theta;

        let other_start = other.prev_theta;
        let other_end = other.non_norm_theta;

        let diff = other_start - self_start;
        let denom = (other_end - self_end) - (diff);

        let mut t_star_reduced = divide(diff, denom);
        t_star_reduced.0.neg();
        if t_star_reduced.0.sign == Sign::Neg || t_star_reduced > 1.0.into() {
            return None;
        }
        let collision_point = self_start + multiply2(self_end - self_start, t_star_reduced);

        let self_off = collision_point - self_end;
        let other_off = collision_point - other_end;

        Some((t_star_reduced.0, collision_point, self_off, other_off))
    }
}

#[derive(Debug)]
pub struct Circle<T, E>
where
    E: Into<anyhow::Error> + Send + Sync + 'static,
    T: Rng<E>,
{
    pub ants: Vec<Ant>,
    ant_count: usize,
    time: Time,
    max_time: Time,
    rng: Box<T>,
    time_delta: Time,
    _error: PhantomData<fn() -> E>,
}

#[allow(unused)]
impl<T, E> Circle<T, E>
where
    E: Into<anyhow::Error> + Send + Sync + 'static + From<anyhow::Error>,
    T: Rng<E>,
{
    pub fn new(ants: usize, max_time: Time, time_delta: Time, mut rng: T) -> Result<Self> {
        let mut ants_vec: Vec<Ant> = Vec::with_capacity(ants);
        'outer: loop {
            ants_vec.clear();
            ants_vec.push(Ant::new(Position::from(0.0), 1.0.into())); // put the red
            // ant on zero
            for _ in 1..ants {
                let pos = rng
                    .rand_f32()
                    .map_err(|e| e.into())
                    .context("Could not initiate circle")?
                    * 100.0;

                let dir = rng.rand_u8().map_err(|e| e.into())?;

                ants_vec.push(Ant::new(
                    pos.into(),
                    if dir >= 128 {
                        Speed::from(-1.0)
                    } else {
                        Speed::from(1.0)
                    },
                ));
            }
            // make sure no ants are already colliding!
            let mut seen = HashSet::new();
            for ant in &ants_vec {
                if !seen.insert(ant.theta) {
                    continue 'outer;
                }
            }
            break;
        }
        Ok(Circle {
            max_time: max_time,
            ant_count: ants,
            ants: ants_vec,
            time: Time::zero(),
            time_delta: time_delta,
            rng: Box::new(rng),
            _error: PhantomData,
        })
    }

    pub fn reset(&mut self) -> Result<()> {
        'outer: loop {
            self.ants.clear();
            self.ants.push(Ant::new(Position::from(0.0), 1.0.into())); // put the red
            // ant on zero
            for _ in 1..self.ant_count {
                let pos = self
                    .rng
                    .rand_f32()
                    .map_err(|e| e.into())
                    .context("Could not initiate circle")?
                    * 100.0;

                let dir = self.rng.rand_u8().map_err(|e| e.into())?;

                self.ants.push(Ant::new(
                    pos.into(),
                    if dir >= 128 {
                        Speed::from(-1.0)
                    } else {
                        Speed::from(1.0)
                    },
                ));
            }
            // make sure no ants are already colliding!
            let mut seen = HashSet::new();
            for ant in &self.ants {
                if !seen.insert(ant.theta) {
                    continue 'outer;
                }
            }
            self.time = 0.into();
            break;
        }
        Ok(())
    }

    // same speed magnitude specific!!!
    pub fn get_speed_sign_parity(&self) -> (usize, usize) {
        let mut pos = 0;
        let mut neg = 0;
        for ant in &self.ants {
            match ant.speed.0.sign {
                Sign::Pos => {
                    pos += 1;
                }
                Sign::Neg => {
                    neg += 1;
                }
            }
        }
        (pos, neg)
    }

    pub fn time(&self) -> Time {
        self.time
    }

    fn handle_collisions(&mut self) {
        let n: usize = self.ants.len();
        // shadow values
        let mut ants = self.ants.clone();
        // O(n^2) collisions because I'm lazy + come one man there are only 16 ants ffs + fuck you
        for i in 0..n {
            for j in (i + 1)..n {
                if let Some((collision_time_reduced, collision_point, self_off, other_off)) =
                    self.ants[i].collide(&self.ants[j]) // do checks with actual frozen values
                    && !collision_time_reduced.is_zero()
                //      ↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑
                // special case for equal speed magnitudes. otherwise has to be explicitly handled
                {
                    // ↓↓↓ This whole thing is for the special case of equal speed magnitudes.
                    ants[i].set_theta_and_normalize(collision_point + self_off); // apply to shadows
                    ants[j].set_theta_and_normalize(collision_point + other_off);
                    ants[i].speed.0.neg();
                    ants[j].speed.0.neg();
                }
            }
        }
        // set to shadow
        self.ants = ants;
    }

    pub fn snapshot_ants(&self) -> Vec<Ant> {
        self.ants.clone()
    }

    pub fn step(&mut self) -> Result<(), E> {
        for ant in &mut self.ants {
            ant.advance(&self.time_delta);
        }
        self.handle_collisions();
        self.time += self.time_delta;
        Ok(())
    }

    pub fn run(&mut self) -> Result<(), E> {
        while self.time < self.max_time {
            self.step()?;
        }
        Ok(())
    }
}
