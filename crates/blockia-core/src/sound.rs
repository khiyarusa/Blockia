//! Stage 30 sounds and music: Ogg Vorbis header validation, deterministic
//! waveform envelope, trim/fade checks, sounds.json / jukebox_song /
//! block_sound_set data builders and previews for the UI and 3D scene.

use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use crate::ir::{ModProject, Node, Provenance, SoundCategory, SoundNode};

pub const MAX_OGG_BYTES: usize = 512 * 1024;
pub const MIN_DURATION_MS: u32 = 50;
pub const MAX_DURATION_MS: u32 = 30_000;
pub const MIN_TRIM_MS: u32 = 50;
pub const WAVEFORM_BUCKETS: usize = 48;

pub struct SoundIssue {
    pub code: &'static str,
    pub severity: &'static str,
    pub field: String,
    pub message_fa: String,
    pub technical: String,
    pub fix: Option<crate::command::Command>,
}

fn sissue(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> SoundIssue {
    SoundIssue {
        code,
        severity: "error",
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
        fix: None,
    }
}

fn swarning(
    code: &'static str,
    field: impl Into<String>,
    message_fa: impl Into<String>,
    technical: impl Into<String>,
) -> SoundIssue {
    SoundIssue {
        code,
        severity: "warning",
        field: field.into(),
        message_fa: message_fa.into(),
        technical: technical.into(),
        fix: None,
    }
}

/// Parsed Ogg Vorbis identification + duration metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OggVorbisInfo {
    pub channels: u8,
    pub sample_rate: u32,
    pub duration_ms: u32,
    pub granule: u64,
    pub bytes_len: usize,
    pub pages: usize,
}

fn le_u32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn le_i64(b: &[u8]) -> i64 {
    i64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
}

