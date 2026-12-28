//! Recording voice messages: the microphone through `cpal`, encoded as Ogg
//! Opus (48 kHz mono), the format Telegram clients play as a voice message.
//! The input stream lives on its own thread (it cannot move between threads);
//! dropping `stop` ends it.

use std::cell::RefCell;
use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;
use std::time::Duration;

use ababuzubu_core::{actions, tr};
use opus_pure::{Application, OpusEncoder};

use crate::messages::Compose;
use crate::{AppWindow, format, menus, run, tg, ui, with_app};

const RATE: u32 = 48_000;
const BITRATE: i32 = 32_000;
/// Anything shorter is a slip of the mouse.
const MIN_SECONDS: f64 = 0.5;
/// Recording stops by itself here (and waits to be sent).
const MAX_SECONDS: f64 = 15.0 * 60.0;
/// Bars in the waveform, as other clients send.
const BARS: usize = 100;

#[derive(Default)]
struct Captured {
    samples: Vec<i16>,
    rate: u32,
    error: Option<String>,
}

impl Captured {
    fn seconds(&self) -> f64 {
        if self.rate == 0 { 0.0 } else { self.samples.len() as f64 / f64::from(self.rate) }
    }
}

struct Recording {
    peer: i64,
    generation: u64,
    captured: Arc<Mutex<Captured>>,
    /// Dropped to end the recording.
    stop: Option<mpsc::Sender<()>>,
    thread: JoinHandle<()>,
    /// Updates the time shown.
    _timer: slint::Timer,
}

thread_local! {
    static CURRENT: RefCell<Option<Recording>> = const { RefCell::new(None) };
}

pub fn wire(window: &AppWindow) {
    window.on_voice_start(start);
    window.on_voice_cancel(cancel);
    window.on_voice_send(send);
}

fn start() {
    if CURRENT.with(|c| c.borrow().is_some()) {
        return;
    }
    let Some(Some((peer, generation))) = with_app(|app| Some((app.chat?, app.generation))) else { return };
    let Some(window) = ui() else { return };
    if !window.get_chat_can_post() {
        return;
    }
    let captured = Arc::new(Mutex::new(Captured::default()));
    let (stop, stopped) = mpsc::channel();
    let shared = Arc::clone(&captured);
    let thread = std::thread::spawn(move || {
        if let Err(err) = capture(&shared, &stopped) {
            lock(&shared).error = Some(err);
        }
    });
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(200), tick);
    CURRENT.with(|c| {
        *c.borrow_mut() = Some(Recording { peer, generation, captured, stop: Some(stop), thread, _timer: timer });
    });
    window.set_voice_time(crate::audio::fmt_time(0.0).into());
    window.set_voice_recording(true);
}

fn lock(captured: &Mutex<Captured>) -> std::sync::MutexGuard<'_, Captured> {
    captured.lock().unwrap_or_else(|e| e.into_inner())
}

/// Runs on the recording thread until `stopped` hangs up.
fn capture(shared: &Arc<Mutex<Captured>>, stopped: &mpsc::Receiver<()>) -> Result<(), String> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let device = cpal::default_host().default_input_device().ok_or("no input device")?;
    let config = device.default_input_config().map_err(|e| e.to_string())?;
    lock(shared).rate = config.sample_rate().0;
    let channels = usize::from(config.channels()).max(1);
    let stream_config: cpal::StreamConfig = config.clone().into();
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => listen::<f32>(&device, &stream_config, shared, channels),
        cpal::SampleFormat::I16 => listen::<i16>(&device, &stream_config, shared, channels),
        cpal::SampleFormat::U16 => listen::<u16>(&device, &stream_config, shared, channels),
        cpal::SampleFormat::I32 => listen::<i32>(&device, &stream_config, shared, channels),
        other => Err(format!("sample format {other:?}")),
    }?;
    stream.play().map_err(|e| e.to_string())?;
    let _ = stopped.recv();
    Ok(())
}

fn listen<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    shared: &Arc<Mutex<Captured>>,
    channels: usize,
) -> Result<cpal::Stream, String>
where
    T: cpal::SizedSample,
    f32: cpal::FromSample<T>,
{
    use cpal::traits::DeviceTrait;
    use cpal::Sample;
    let (data, errors) = (Arc::clone(shared), Arc::clone(shared));
    device
        .build_input_stream(
            config,
            move |input: &[T], _: &cpal::InputCallbackInfo| {
                let mut captured = lock(&data);
                if captured.seconds() >= MAX_SECONDS {
                    return;
                }
                captured.samples.extend(input.chunks_exact(channels).map(|frame| {
                    let sum: f32 = frame.iter().map(|s| f32::from_sample(*s)).sum();
                    to_i16(sum / channels as f32)
                }));
            },
            move |err| lock(&errors).error = Some(err.to_string()),
            None,
        )
        .map_err(|e| e.to_string())
}

