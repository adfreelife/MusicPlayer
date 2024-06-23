const player: &str = "info SONG_NAME ARTIST ALBUM\n
lyrics LYRICS\n
controls LIKE SHUFFLE PREVIOUS PLAY NEXT REPEAT PLAYLIST_ADD VOLUME POPUP\n
duration PROGRESS CURRENT END";

pub fn get_player() -> impl Iterator<Item = (&'static str, impl Iterator<Item = &'static str>)> {
    player.lines()
        .filter_map(|line| {
            let mut parts = line.trim().split_whitespace();
            if let Some(key) = parts.next() {
                Some((key, parts))
            } else {
                None
            }
        })
}

const playlist: &str = "NAME ARTIST ALBUM RELEASE_YEAR GENRE DURATION";


pub fn get_playlist() -> impl Iterator<Item = &'static str> {
    playlist.trim().split_whitespace()
}
