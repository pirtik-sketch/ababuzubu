//! Animated (.tgs) stickers. A sticker first shows its still preview; once
//! its file is there, the cell on screen asks for a frame on every tick
//! (`Stickers.frame` in app.slint). Only cells in view ask, so stickers that
//! are scrolled away or in a hidden window cost nothing.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Read;
use std::time::{Duration, Instant};

use ababuzubu_core::chats;
use slint::{ComponentHandle, Image, Rgba8Pixel, SharedPixelBuffer};
use tlottie::{CPURenderer, Composition, Limits, RenderOptions};

use crate::{AppWindow, Stickers, run, tg, ui, with_app};

/// Animations kept ready; the longest unseen go first.
const KEPT: usize = 24;
/// Unpacked size limit: a sticker file comes from strangers.
const MAX_JSON: u64 = 8 * 1024 * 1024;
/// Largest side drawn, in device pixels.
const MAX_SIDE: u32 = 512;
/// Without a frame request for this long the ticks stop.
const IDLE: Duration = Duration::from_millis(500);

struct Animation {
    renderer: CPURenderer,
    pixels: Vec<u32>,
    width: u32,
    height: u32,
    started: Instant,
    seen: Instant,
    frame: Option<u32>,
    image: Image,
}

#[derive(Default)]
struct State {
    animations: HashMap<i32, Animation>,
    last_request: Option<Instant>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

pub fn wire(window: &AppWindow) {
    let stickers = window.global::<Stickers>();
    stickers.on_frame(|id, _tick| frame(id));
    stickers.on_advance(advance);
}

/// Whether message `id` has an animation to play.
pub fn ready(id: i32) -> bool {
    STATE.with(|s| s.borrow().animations.contains_key(&id))
}

/// Forgets everything (another chat was opened).
pub fn clear() {
    STATE.with(|s| *s.borrow_mut() = State::default());
}

pub fn is_animated(file_name: &str) -> bool {
    file_name.to_ascii_lowercase().ends_with(".tgs")
}

/// Unpacks a .tgs file (gzipped Lottie JSON) and reads the animation.
fn parse(file: &[u8]) -> Option<Composition> {
    let mut json = Vec::new();
    flate2::read::GzDecoder::new(file).take(MAX_JSON + 1).read_to_end(&mut json).ok()?;
    if json.len() as u64 > MAX_JSON {
        return None;
    }
    Composition::parse(&json, &Limits::default()).ok()
}

/// Which frame is due after `elapsed` seconds of a looping animation.
fn frame_at(elapsed: f32, rate: f32, count: u32) -> u32 {
    if rate <= 0.0 || count <= 1 {
        return 0;
    }
    ((f64::from(elapsed) * f64::from(rate)) as u64 % u64::from(count)) as u32
}

/// Downloads the sticker of message `id` and starts playing it.
pub fn load(peer: i64, id: i32, generation: u64, width: u32, height: u32) {
    let (width, height) = (width.clamp(1, MAX_SIDE), height.clamp(1, MAX_SIDE));
    run(
        async move {
            let path = chats::message_file(tg(), peer, id, |_| {}).await.ok()?;
            tokio::task::spawn_blocking(move || {
                parse(&ababuzubu_core::vault::read_media(std::path::Path::new(&path)).ok()?)
            })
            .await
            .ok()
            .flatten()
        },
        move |composition| {
            let Some(composition) = composition else { return };
            let current = with_app(|app| app.generation == generation).unwrap_or(false);
            if !current || composition.is_static() {
                return;
            }
            let now = Instant::now();
            let evicted = STATE.with(|s| {
                let mut state = s.borrow_mut();
                let animations = &mut state.animations;
                animations.insert(
                    id,
                    Animation {
                        renderer: CPURenderer::new(composition),
                        pixels: vec![0; width as usize * height as usize],
                        width,
                        height,
                        started: now,
                        seen: now,
                        frame: None,
                        image: Image::default(),
                    },
                );
                if animations.len() <= KEPT {
                    return None;
                }
                let oldest = animations.iter().filter(|(known, _)| **known != id).min_by_key(|(_, a)| a.seen).map(|(k, _)| *k)?;
                animations.remove(&oldest);
                Some(oldest)
            });
            with_app(|app| {
                app.refresh_message(id);
                if let Some(old) = evicted {
                    app.refresh_message(old);
                }
            });
        },
    );
}

/// The frame of sticker `id` that is due now. Called while drawing, so it
/// touches nothing but this module's state.
fn frame(id: i32) -> Image {
    STATE.with(|s| {
        let Ok(mut state) = s.try_borrow_mut() else { return Image::default() };
        let now = Instant::now();
        let asleep = state.last_request.is_none_or(|at| now - at >= IDLE);
        state.last_request = Some(now);
        if asleep {
            // Setting a property is not allowed while drawing.
            slint::Timer::single_shot(Duration::ZERO, || set_playing(true));
        }
        let Some(animation) = state.animations.get_mut(&id) else { return Image::default() };
        animation.seen = now;
        let composition = animation.renderer.composition();
        let due = frame_at((now - animation.started).as_secs_f32(), composition.frame_rate, composition.frame_count());
        if animation.frame != Some(due) {
            animation.frame = Some(due);
            let (width, height) = (animation.width, animation.height);
            // A frame that fails to draw leaves the previous one.
            if animation.renderer.render(due as f32, &mut animation.pixels, width, height, RenderOptions::default()).is_ok() {
                let mut buffer = SharedPixelBuffer::<Rgba8Pixel>::new(width, height);
                for (out, pixel) in buffer.make_mut_bytes().chunks_exact_mut(4).zip(&animation.pixels) {
                    out.copy_from_slice(&pixel.to_le_bytes());
                }
                animation.image = Image::from_rgba8_premultiplied(buffer);
            }
        }
        animation.image.clone()
    })
}

fn set_playing(on: bool) {
    if let Some(ui) = ui() {
        ui.global::<Stickers>().set_playing(on);
    }
}

/// One tick: the visible cells ask again, unless nobody has for a while.
fn advance() {
    let idle = STATE.with(|s| s.borrow().last_request.is_none_or(|at| at.elapsed() >= IDLE));
    if let Some(ui) = ui() {
        let stickers = ui.global::<Stickers>();
        // The tick changes either way: a sticker drawn later sees a new
        // value, asks for its frame and wakes the timer up.
        stickers.set_tick(stickers.get_tick().wrapping_add(1));
        if idle {
            stickers.set_playing(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_loop() {
        assert_eq!(frame_at(0.0, 60.0, 180), 0);
        assert_eq!(frame_at(1.0, 60.0, 180), 60);
        assert_eq!(frame_at(3.0, 60.0, 180), 0);
        assert_eq!(frame_at(5.0, 0.0, 180), 0);
        assert_eq!(frame_at(5.0, 60.0, 1), 0);
    }

    #[test]
    fn only_tgs_files_animate() {
        assert!(is_animated("AnimatedSticker.tgs"));
        assert!(!is_animated("sticker.webm"));
        assert!(!is_animated(""));
    }

    #[test]
    fn broken_files_are_refused() {
        assert!(parse(b"").is_none());
        assert!(parse(b"not gzip at all").is_none());
    }

    #[test]
    fn a_sticker_unpacks_and_draws() {
        use std::io::Write;
        let json = br#"{"v":"5.5.2","fr":60,"ip":0,"op":60,"w":512,"h":512,"layers":[{"ty":4,"ip":0,"op":60,"st":0,"ks":{"o":{"a":0,"k":100},"r":{"a":0,"k":0},"p":{"a":1,"k":[{"t":0,"s":[128,256,0],"e":[384,256,0],"i":{"x":0.5,"y":1},"o":{"x":0.5,"y":0}},{"t":59}]},"a":{"a":0,"k":[0,0,0]},"s":{"a":0,"k":[100,100,100]}},"shapes":[{"ty":"gr","it":[{"ty":"rc","p":{"a":0,"k":[0,0]},"s":{"a":0,"k":[100,100]},"r":{"a":0,"k":0}},{"ty":"fl","c":{"a":0,"k":[1,0,0,1]},"o":{"a":0,"k":100}},{"ty":"tr","p":{"a":0,"k":[0,0]},"a":{"a":0,"k":[0,0]},"s":{"a":0,"k":[100,100]},"r":{"a":0,"k":0},"o":{"a":0,"k":100}}]}]}]}"#;
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gz.write_all(json).unwrap();
        let composition = parse(&gz.finish().unwrap()).unwrap();
        assert_eq!(composition.frame_count(), 60);
        let mut renderer = CPURenderer::new(composition);
        let mut pixels = vec![0u32; 64 * 64];
        renderer.render(0.0, &mut pixels, 64, 64, RenderOptions::default()).unwrap();
        // Red square around x = 16, y = 32: bytes are R, G, B, A.
        assert_eq!(pixels[32 * 64 + 16].to_le_bytes(), [255, 0, 0, 255]);
        assert_eq!(pixels[32 * 64 + 60], 0);
    }
}