/// Structural check for Ogg Vorbis audio: OggS page framing, Vorbis
/// identification header (mono/stereo, 8–48 kHz), last granule position as
/// duration. Does not decode audio; it rejects renamed WAV/MP3 or truncated
/// containers before anything is exported.
pub fn parse_ogg_vorbis(bytes: &[u8]) -> Result<OggVorbisInfo, String> {
    if bytes.len() < 64 {
        return Err("file too small for Ogg Vorbis".to_string());
    }
    if &bytes[0..4] != b"OggS" {
        return Err("missing OggS capture pattern".to_string());
    }
    let mut offset = 0usize;
    let mut pages = 0usize;
    let mut channels: Option<u8> = None;
    let mut sample_rate: Option<u32> = None;
    let mut last_granule: i64 = -1;
    while offset + 27 <= bytes.len() {
        if &bytes[offset..offset + 4] != b"OggS" {
            return Err(format!("page {pages} missing OggS at offset {offset}"));
        }
        let granule = le_i64(&bytes[offset + 6..offset + 14]);
        let seg_count = bytes[offset + 26] as usize;
        let table_start = offset + 27;
        let body_start = table_start + seg_count;
        if body_start > bytes.len() {
            return Err("truncated segment table".to_string());
        }
        let body_len: usize = bytes[table_start..body_start]
            .iter()
            .map(|&v| v as usize)
            .sum();
        let next = body_start + body_len;
        if next > bytes.len() {
            return Err("truncated page body".to_string());
        }
        if granule >= 0 {
            last_granule = granule;
        }
        if channels.is_none() {
            let body = &bytes[body_start..next];
            if body.len() >= 30 && body[0] == 1 && &body[1..7] == b"vorbis" {
                let version = le_u32(&body[7..11]);
                if version != 0 {
                    return Err(format!("unsupported Vorbis version {version}"));
                }
                let ch = body[11];
                let rate = le_u32(&body[12..16]);
                if !(1..=2).contains(&ch) {
                    return Err(format!(
                        "unsupported channel count {ch} (need mono or stereo)"
                    ));
                }
                if !(8_000..=48_000).contains(&rate) {
                    return Err(format!("sample rate {rate} outside 8000..=48000 Hz"));
                }
                channels = Some(ch);
                sample_rate = Some(rate);
            }
        }
        pages += 1;
        offset = next;
    }
    let channels = channels.ok_or_else(|| "no Vorbis identification header".to_string())?;
    let sample_rate = sample_rate.ok_or_else(|| "missing sample rate".to_string())?;
    if last_granule <= 0 {
        return Err("missing final granule position (empty audio)".to_string());
    }
    let granule = last_granule as u64;
    let duration_ms =
        ((granule as u128 * 1000 + sample_rate as u128 / 2) / sample_rate as u128) as u32;
    Ok(OggVorbisInfo {
        channels,
        sample_rate,
        duration_ms,
        granule,
        bytes_len: bytes.len(),
        pages,
    })
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn encode_base64(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64[((n >> 18) & 63) as usize] as char);
        out.push(B64[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            B64[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            B64[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

pub fn decode_base64(text: &str) -> Result<Vec<u8>, String> {
    let clean: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if clean.len() % 4 != 0 {
        return Err("base64 length must be a multiple of 4".to_string());
    }
    let val = |c: u8| -> Result<u32, String> {
        match c {
            b'A'..=b'Z' => Ok((c - b'A') as u32),
            b'a'..=b'z' => Ok((c - b'a' + 26) as u32),
            b'0'..=b'9' => Ok((c - b'0' + 52) as u32),
            b'+' => Ok(62),
            b'/' => Ok(63),
            _ => Err(format!("invalid base64 byte {}", c as char)),
        }
    };
    let mut out = Vec::with_capacity(clean.len() / 4 * 3);
    for (ci, chunk) in clean.chunks(4).enumerate() {
        let pad = chunk.iter().filter(|&&c| c == b'=').count();
        if pad > 2 || (pad > 0 && ci != clean.len() / 4 - 1) {
            return Err("misplaced base64 padding".to_string());
        }
        let a = val(chunk[0])?;
        let b = val(chunk[1])?;
        let c = if chunk[2] == b'=' { 0 } else { val(chunk[2])? };
        let d = if chunk[3] == b'=' { 0 } else { val(chunk[3])? };
        let n = (a << 18) | (b << 12) | (c << 6) | d;
        out.push(((n >> 16) & 255) as u8);
        if pad < 2 {
            out.push(((n >> 8) & 255) as u8);
        }
        if pad < 1 {
            out.push((n & 255) as u8);
        }
    }
    Ok(out)
}

pub fn sound_bytes(sound: &SoundNode) -> Result<Vec<u8>, String> {
    decode_base64(&sound.ogg_base64)
}

#[allow(clippy::too_many_arguments)]
pub fn default_sound(
    uuid: String,
    id: String,
    name_fa: String,
    name_en: String,
    category: SoundCategory,
    bytes: &[u8],
    file_name: String,
    provenance: Provenance,
) -> SoundNode {
    let info = parse_ogg_vorbis(bytes).unwrap_or(OggVorbisInfo {
        channels: 1,
        sample_rate: 44_100,
        duration_ms: 0,
        granule: 0,
        bytes_len: bytes.len(),
        pages: 0,
    });
    let duration = info.duration_ms;
    SoundNode {
        uuid,
        id,
        name_fa,
        name_en,
        category,
        ogg_file_name: file_name,
        ogg_base64: encode_base64(bytes),
        sample_rate: info.sample_rate,
        channels: info.channels,
        duration_ms: duration,
        trim_start_ms: 0,
        trim_end_ms: duration,
        fade_in_ms: 0,
        fade_out_ms: 0,
        volume: 1.0,
        pitch: 1.0,
        subtitle_fa: String::new(),
        subtitle_en: String::new(),
        provenance,
        music_disc: false,
        disc_comparator_output: 11,
        wire_block_uuid: None,
    }
}

/// Deterministic envelope derived from Ogg page bodies mapped onto the
/// timeline; used as the immediate waveform before the browser's native
/// Vorbis decoder provides sample peaks, and as the golden-stable data source.
pub fn waveform_envelope(bytes: &[u8], duration_ms: u32) -> Vec<f32> {
    let mut energies = vec![0.0f32; WAVEFORM_BUCKETS];
    if duration_ms == 0 || bytes.len() < 27 {
        return energies;
    }
    let mut offset = 0usize;
    // (granule, body offset, body length)
    let mut pages: Vec<(u64, usize, usize)> = Vec::new();
    while offset + 27 <= bytes.len() && &bytes[offset..offset + 4] == b"OggS" {
        let granule = le_i64(&bytes[offset + 6..offset + 14]);
        let seg_count = bytes[offset + 26] as usize;
        let table_start = offset + 27;
        let body_start = table_start + seg_count;
        if body_start > bytes.len() {
            break;
        }
        let body_len: usize = bytes[table_start..body_start]
            .iter()
            .map(|&v| v as usize)
            .sum();
        let next = body_start + body_len;
        if next > bytes.len() {
            break;
        }
        // Skip header pages (identification/comment/setup carry no timeline).
        let is_audio = body_len > 0 && granule >= 0;
        if is_audio {
            let header = &bytes[body_start..body_start.min(body_start + 8)];
            let header_page = header.first() == Some(&1)
                && body_start + 7 <= bytes.len()
                && &bytes[body_start + 1..body_start + 7] == b"vorbis";
            if !header_page {
                pages.push((granule as u64, body_start, body_len));
            }
        }
        offset = next;
    }
    if pages.is_empty() {
        return energies;
    }
    let total_granule = pages.iter().map(|(g, _, _)| *g).max().unwrap_or(1).max(1);
    let mut prev_g = 0u64;
    for (g, body_start, body_len) in pages {
        let start = prev_g.min(total_granule);
        let end = g.min(total_granule).max(start);
        prev_g = g;
        let b0 = ((start as u128 * WAVEFORM_BUCKETS as u128) / total_granule as u128) as usize;
        let b1 = (((end as u128 * WAVEFORM_BUCKETS as u128) / total_granule as u128) as usize)
            .min(WAVEFORM_BUCKETS);
        if b1 <= b0 {
            continue;
        }
        let span = b1 - b0;
        let body = &bytes[body_start..body_start + body_len];
        for (k, bucket) in (b0..b1).enumerate() {
            let from = k * body_len / span;
            let to = (k + 1) * body_len / span;
            let slice = &body[from.min(body_len)..to.min(body_len)];
            let variation = if slice.len() > 1 {
                let mut sum = 0u64;
                for pair in slice.windows(2) {
                    sum += pair[0].abs_diff(pair[1]) as u64;
                }
                (sum as f32) / (slice.len() as f32 * 64.0)
            } else {
                0.0
            };
            let density = (slice.len() as f32).sqrt() / 8.0;
            energies[bucket] = energies[bucket].max(variation + density * 0.35);
        }
    }
    let max = energies.iter().cloned().fold(0.0f32, f32::max).max(0.0001);
    let mut out: Vec<f32> = energies
        .iter()
        .map(|e| (0.14 + 0.86 * (e / max)).clamp(0.0, 1.0))
        .collect();
    for i in 1..out.len() {
        out[i] = (out[i] * 0.65 + out[i - 1] * 0.35).clamp(0.0, 1.0);
    }
    out
}

pub fn sound_issues(project: &ModProject, sound: &SoundNode) -> Vec<SoundIssue> {
    let mut out = Vec::new();
    if sound.name_fa.trim().is_empty() && sound.name_en.trim().is_empty() {
        out.push(sissue(
            "identity.name_missing",
            "nameFa",
            "یه اسم فارسی یا انگلیسی برای صدا بنویس.",
            "sound name fa/en both empty",
        ));
    }
    let bytes_result = sound_bytes(sound);
    let info_result = bytes_result
        .as_deref()
        .map_err(|e| e.to_string())
        .and_then(parse_ogg_vorbis);
    match info_result {
        Err(detail) => {
            out.push(sissue(
                "sound.ogg_invalid",
                "oggBase64",
                "فایل صدای این شیء OGG وربیس معتبر نیست؛ یه فایل .ogg سالم (مونو یا استریو، ۸ تا ۴۸ کیلوهرتز) وارد کن.",
                format!("invalid ogg vorbis: {detail}"),
            ));
        }
        Ok(info) => {
            if bytes_result.as_ref().map(|b| b.len()).unwrap_or(0) > MAX_OGG_BYTES {
                out.push(sissue(
                    "sound.ogg_invalid",
                    "oggBase64",
                    "حجم فایل صدا از ۵۱۲ کیلوبایت بیشتره؛ یه فایل کوتاه‌تر یا کم‌کیفیت‌تر وارد کن.",
                    format!(
                        "ogg bytes {} exceed cap {MAX_OGG_BYTES}",
                        bytes_result.as_ref().map(|b| b.len()).unwrap_or(0)
                    ),
                ));
            }
            if info.duration_ms < MIN_DURATION_MS {
                out.push(sissue(
                    "sound.ogg_invalid",
                    "oggBase64",
                    "صدای واردشده خیلی کوتاهه (کمتر از ۵۰ میلی‌ثانیه).",
                    format!("ogg duration {}ms below minimum", info.duration_ms),
                ));
            }
            if info.duration_ms > MAX_DURATION_MS {
                out.push(sissue(
                    "sound.ogg_invalid",
                    "oggBase64",
                    "مدت صدا از ۳۰ ثانیه بیشتره؛ برای مودهای سبک صدای کوتاه‌تر وارد کن.",
                    format!("ogg duration {}ms above maximum", info.duration_ms),
                ));
            }
            if sound.sample_rate != info.sample_rate
                || sound.channels != info.channels
                || sound.duration_ms != info.duration_ms
            {
                out.push(sissue(
                    "sound.ogg_invalid",
                    "oggBase64",
                    "اطلاعات سربرگ OGG با مشخصات ذخیره‌شدهٔ صدا نمی‌خونه؛ صدا رو دوباره وارد کن.",
                    format!(
                        "stored {}Hz/{}ch/{}ms vs header {}Hz/{}ch/{}ms",
                        sound.sample_rate,
                        sound.channels,
                        sound.duration_ms,
                        info.sample_rate,
                        info.channels,
                        info.duration_ms
                    ),
                ));
            }
        }
    }
    if !sound.volume.is_finite() || !(0.0..=1.0).contains(&sound.volume) {
        out.push(sissue(
            "numeric.sound_volume",
            "volume",
            "صدای پیش‌فرض باید بین ۰ تا ۱ باشه (۱ یعنی کامل).",
            format!("sound volume {} outside 0..=1", sound.volume),
        ));
    }
    if !sound.pitch.is_finite() || !(0.5..=2.0).contains(&sound.pitch) {
        out.push(sissue(
            "numeric.sound_pitch",
            "pitch",
            "زیر و بمی صدا باید بین ۰٫۵ تا ۲ باشه (۱ یعنی طبیعی).",
            format!("sound pitch {} outside 0.5..=2", sound.pitch),
        ));
    }
    if sound.trim_start_ms >= sound.trim_end_ms {
        out.push(sissue(
            "numeric.sound_trim",
            "trimEndMs",
            "نقطهٔ پایان برش باید بعد از نقطهٔ شروع باشه.",
            format!(
                "sound trim start {} >= end {}",
                sound.trim_start_ms, sound.trim_end_ms
            ),
        ));
    } else if sound.duration_ms > 0 && sound.trim_end_ms > sound.duration_ms {
        out.push(sissue(
            "numeric.sound_trim",
            "trimEndMs",
            "نقطهٔ پایان برش از طول خود صدا بیشتره؛ بذارش روی طول صدا یا کمتر.",
            format!(
                "sound trim end {} > duration {}",
                sound.trim_end_ms, sound.duration_ms
            ),
        ));
    } else if sound.trim_end_ms.saturating_sub(sound.trim_start_ms) < MIN_TRIM_MS {
        out.push(sissue(
            "numeric.sound_trim",
            "trimEndMs",
            "بخش انتخاب‌شده برای پخش خیلی کوتاهه؛ حداقل ۵۰ میلی‌ثانیه لازمه.",
            format!(
                "trimmed length {}ms below minimum",
                sound.trim_end_ms.saturating_sub(sound.trim_start_ms)
            ),
        ));
    }
    let trimmed_len = sound.trim_end_ms.saturating_sub(sound.trim_start_ms);
    if sound.fade_in_ms > trimmed_len
        || sound.fade_out_ms > trimmed_len
        || sound.fade_in_ms.saturating_add(sound.fade_out_ms) > trimmed_len
    {
        out.push(sissue(
            "numeric.sound_fade",
            "fadeInMs",
            "مجموع محو شدن اول و آخر نباید از طول بخش انتخاب‌شده بیشتر باشه.",
            format!(
                "fade {} + {} exceeds trimmed length {}",
                sound.fade_in_ms, sound.fade_out_ms, trimmed_len
            ),
        ));
    }
    if sound.subtitle_fa.trim().is_empty() && sound.subtitle_en.trim().is_empty() {
        let mut w = swarning(
            "sound.subtitle_missing",
            "subtitleFa",
            "زیرنویس فارسی و انگلیسی خالی‌اند؛ زیرنویس به بازیکن‌های ناشنوا کمک می‌کنه بفهمن چه صدایی پخش شد.",
            "sound subtitle fa/en both empty",
        );
        w.fix = Some(crate::command::Command::SetSoundField {
            uuid: sound.uuid.clone(),
            update: crate::command::SoundFieldUpdate::SubtitleFa(
                if sound.name_fa.trim().is_empty() {
                    sound.name_en.clone()
                } else {
                    sound.name_fa.clone()
                },
            ),
        });
        out.push(w);
    }
    if sound.provenance.license.trim().is_empty() {
        out.push(sissue(
            "legal.sound_license",
            "provenance",
            "مجوز این فایل صدا رو مشخص کن (مثلاً CC0 یا CC-BY) تا موقع خروجی سند مجوز درست باشه.",
            "sound provenance license empty",
        ));
    }
    if sound.provenance.author.trim().is_empty() {
        out.push(sissue(
            "legal.sound_author",
            "provenance",
            "اسم سازندهٔ این فایل صدا رو بنویس تا در اعتبارها بیاد.",
            "sound provenance author empty",
        ));
    }
    if let Some(uuid) = sound.wire_block_uuid.as_deref() {
        match project.nodes.get(uuid) {
            Some(Node::Block(_)) => {
                let others: Vec<&SoundNode> = project
                    .sounds()
                    .into_iter()
                    .filter(|s| s.uuid != sound.uuid && s.wire_block_uuid.as_deref() == Some(uuid))
                    .collect();
                if !others.is_empty() {
                    out.push(swarning(
                        "sound.block_wiring_duplicate",
                        "wireBlockUuid",
                        "چند صدا به یک بلوک وصل‌اند؛ فقط صداهای اول اعمال می‌شه. یه صدای دیگه برای این بلوک انتخاب کن.",
                        format!("block {uuid} wired by {} sounds", others.len() + 1),
                    ));
                }
            }
            _ => out.push(sissue(
                "reference.sound_block",
                "wireBlockUuid",
                "بلوکی که برای اتصال صدا انتخاب شده پیدا نشد؛ شاید حذف شده. یه بلوک تازه انتخاب کن.",
                format!("wired block {uuid} missing"),
            )),
        }
    }
    if sound.music_disc {
        if !(1..=15).contains(&sound.disc_comparator_output) {
            out.push(sissue(
                "numeric.sound_disc_comparator",
                "discComparatorOutput",
                "خروجی مقایسه‌گر دیسک باید بین ۱ تا ۱۵ باشه.",
                format!(
                    "disc comparator output {} outside 1..=15",
                    sound.disc_comparator_output
                ),
            ));
        }
        if let Some(path) = crate::ir::registry_path(&sound.id) {
            let disc_id = format!("{}:music_disc_{path}", project.meta.mod_id);
            if project.item_by_id(&disc_id).is_some() {
                out.push(sissue(
                    "sound.disc_item_conflict",
                    "musicDisc",
                    format!("آیتمی با شناسهٔ «{disc_id}» از قبل توی پروژه هست؛ اسم دیسک رو عوض کن یا اون آیتم رو بردار."),
                    format!("music disc item id {disc_id} conflicts with existing item"),
                ));
            }
        }
    }
    out
}

pub fn sound_event_id(sound: &SoundNode) -> String {
    sound.id.clone()
}

pub fn sound_path(sound: &SoundNode) -> String {
    crate::ir::registry_path(&sound.id)
        .unwrap_or(&sound.id)
        .to_string()
}

pub fn disc_item_id(project: &ModProject, sound: &SoundNode) -> String {
    format!("{}:music_disc_{}", project.meta.mod_id, sound_path(sound))
}

/// sounds.json event entry (schema verified against 26.4.1
/// `SoundEventRegistrationSerializer`: replace/subtitle/sounds; sound entries
/// name/volume/pitch/weight/preload/stream/attenuation_distance/type).
pub fn sounds_json(project: &ModProject) -> serde_json::Value {
    let mod_id = &project.meta.mod_id;
    let mut root = serde_json::Map::new();
    for sound in project.sounds() {
        let path = sound_path(sound);
        let volume = if sound.volume.is_finite() {
            sound.volume.clamp(0.0, 1.0)
        } else {
            1.0
        };
        let pitch = if sound.pitch.is_finite() {
            sound.pitch.clamp(0.5, 2.0)
        } else {
            1.0
        };
        root.insert(
            path.clone(),
            json!({
                "subtitle": format!("subtitles.{mod_id}.{}", path.replace('/', ".")),
                "sounds": [{
                    "name": format!("{mod_id}:{path}"),
                    "volume": round3(volume),
                    "pitch": round3(pitch),
                    "weight": 1,
                    "stream": sound.music_disc,
                    "attenuation_distance": if sound.music_disc { 96 } else { 16 }
                }]
            }),
        );
    }
    serde_json::Value::Object(root)
}

fn round3(v: f32) -> f64 {
    ((v as f64) * 1000.0).round() / 1000.0
}

pub fn jukebox_song_json(sound: &SoundNode) -> serde_json::Value {
    let mod_id = sound.id.split(':').next().unwrap_or("mod");
    let path = sound_path(sound);
    json!({
        "comparator_output": sound.disc_comparator_output,
        "description": { "translate": format!("jukebox_song.{mod_id}.{}", path.replace('/', ".")) },
        "length_in_seconds": round3(sound.duration_ms as f32 / 1000.0),
        "sound_event": sound.id
    })
}

pub fn block_sound_set_json(sound: &SoundNode) -> serde_json::Value {
    json!({
        "break_sound": sound.id,
        "fall_sound": sound.id,
        "hit_sound": sound.id,
        "place_sound": sound.id,
        "step_sound": sound.id
    })
}

/// Original 16x16 music-disc icon: dark vinyl rings with a category-colored
/// center label and highlight; deterministic and generated from the sound id.
pub fn disc_icon_pixels(sound: &SoundNode) -> Vec<u8> {
    let seed = sound
        .id
        .bytes()
        .fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let accent = match sound.category {
        SoundCategory::Record | SoundCategory::Music => [255u8, 180, 84],
        SoundCategory::Block => [190, 150, 110],
        SoundCategory::Hostile => [230, 96, 80],
        SoundCategory::Neutral | SoundCategory::Ambient => [122, 196, 128],
        SoundCategory::Weather => [130, 180, 255],
        SoundCategory::Player | SoundCategory::Voice => [214, 160, 255],
        SoundCategory::Master => [220, 220, 228],
    };
    let mut out = Vec::with_capacity(16 * 16 * 4);
    for y in 0..16i32 {
        for x in 0..16i32 {
            let dx = x as f32 - 7.5;
            let dy = y as f32 - 7.5;
            let r = (dx * dx + dy * dy).sqrt();
            if r > 7.6 {
                out.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }
            let groove = ((r * 3.0) as i32 + (seed % 3) as i32) % 2;
            let mut rgb = if r < 2.6 {
                accent
            } else if r < 3.4 {
                [245, 240, 230]
            } else {
                let base = if groove == 0 { 26 } else { 40 };
                [base, base + 4, base + 10]
            };
            let shine = ((x + y + (seed % 7) as i32) % 13 == 0) && r > 3.4 && r < 7.4;
            if shine {
                rgb = [
                    rgb[0].saturating_add(70),
                    rgb[1].saturating_add(70),
                    rgb[2].saturating_add(80),
                ];
            }
            if r > 7.0 {
                rgb = [rgb[0] / 2, rgb[1] / 2, rgb[2] / 2];
            }
            out.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
    }
    out
}

pub fn sound_preview(project: &ModProject, sound: &SoundNode) -> SoundPreview {
    let info = sound_bytes(sound)
        .ok()
        .and_then(|b| parse_ogg_vorbis(&b).ok());
    let waveform = sound_bytes(sound)
        .map(|b| waveform_envelope(&b, sound.duration_ms))
        .unwrap_or_else(|_| vec![0.0; WAVEFORM_BUCKETS]);
    let wired_block_id =
        sound
            .wire_block_uuid
            .as_deref()
            .and_then(|u| match project.nodes.get(u) {
                Some(Node::Block(b)) => Some(b.id.clone()),
                _ => None,
            });
    let mob_labels: Vec<String> = project
        .mobs()
        .into_iter()
        .filter(|m| {
            m.ambient_sound == sound.id || m.hurt_sound == sound.id || m.death_sound == sound.id
        })
        .map(|m| m.id.clone())
        .collect();
    let disc_item_id = if sound.music_disc {
        Some(disc_item_id(project, sound))
    } else {
        None
    };
    let disc_icon = if sound.music_disc {
        disc_icon_pixels(sound)
    } else {
        Vec::new()
    };
    SoundPreview {
        duration_ms: sound.duration_ms,
        trimmed_ms: sound.trim_end_ms.saturating_sub(sound.trim_start_ms),
        sample_rate: info
            .as_ref()
            .map(|i| i.sample_rate)
            .unwrap_or(sound.sample_rate),
        channels: info.as_ref().map(|i| i.channels).unwrap_or(sound.channels),
        waveform,
        ogg_bytes: sound_bytes(sound).map(|b| b.len()).unwrap_or(0),
        subtitle_fa: sound.subtitle_fa.clone(),
        subtitle_en: sound.subtitle_en.clone(),
        category_label_fa: sound.category.label_fa().to_string(),
        event_id: sound_event_id(sound),
        disc_item_id,
        disc_name_fa: if sound.music_disc {
            Some(format!("دیسک موسیقی {}", sound.name_fa))
        } else {
            None
        },
        disc_icon,
        wired_block_id,
        wired_mob_labels: mob_labels,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
pub struct SoundPreview {
    pub duration_ms: u32,
    pub trimmed_ms: u32,
    pub sample_rate: u32,
    pub channels: u8,
    pub waveform: Vec<f32>,
    pub ogg_bytes: usize,
    pub subtitle_fa: String,
    pub subtitle_en: String,
    pub category_label_fa: String,
    pub event_id: String,
    pub disc_item_id: Option<String>,
    pub disc_name_fa: Option<String>,
    pub disc_icon: Vec<u8>,
    pub wired_block_id: Option<String>,
    pub wired_mob_labels: Vec<String>,
}

pub fn sound_summary(project: &ModProject, sound: &SoundNode) -> String {
    let path = sound_path(sound);
    let disc = if sound.music_disc {
        format!(
            "disc:{}(cmp:{})",
            disc_item_id(project, sound),
            sound.disc_comparator_output
        )
    } else {
        "disc:none".to_string()
    };
    let block = sound
        .wire_block_uuid
        .as_deref()
        .and_then(|u| match project.nodes.get(u) {
            Some(Node::Block(b)) => Some(b.id.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "none".to_string());
    let mobs: Vec<String> = project
        .mobs()
        .into_iter()
        .filter(|m| {
            m.ambient_sound == sound.id || m.hurt_sound == sound.id || m.death_sound == sound.id
        })
        .map(|m| m.id.clone())
        .collect();
    let mob_text = if mobs.is_empty() {
        "none".to_string()
    } else {
        mobs.join(",")
    };
    format!(
        "{}|category:{}|ogg:{}/{}|rate:{}|ch:{}|dur:{}ms|trim:{}-{}|fade:{}/{}|vol:{:.2}|pitch:{:.2}|subtitle:{}/{}/{}|{}|block:{}|mobs:{}",
        sound.id,
        sound.category.mc_name(),
        path,
        sound.ogg_file_name,
        sound.sample_rate,
        sound.channels,
        sound.duration_ms,
        sound.trim_start_ms,
        sound.trim_end_ms,
        sound.fade_in_ms,
        sound.fade_out_ms,
        sound.volume,
        sound.pitch,
        project.meta.mod_id,
        path,
        sound.subtitle_fa.trim().is_empty() && sound.subtitle_en.trim().is_empty(),
        disc,
        block,
        mob_text
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_roundtrip_and_rejects_bad_input() {
        for data in [b"".as_slice(), b"a", b"ab", b"abc", b"hello world"] {
            let enc = encode_base64(data);
            assert_eq!(decode_base64(&enc).unwrap(), data);
        }
        assert!(decode_base64("not base64!").is_err());
        assert!(decode_base64("abc").is_err());
    }

    #[test]
    fn fixture_ogg_headers_parse_and_waveform_is_stable() {
        let bytes = include_bytes!("../../../fixtures/ember_chime.ogg");
        let info = parse_ogg_vorbis(bytes).expect("valid fixture ogg");
        assert_eq!(info.channels, 1);
        assert_eq!(info.sample_rate, 44_100);
        assert!(
            (595..=605).contains(&info.duration_ms),
            "duration {}",
            info.duration_ms
        );
        assert!(info.bytes_len > 1000 && info.pages > 2);
        let w1 = waveform_envelope(bytes, info.duration_ms);
        let w2 = waveform_envelope(bytes, info.duration_ms);
        assert_eq!(w1.len(), WAVEFORM_BUCKETS);
        assert_eq!(w1, w2);
        assert!(w1.iter().any(|v| *v > 0.2));
        assert!(w1.iter().all(|v| (0.0..=1.0).contains(v)));
        assert!(parse_ogg_vorbis(b"RIFF\0\0\0\0WAVEfmt ").is_err());
        assert!(parse_ogg_vorbis(&bytes[..200]).is_err());
    }

    #[test]
    fn sound_fixture_issues_and_preview_are_clean() {
        let project = crate::fixture::sound_project();
        for sound in project.sounds() {
            let issues = sound_issues(&project, sound);
            assert!(
                issues.iter().all(|i| i.severity != "error"),
                "{}: {:?}",
                sound.id,
                issues
                    .iter()
                    .map(|i| (i.code, i.message_fa.clone()))
                    .collect::<Vec<_>>()
            );
        }
        let chime = project.sound_by_id("firecraft:ember_chime").unwrap();
        let preview = sound_preview(&project, chime);
        assert_eq!(preview.waveform.len(), WAVEFORM_BUCKETS);
        assert_eq!(
            preview.disc_item_id.as_deref(),
            Some("firecraft:music_disc_ember_chime")
        );
        assert_eq!(preview.disc_icon.len(), 16 * 16 * 4);
        assert_eq!(preview.subtitle_fa, "صدای زنگ اخگر");
        let json = sounds_json(&project);
        assert_eq!(
            json["ember_chime"]["sounds"][0]["name"],
            "firecraft:ember_chime"
        );
        assert_eq!(json["ember_chime"]["sounds"][0]["pitch"], 1.0);
        assert!(
            !json["ember_chime"]["sounds"][0]
                .as_object()
                .unwrap()
                .contains_key("category")
        );
        let song = jukebox_song_json(chime);
        assert_eq!(song["sound_event"], "firecraft:ember_chime");
        assert_eq!(song["comparator_output"], 11);
        let block = block_sound_set_json(project.sound_by_id("firecraft:ember_whoosh").unwrap());
        assert_eq!(block["break_sound"], "firecraft:ember_whoosh");
        assert!(
            sound_summary(&project, chime)
                .contains("disc:firecraft:music_disc_ember_chime(cmp:11)")
        );
    }

    #[test]
    fn sound_issues_catch_ranges_trim_fade_license_and_wiring() {
        let project = crate::fixture::sound_project();
        let mut s = project
            .sound_by_id("firecraft:ember_chime")
            .unwrap()
            .clone();
        s.volume = 2.0;
        s.pitch = 0.1;
        s.trim_start_ms = 500;
        s.trim_end_ms = 100;
        s.fade_in_ms = 400;
        s.fade_out_ms = 400;
        s.provenance.license = String::new();
        s.provenance.author = String::new();
        s.wire_block_uuid = Some("missing-block".to_string());
        s.disc_comparator_output = 99;
        s.subtitle_fa = String::new();
        s.subtitle_en = String::new();
        let issues = sound_issues(&project, &s);
        let has =
            |code: &str, field: &str| issues.iter().any(|i| i.code == code && i.field == field);
        assert!(has("numeric.sound_volume", "volume"));
        assert!(has("numeric.sound_pitch", "pitch"));
        assert!(has("numeric.sound_trim", "trimEndMs"));
        assert!(has("numeric.sound_fade", "fadeInMs"));
        assert!(has("legal.sound_license", "provenance"));
        assert!(has("legal.sound_author", "provenance"));
        assert!(has("reference.sound_block", "wireBlockUuid"));
        assert!(has("numeric.sound_disc_comparator", "discComparatorOutput"));
        assert!(
            issues
                .iter()
                .any(|i| i.code == "sound.subtitle_missing" && i.severity == "warning")
        );
        let mut bad = s.clone();
        bad.ogg_base64 = encode_base64(b"RIFF definitely not ogg");
        assert!(
            sound_issues(&project, &bad)
                .iter()
                .any(|i| i.code == "sound.ogg_invalid")
        );
    }
}
