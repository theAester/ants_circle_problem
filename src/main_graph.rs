extern crate anyhow;
extern crate thiserror;

mod fixedpoint;
mod model;
mod random;

use macroquad::prelude as mq;
use std::process::exit;

use crate::{
    model::{Circle, Time},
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

const COLORS: [u32; 17] = [
    0xE6194B, 0x3CB44B, 0x4363D8, 0xFFE119, 0xF58231, 0x911EB4, 0x46F0F0, 0xF032E6, 0xBCF60C,
    0xFABEBE, 0x008080, 0xE6BEFF, 0x9A6324, 0x800000, 0xAAFFC3, 0x808000, 0x000075,
];

fn window_conf() -> mq::Conf {
    mq::Conf {
        window_title: "Ants on a circle".to_owned(),
        window_width: 1377,
        window_height: 922,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let rng = match IORng::new() {
        Ok(s) => s,
        Err(ref e) => print_error_chain_and_die(e),
    };

    // just to be sure lmao
    //let delta = 0.0000041;
    //let skip_ahead_cframes = 10_000;

    // more reasonable values.
    // for best results make sure 100 / (delta*skip_ahead_cframes) is integer
    let delta = 0.0025;
    let skip_ahead_cframes: usize = 50;
    let max_time = 100.0;
    let frames = max_time / (delta * skip_ahead_cframes as f32);
    if frames.floor() != frames {
        eprintln!(
            "WARNING: Time 100.0 corresponds to a fraction of a frame. consider re-adjusting delta and skip_cframes."
        );
    }
    let delta: Time = delta.into();
    let max_time: Time = max_time.into();
    let mut circle = match Circle::new(16, max_time, delta, rng) {
        Ok(s) => s,
        Err(ref e) => print_error_chain_and_die(e),
    };
    // 2D graphics
    enum PlayerState {
        Idle,
        Advance(bool),
        Still,
        Finished,
    }
    let mut state = PlayerState::Idle;
    let mut starting_positions = circle.snapshot_ants();
    loop {
        // get controls
        if mq::is_key_pressed(mq::KeyCode::Space) {
            state = match state {
                PlayerState::Still | PlayerState::Idle => PlayerState::Advance(false),
                PlayerState::Finished => PlayerState::Finished,
                PlayerState::Advance(_) => PlayerState::Still,
            }
        } else if mq::is_key_pressed(mq::KeyCode::Period) {
            state = match state {
                PlayerState::Advance(_) => PlayerState::Still,
                PlayerState::Still | PlayerState::Idle => PlayerState::Advance(true),
                PlayerState::Finished => PlayerState::Finished,
            }
        } else if mq::is_key_pressed(mq::KeyCode::R) {
            state = match state {
                PlayerState::Still => PlayerState::Still,
                PlayerState::Advance(b) => PlayerState::Advance(b),
                PlayerState::Idle | PlayerState::Finished => {
                    circle.reset().map_err(|ref e| print_error_chain_and_die(e));
                    starting_positions = circle.snapshot_ants();
                    PlayerState::Idle
                }
            }
        } else if mq::is_key_pressed(mq::KeyCode::Q) {
            break;
        }
        //             changin colonel's recipe is strongly discouraged... trust me bro.
        //                                                       ↓
        let radius = mq::screen_width().min(mq::screen_height()) * 0.344;
        //draw
        mq::clear_background(mq::WHITE);
        mq::draw_poly_lines(
            mq::screen_width() / 2.0,
            mq::screen_height() / 2.0,
            69, // cuz fuck your CPU
            radius,
            0.0,
            4.0,
            mq::BLACK,
        );
        let target_ants = match (mq::is_key_down(mq::KeyCode::Backslash), &state) {
            (true, PlayerState::Finished) => &starting_positions,
            _ => &circle.ants,
        };
        for (i, ant) in target_ants.iter().enumerate() {
            let mut theta: f32 = ant.theta.into();
            theta /= 50.0;
            theta *= 3.141592653589793238462643383279502884197169;
            let x = radius * theta.cos();
            let y = radius * theta.sin();
            let text_x = (radius + 35.0) * theta.cos();
            let text_y = (radius + 35.0) * theta.sin();
            mq::draw_circle(
                mq::screen_width() / 2.0 + x,
                mq::screen_height() / 2.0 - y,
                10.0,
                mq::Color::from_hex(COLORS[i]),
            );
            let label = format!("{} {:.03}", i + 1, ant.theta.as_f32());
            let dim = mq::measure_text(&label, None, 38, 1.0);
            mq::draw_text(
                label,
                mq::screen_width() / 2.0 + text_x + dim.width * 0.5 * (theta.cos() - 1.0),
                (mq::screen_height() + dim.height) / 2.0 - text_y,
                38.0,
                mq::BLACK,
            );
        }
        mq::draw_text(
            format!("Time: {:.06}", circle.time().as_f32()),
            60.0,
            60.0,
            48.0,
            mq::BLACK,
        );
        let (pos, neg) = circle.get_speed_sign_parity();
        mq::draw_text(
            format!("Ant speed parity: {neg}  clockwise, {pos} anticlockwise"),
            60.0,
            90.0,
            35.0,
            mq::BLACK,
        );
        // draw helper text
        match state {
            PlayerState::Idle => {
                let helper_text = format!(
                    "Press space to Start\t| Press \".\" to advance frame-by-frame\t|\tR: new configuration\t|\tQ: Close"
                );
                let dim = mq::measure_text(&helper_text, None, 32, 1.0);
                mq::draw_text(
                    helper_text,
                    (mq::screen_width() - dim.width) / 2.0,
                    mq::screen_height() - 15.0,
                    32.0,
                    mq::BLACK,
                );
            }
            PlayerState::Advance(false) => {
                let helper_text = format!(
                    "<Space>: Pause animation\t|\t<Peroid>: advance frame-by-frame\t|\tQ: close"
                );
                let dim = mq::measure_text(&helper_text, None, 32, 1.0);
                mq::draw_text(
                    helper_text,
                    (mq::screen_width() - dim.width) / 2.0,
                    mq::screen_height() - 15.0,
                    32.0,
                    mq::BLACK,
                );
            }
            PlayerState::Still | PlayerState::Advance(true) => {
                let helper_text = format!(
                    "<Space>: Play animation\t|\t<Peroid>: advance frame-by-frame\t|\tQ: close"
                );
                let dim = mq::measure_text(&helper_text, None, 32, 1.0);
                mq::draw_text(
                    helper_text,
                    (mq::screen_width() - dim.width) / 2.0,
                    mq::screen_height() - 15.0,
                    32.0,
                    mq::BLACK,
                );
            }
            PlayerState::Finished => {
                let helper_text = match mq::is_key_down(mq::KeyCode::Backslash) {
                    false => format!(
                        "Hold <BackSlash>: View Initial configuration\t|\tR: restart with new configuration\t|\tQ: close"
                    ),
                    true => format!(
                        "Release <BackSlash>: View Final configuration\t|\tR: restart with new configuration\t|\tQ: close"
                    ),
                };
                let dim = mq::measure_text(&helper_text, None, 32, 1.0);
                mq::draw_text(
                    helper_text,
                    (mq::screen_width() - dim.width) / 2.0,
                    mq::screen_height() - 15.0,
                    32.0,
                    mq::BLACK,
                );

                let helper_text = match mq::is_key_down(mq::KeyCode::Backslash) {
                    false => format!("Final configuration"),
                    true => format!("Initial configuration"),
                };
                let dim = mq::measure_text(&helper_text, None, 45, 1.0);
                mq::draw_text(
                    helper_text,
                    (mq::screen_width() - dim.width) / 2.0,
                    (mq::screen_height() + dim.height) / 2.0,
                    45.0,
                    mq::GRAY,
                );
            }
        };
        mq::next_frame().await;

        // then update
        if circle.time() >= max_time {
            state = PlayerState::Finished
        }
        match state {
            PlayerState::Still | PlayerState::Finished | PlayerState::Idle => {
                continue;
            }
            PlayerState::Advance(_) => {}
        };

        if circle.time().as_f32() + delta.as_f32() * (skip_ahead_cframes as f32) < max_time.as_f32()
        {
            // WOOOOOOSH
            for _ in 0..skip_ahead_cframes {
                circle
                    .step()
                    .unwrap_or_else(|ref e| print_error_chain_and_die(e));
            }
        } else {
            // Continue ONLY until max_time on the DOT
            while circle.time() < max_time {
                circle
                    .step()
                    .unwrap_or_else(|ref e| print_error_chain_and_die(e));
            }
            println!("Stopped.");
        }
        match state {
            PlayerState::Advance(true) => {
                state = PlayerState::Still;
            }
            _ => {}
        }
    }
}
