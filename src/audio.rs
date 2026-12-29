//! Le son : mixage des `.suk` décodés, sur le fil audio du Port Kit. Deux
//! usages, comme le pilote du jeu : la musique (en boucle, une à la fois) et
//! les bruitages (une note, superposables).

use std::sync::{Arc, Mutex, MutexGuard};

use port_kit::audio::{Format, Output};
pub use port_kit::audio::{Pcm, decode};

/// Une voix en cours : son PCM, sa position (en images source), si elle boucle,
/// son gain, et si c'est la musique (remplacée l'une par l'autre).
struct Voice {
    pcm: Arc<Pcm>,
    pos: f64,
    looped: bool,
    gain: f32,
    music: bool,
}

#[derive(Default)]
struct Mixer {
    voices: Vec<Voice>,
}

impl Mixer {
    fn render(&mut self, out: &mut [f32], format: Format) {
        out.fill(0.0);
        self.voices.retain_mut(|v| {
            let pc = usize::from(v.pcm.channels.max(1));
            let frames = v.pcm.samples.len() / pc;
            if frames == 0 {
                return false;
            }
            let step = f64::from(v.pcm.rate) / f64::from(format.rate);
            for frame in out.chunks_exact_mut(format.channels) {
                if v.pos >= frames as f64 {
                    if v.looped {
                        v.pos -= frames as f64;
                    } else {
                        return false;
                    }
                }
                let i = v.pos as usize;
                let t = (v.pos - i as f64) as f32;
                let next = if i + 1 < frames { i + 1 } else { i };
                for (c, o) in frame.iter_mut().enumerate() {
                    // Voie de sortie c → voie source (mono : tout vient de 0).
                    let sc = c.min(pc - 1);
                    let a = v.pcm.samples[i * pc + sc];
                    let b = v.pcm.samples[next * pc + sc];
                    *o += (a * (1.0 - t) + b * t) * v.gain;
                }
                v.pos += step;
            }
            true
        });
        for s in out {
            *s = s.clamp(-1.0, 1.0);
        }
    }
}

pub struct Audio {
    mixer: Arc<Mutex<Mixer>>,
    /// `None` : pas de sortie, rien ne joue.
    output: Option<Output>,
}

impl Default for Audio {
    fn default() -> Audio {
        Audio::new()
    }
}

impl Audio {
    pub fn new() -> Audio {
        let mut audio = Audio::silent();
        let mixer = audio.mixer.clone();
        audio.output = Output::open(move |out, format| lock(&mixer).render(out, format));
        audio
    }

    pub fn silent() -> Audio {
        Audio {
            mixer: Arc::new(Mutex::new(Mixer::default())),
            output: None,
        }
    }

    /// La musique, en boucle ou non (remplace la précédente : le jeu arrête
    /// toujours la musique en cours avant d'en demander une autre).
    pub fn play_music(&mut self, pcm: Arc<Pcm>, looped: bool) {
        if self.output.is_none() {
            return;
        }
        let mut m = lock(&self.mixer);
        m.voices.retain(|v| !v.music);
        m.voices.push(Voice {
            pcm,
            pos: 0.0,
            looped,
            gain: 1.0,
            music: true,
        });
    }

    pub fn stop_music(&mut self) {
        lock(&self.mixer).voices.retain(|v| !v.music);
    }

    /// Un bruitage (joué une fois, superposable).
    pub fn play_effect(&mut self, pcm: Arc<Pcm>) {
        if self.output.is_none() {
            return;
        }
        lock(&self.mixer).voices.push(Voice {
            pcm,
            pos: 0.0,
            looped: false,
            gain: 1.0,
            music: false,
        });
    }
}

/// Le mixeur, même si l'autre fil a paniqué en le tenant.
fn lock(mixer: &Mutex<Mixer>) -> MutexGuard<'_, Mixer> {
    mixer.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{self, Assets};
    use std::path::Path;

    /// Ne tourne que si l'image CD de dev est à la racine du dépôt.
    fn dev() -> Option<Assets> {
        let bin = data::find_disc(Path::new(env!("CARGO_MANIFEST_DIR")))?;
        Assets::open(&bin).ok()
    }

    #[test]
    fn decode_des_suk() {
        let Some(mut a) = dev() else { return };
        for name in ["cursor.suk", "kettei.suk", "bgm_title.suk"] {
            let bytes = a.ogg(name).unwrap_or_else(|e| panic!("{name}: {e}"));
            let pcm = decode(bytes).unwrap_or_else(|| panic!("{name}: décodage échoué"));
            assert!(
                (8000..=48000).contains(&pcm.rate),
                "{name}: fréquence {}",
                pcm.rate
            );
            assert!(
                (1..=2).contains(&pcm.channels),
                "{name}: {} voies",
                pcm.channels
            );
            assert!(!pcm.samples.is_empty(), "{name}: aucun échantillon");
        }
    }
}
