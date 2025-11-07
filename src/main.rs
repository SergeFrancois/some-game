use derive_getters::Dissolve;
use rand::Rng;
use std::env;

#[cfg(test)]
mod tests;


const TIMESTAMPS_COUNT: usize = 50000;

const PROBABILITY_SCORE_CHANGED: f64 = 0.0001;

const PROBABILITY_HOME_SCORE: f64 = 0.45;

const OFFSET_MAX_STEP: i32 = 3;

const INITIAL_STAMP: Stamp = Stamp {
    offset: 0,
    score: Score { home: 0, away: 0 }
};


#[derive(Debug, Clone, Copy, Dissolve)]
struct Score {
    home: i32,
    away: i32
}

#[derive(Debug, Clone, Copy)]
struct Stamp {
    offset: i32,
    score: Score
}


fn generate_stamp(previous_value: Stamp) -> Stamp {
    let score_changed: bool = rand::rng().random_bool(PROBABILITY_SCORE_CHANGED);
    let home_score_change: bool = rand::rng().random_bool(PROBABILITY_HOME_SCORE);
    let offset_change: i32 = rand::rng().random_range(1..=OFFSET_MAX_STEP);
    Stamp {
        offset: previous_value.offset + offset_change,
        score: Score {
            home: previous_value.score.home + (score_changed && home_score_change) as i32,
            away: previous_value.score.away + (score_changed && !home_score_change) as i32
        }
    }
}

fn generate_game() -> Vec<Stamp> {
    let mut stamps = vec![INITIAL_STAMP];
    let mut current_stamp = INITIAL_STAMP;
    for _ in 0..TIMESTAMPS_COUNT {
        current_stamp = generate_stamp(current_stamp);
        stamps.push(current_stamp);
    }
    stamps
}

fn get_score(game_stamps: &[Stamp], offset: i32) -> (i32, i32) {
    if offset < 0 {
        panic!("offset must be non-negative integer, got {offset}");
    }
    let result = game_stamps.binary_search_by(|stamp| stamp.offset.cmp(&offset));
    let result = match result {
        Ok(i) => game_stamps[i],
        Err(i) => game_stamps[i - 1]
    };
    result.score.dissolve()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let offset: i32 = args[1].parse().expect("offset must be an integer");
    if offset < 0 {
        panic!("offset must be a non-negative integer")
    }
    let stamps = generate_game();
    let (home, away) = get_score(&stamps[..], offset);
    println!("home: {home}, away: {away}");
}