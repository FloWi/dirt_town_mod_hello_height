//! Plain logic without pointers, so `cargo test` covers it without the game.

/// `player` is `[x, y, z]` in metres; `ground` the terrain height below, if known.
pub fn hello(player: [f64; 3], ground: Option<f64>) -> String {
    let [x, y, z] = player;
    // On foot, the Windows loader can report y as exactly 0. The terrain height is the better answer then.
    let height = if y == 0.0 { ground.unwrap_or(y) } else { y };
    // The game has no real latitude or longitude. These are metres north and east of the site's origin;
    // north is -z. Adding 0.0 turns -0.0 into 0.0.
    let (lat, lon) = (-z + 0.0, x + 0.0);
    format!("hello world! I'm currently at a height of {height:.1}m at {lat:.1},{lon:.1}")
}

#[cfg(test)]
mod tests {
    use super::hello;

    #[test]
    fn uses_the_players_height() {
        assert_eq!(
            hello([12.34, 56.78, -90.12], Some(55.0)),
            "hello world! I'm currently at a height of 56.8m at 90.1,12.3"
        );
    }

    #[test]
    fn falls_back_to_the_ground_when_the_loader_has_no_height() {
        assert_eq!(
            hello([1.0, 0.0, 2.0], Some(55.0)),
            "hello world! I'm currently at a height of 55.0m at -2.0,1.0"
        );
    }

    #[test]
    fn has_no_negative_zero() {
        assert_eq!(hello([0.0; 3], None), "hello world! I'm currently at a height of 0.0m at 0.0,0.0");
    }
}