fn to_i16(sample: f32) -> i16 {
    (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16
}

/// Shows the time; leaves when the chat changed or the microphone failed.
fn tick() {
    let state = CURRENT.with(|c| {
        c.borrow().as_ref().map(|r| {
            let captured = lock(&r.captured);
            (r.peer, r.generation, captured.seconds(), captured.error.clone())
        })
    });
    let Some((peer, generation, seconds, error)) = state else { return };
    let same_chat = with_app(|app| app.chat == Some(peer) && app.generation == generation).unwrap_or(false);
    if let Some(error) = error {
        cancel();
        menus::toast(tr!("Could not use the microphone: {}", error));
    } else if !same_chat {
        cancel();
    } else if let Some(window) = ui() {
        window.set_voice_time(crate::audio::fmt_time(seconds).into());
    }
}

/// Ends the recording on screen and hands it over.
fn take() -> Option<Recording> {
    let mut recording = CURRENT.with(|c| c.borrow_mut().take())?;
    recording.stop = None;
    if let Some(window) = ui() {
        window.set_voice_recording(false);
    }
    Some(recording)
}

pub fn cancel() {
    // The thread sees the closed channel and leaves on its own.
    drop(take());
}

fn send() {
    let Some(Recording { peer, generation, captured, thread, .. }) = take() else { return };
    let reply = with_app(|app| match app.compose {
        Compose::Reply(id) => Some(id),
        _ => None,
    })
    .flatten();
    run(
        async move {
            let encoded = tokio::task::spawn_blocking(move || {
                let _ = thread.join();
                let captured = lock(&captured);
                if captured.seconds() < MIN_SECONDS {
                    return Err(tr!("The recording is too short"));
                }
                encode(&captured.samples, captured.rate)
            })
            .await
            .map_err(|e| e.to_string())??;
            actions::send_voice(tg(), peer, reply, encoded.file, encoded.seconds, encoded.waveform)
                .await
                .map_err(|err| format::error(&err))
        },
        move |result| match result {
            Ok(row) => {
                with_app(|app| {
                    if app.generation != generation || app.chat != Some(peer) {
                        return;
                    }
                    app.add_message(row);
                    if reply.is_some_and(|id| matches!(app.compose, Compose::Reply(current) if current == id)) {
                        app.compose = Compose::None;
                        if let Some(ui) = app.ui.upgrade() {
                            ui.set_bar_mode(Default::default());
                        }
                    }
                });
            }
            Err(text) => menus::toast(text),
        },
    );
}

struct Encoded {
    file: Vec<u8>,
    seconds: u64,
    waveform: Vec<u8>,
}

fn encode(samples: &[i16], rate: u32) -> Result<Encoded, String> {
    let pcm = resample(samples, rate);
    let mut encoder = OpusEncoder::new(RATE as i32, 1, Application::Voip).map_err(|e| e.to_string())?;
    encoder.bitrate_bps = BITRATE;
    let file = encoder.encode_ogg_s16(&pcm, Vec::new()).map_err(|e| e.to_string())?;
    Ok(Encoded { file, seconds: (pcm.len() as u64).div_ceil(u64::from(RATE)), waveform: pack_waveform(&loudness(samples)) })
}

/// Mono samples at `rate`, brought to 48 kHz by linear interpolation.
fn resample(input: &[i16], rate: u32) -> Vec<i16> {
    if rate == RATE || rate == 0 || input.is_empty() {
        return input.to_vec();
    }
    let step = f64::from(rate) / f64::from(RATE);
    let count = (input.len() as f64 / step) as usize;
    (0..count)
        .map(|i| {
            let at = i as f64 * step;
            let index = (at as usize).min(input.len() - 1);
            let a = f64::from(input[index]);
            let b = f64::from(input[(index + 1).min(input.len() - 1)]);
            (a + (b - a) * (at - index as f64)) as i16
        })
        .collect()
}

/// `BARS` peaks, 0..=31, the loudest one full.
fn loudness(samples: &[i16]) -> Vec<u8> {
    let peaks: Vec<u32> = (0..BARS)
        .map(|i| {
            let from = i * samples.len() / BARS;
            let to = (i + 1) * samples.len() / BARS;
            samples[from..to].iter().map(|s| u32::from(s.unsigned_abs())).max().unwrap_or(0)
        })
        .collect();
    let top = peaks.iter().copied().max().unwrap_or(0).max(1);
    peaks.iter().map(|p| (p * 31 / top) as u8).collect()
}

/// Telegram's waveform: 5-bit values one after another, low bits first (the
/// reverse of `audio::unpack_waveform`).
fn pack_waveform(values: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; (values.len() * 5).div_ceil(8)];
    for (i, value) in values.iter().enumerate() {
        let (byte, shift) = (i * 5 / 8, i * 5 % 8);
        let bits = u16::from(value & 31) << shift;
        out[byte] |= bits as u8;
        if shift > 3 {
            out[byte + 1] |= (bits >> 8) as u8;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waveform_survives_packing() {
        let values: Vec<u8> = (0..BARS).map(|i| (i * 7 % 32) as u8).collect();
        let packed = pack_waveform(&values);
        assert_eq!(packed.len(), 63);
        assert_eq!(&crate::audio::unpack_waveform(&packed)[..BARS], &values[..]);
    }

    #[test]
    fn resampling_keeps_the_length_in_time() {
        let second = vec![1000i16; 44_100];
        let out = resample(&second, 44_100);
        assert_eq!(out.len(), 48_000);
        assert!(out.iter().all(|s| *s == 1000));
        assert!(resample(&[], 44_100).is_empty());
    }

    #[test]
    fn loudness_is_relative_to_the_peak() {
        let mut samples = vec![100i16; 10_000];
        samples[..5_000].fill(-200);
        let bars = loudness(&samples);
        assert_eq!((bars[0], bars[99]), (31, 15));
        assert_eq!(loudness(&[]), vec![0; BARS]);
    }

    #[test]
    fn a_tone_becomes_ogg_opus() {
        let tone: Vec<i16> = (0..44_100 * 2)
            .map(|i| ((i as f32 * 440.0 * std::f32::consts::TAU / 44_100.0).sin() * 8000.0) as i16)
            .collect();
        let encoded = encode(&tone, 44_100).unwrap();
        assert_eq!(encoded.seconds, 2);
        assert_eq!(&encoded.file[..4], b"OggS");
        let mut reader = opus_pure::OggOpusReader::new_strict(&encoded.file[..]).unwrap();
        assert_eq!(reader.head().channel_count, 1);
        assert!(reader.packets().all(|p| p.is_ok()));
    }
}
