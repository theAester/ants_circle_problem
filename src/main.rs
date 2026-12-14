extern crate anyhow;
extern crate thiserror;

mod fixedpoint;
mod model;
mod random;

use std::process::exit;

use crate::{
    model::{Circle, Speed},
    random::IORng,
};

fn print_error_chain_and_die(err: &anyhow::Error) -> ! {
    eprintln!("{err}");

    let mut source = err.source();
    while let Some(cause) = source {
        eprintln!("Caused by: {cause}");
        source = cause.source();
    }
    exit(1)
}

fn main() {
    let rng = match IORng::new() {
        Ok(s) => s,
        Err(ref e) => print_error_chain_and_die(e),
    };

    let delta = 0.001; // lower = better resolution = less chance of collision error = longer
    // run time. thanks to the collision code being what it is 0.001 is already very generous.
    //let delta = 0.0000041;
    let max_time = 100.into();
    let mut circle = match Circle::new(16, max_time, delta.into(), rng) {
        Ok(s) => s,
        Err(ref e) => print_error_chain_and_die(e),
    };

    println!(
        "Simulating ant movements. Time delta: {} up to time {}.",
        delta, max_time
    );
    let (pos, neg) = circle.get_speed_sign_parity();
    println!("Speed parities: {neg} clockwise and {pos} anticlockwise");
    for i in 0..16 {
        println!(
            "Ant {:02} starting position: {:010.08} ({})",
            i + 1,
            circle.ants[i].theta.as_f32(),
            if circle.ants[i].speed == Speed::one() {
                "anticlockwise"
            } else {
                "clockwise"
            },
        );
    }
    circle
        .run()
        .unwrap_or_else(|ref e| print_error_chain_and_die(e));
    println!("");
    println!("Simulation finished at time: {}", circle.time());
    for i in 0..16 {
        println!(
            "Ant {:02} finish position: {:010.08} ({})",
            i + 1,
            circle.ants[i].theta.as_f32(),
            if circle.ants[i].speed == Speed::one() {
                "anticlockwise"
            } else {
                "clockwise"
            },
        );
    }
}
