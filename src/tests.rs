use super::{generate_game, get_score};


#[test]
fn test_get_score_for_zero_offset() {
    let stamps = generate_game();
    let (home, away) = get_score(&stamps[..], 0);
    assert_eq!(home, stamps[0].score.home);
    assert_eq!(away, stamps[0].score.away);
}

#[test]
fn test_get_score_for_last_offset() {
    let stamps = generate_game();
    let index = stamps.len() - 1;
    let offset = stamps[index].offset;
    let (home, away) = get_score(&stamps[..], offset);
    assert_eq!(home, stamps[index].score.home);
    assert_eq!(away, stamps[index].score.away);
}

#[test]
fn test_get_score_for_more_than_last_offset() {
    let stamps = generate_game();
    let index = stamps.len() - 1;
    let offset = stamps[index].offset + 1;
    let (home, away) = get_score(&stamps[..], offset);
    assert_eq!(home, stamps[index].score.home);
    assert_eq!(away, stamps[index].score.away);
}

#[test]
fn test_get_score_for_exact_offset() {
    let stamps = generate_game();
    let index = stamps.len()/2;
    let offset = stamps[index].offset;
    let (home, away) = get_score(&stamps[..], offset);
    assert_eq!(home, stamps[index].score.home);
    assert_eq!(away, stamps[index].score.away);
}

#[test]
fn test_get_score_for_nearest_offset() {
    let stamps = generate_game();
    let mut index = stamps.len()/2;
    loop {
        if stamps[index + 1].offset > stamps[index].offset + 1 {
            break
        }
        index += 1;
    }
    let offset = stamps[index + 1].offset - 1;
    let (home, away) = get_score(&stamps[..], offset);
    assert_eq!(home, stamps[index].score.home);
    assert_eq!(away, stamps[index].score.away);
}