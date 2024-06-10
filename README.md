<div align=center><img src="assets/logo/logo-text.svg" loading="lazy" height=100></div>

- [ ] Play music
- [ ] Edit metadata
- [ ] Lyrics
- [ ] Playlists
- [ ] Like
- [ ] Check authenticity of files
- [ ] Auto sync between devices
- [ ] Equalizer
- [ ] Connect to services
- [ ] Fully customizable
- [ ] Music visualizer

## Building from source
1. Install [Rust](https://www.rust-lang.org/tools/install).

2. Make sure Rust is up-to-date:
 ```bash
  rustup update
  ```
3. Build
- Debug `cargo run`
- Release `cargo run --release` or `cargo build --release`

### Troubleshooting
Make sure Rust is up-to-date `rustup update`. 

If the error is due to specific crate, try downgrading it. You will need to add '=' in front of version (e.g. "1.1.0" -> "=1.0.0")
