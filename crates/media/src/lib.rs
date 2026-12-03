use anyhow::{Context, Result};
use learnforge_core::MediaConfig;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct ClipResult {
    pub deep_link: Option<String>,
    pub local_clip_rel_path: Option<String>,
}

/// Builds a timestamped YouTube deep-link and, when enabled, uses yt-dlp + ffmpeg
/// to extract only the 60-90s highlight segment without downloading the full video.
pub fn prepare_highlight_clip(
    source_url: &str,
    slug: &str,
    start_secs: Option<u32>,
    brain_dir: &Path,
    media_cfg: &MediaConfig,
    force_download: bool,
) -> Result<ClipResult> {
    let is_youtube = source_url.contains("youtube.com/watch") || source_url.contains("youtu.be/");
    if !is_youtube {
        return Ok(ClipResult {
            deep_link: None,
            local_clip_rel_path: None,
        });
    }

    let start = start_secs.unwrap_or(30);
    let deep_link = if source_url.contains('?') {
        format!("{source_url}&t={start}s")
    } else {
        format!("{source_url}?t={start}s")
    };

    if !(media_cfg.enable_clip_download || force_download) {
        return Ok(ClipResult {
            deep_link: Some(deep_link),
            local_clip_rel_path: None,
        });
    }

    let media_dir = brain_dir.join("media");
    std::fs::create_dir_all(&media_dir)
        .with_context(|| format!("failed to create media dir {}", media_dir.display()))?;

    let end = start.saturating_add(media_cfg.clip_duration_secs.max(30));
    let section = format!("*{start}-{end}");
    let out_file = media_dir.join(format!("{slug}-clip.mp4"));

    let status = Command::new("yt-dlp")
        .args([
            "--download-sections",
            &section,
            "--force-keyframes-at-cuts",
            "-f",
            "bestvideo[height<=720][ext=mp4]+bestaudio[ext=m4a]/best[height<=720][ext=mp4]/best",
            "--merge-output-format",
            "mp4",
            "-o",
            out_file.to_str().unwrap_or("clip.mp4"),
            source_url,
        ])
        .status();

    let local_clip_rel_path = match status {
        Ok(s) if s.success() && out_file.exists() => Some(format!("media/{slug}-clip.mp4")),
        _ => None,
    };

    Ok(ClipResult {
        deep_link: Some(deep_link),
        local_clip_rel_path,
    })
}

/// Phase 4: Generates a zero-cost offline narrated recap short (.mp4) on macOS
/// using native `say` TTS + rendered SVG visual card + `ffmpeg`.
pub fn generate_narrated_short(
    slug: &str,
    title: &str,
    skill_domain: &str,
    tldr: &str,
    mental_model: &str,
    brain_dir: &Path,
) -> Result<PathBuf> {
    let media_dir = brain_dir.join("media");
    std::fs::create_dir_all(&media_dir)
        .with_context(|| format!("failed to create media dir {}", media_dir.display()))?;

    let work_dir = std::env::temp_dir().join(format!("learnforge-short-{slug}"));
    std::fs::create_dir_all(&work_dir)?;

    let audio_path = work_dir.join("narration.aiff");
    let svg_path = work_dir.join("slide.svg");
    let out_mp4 = media_dir.join(format!("{slug}-short.mp4"));

    // 1. Render crisp dark-mode SVG visual card
    let svg = build_slide_svg(title, skill_domain, tldr, mental_model);
    std::fs::write(&svg_path, svg)?;

    // 2. Convert SVG -> PNG via macOS QuickLook (`qlmanage`), fallback to solid slate if unavailable
    let png_path = render_svg_to_png(&svg_path, &work_dir);

    // 3. Synthesize narration with macOS native `say`
    let narration = format!("{title}. {tldr}. {mental_model}");
    let voice = if narration
        .chars()
        .any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c))
    {
        "Meijia"
    } else {
        "Samantha"
    };

    let say_ok = Command::new("/usr/bin/say")
        .args([
            "-v",
            voice,
            "-o",
            audio_path.to_str().unwrap_or("narration.aiff"),
            &narration,
        ])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if !say_ok {
        // Fallback to default system voice if Meijia/Samantha is not downloaded
        let fallback_ok = Command::new("/usr/bin/say")
            .args([
                "-o",
                audio_path.to_str().unwrap_or("narration.aiff"),
                &narration,
            ])
            .status()
            .context("failed to invoke macOS `say`")?
            .success();
        if !fallback_ok {
            anyhow::bail!("macOS `say` TTS failed to generate audio");
        }
    }

    // 4. Mux visual slide + audio into playable H.264/AAC .mp4
    let mut ff = Command::new("ffmpeg");
    ff.arg("-y");
    if let Some(png) = png_path {
        ff.args([
            "-loop",
            "1",
            "-i",
            png.to_str().unwrap_or("slide.png"),
            "-i",
            audio_path.to_str().unwrap_or("narration.aiff"),
            "-vf",
            "scale=1280:720:force_original_aspect_ratio=decrease,pad=1280:720:(ow-iw)/2:(oh-ih)/2:color=#0f172a",
        ]);
    } else {
        ff.args([
            "-f",
            "lavfi",
            "-i",
            "color=c=#0f172a:s=1280x720:r=24",
            "-i",
            audio_path.to_str().unwrap_or("narration.aiff"),
        ]);
    }

    let status = ff
        .args([
            "-c:v",
            "libx264",
            "-tune",
            "stillimage",
            "-c:a",
            "aac",
            "-b:a",
            "128k",
            "-pix_fmt",
            "yuv420p",
            "-shortest",
            out_mp4.to_str().unwrap_or("short.mp4"),
        ])
        .status()
        .context("failed to run ffmpeg")?;

    let _ = std::fs::remove_dir_all(&work_dir);

    if !status.success() {
        anyhow::bail!("ffmpeg failed while rendering {}", out_mp4.display());
    }

    Ok(out_mp4)
}

fn render_svg_to_png(svg_path: &Path, work_dir: &Path) -> Option<PathBuf> {
    let status = Command::new("/usr/bin/qlmanage")
        .args([
            "-t",
            "-s",
            "1280",
            "-o",
            work_dir.to_str()?,
            svg_path.to_str()?,
        ])
        .output()
        .ok()?;
    if !status.status.success() {
        return None;
    }
    let expected = work_dir.join(format!("{}.png", svg_path.file_name()?.to_string_lossy()));
    if expected.exists() {
        Some(expected)
    } else {
        None
    }
}

pub fn build_slide_svg(title: &str, domain: &str, tldr: &str, mental_model: &str) -> String {
    let esc = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    };
    let tldr_lines = wrap_text(tldr, 46, 3);
    let model_lines = wrap_text(mental_model, 48, 3);

    let mut tldr_tspans = String::new();
    for (i, line) in tldr_lines.iter().enumerate() {
        tldr_tspans.push_str(&format!(
            r##"<text x="80" y="{}" fill="#e2e8f0" font-size="28" font-family="PingFang TC, -apple-system, sans-serif">{}</text>"##,
            290 + i * 42,
            esc(line)
        ));
    }

    let mut model_tspans = String::new();
    for (i, line) in model_lines.iter().enumerate() {
        model_tspans.push_str(&format!(
            r##"<text x="80" y="{}" fill="#94a3b8" font-size="24" font-family="PingFang TC, -apple-system, sans-serif">{}</text>"##,
            490 + i * 38,
            esc(line)
        ));
    }

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="720" viewBox="0 0 1280 720">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#0f172a"/>
      <stop offset="100%" stop-color="#1e1b4b"/>
    </linearGradient>
  </defs>
  <rect width="1280" height="720" fill="url(#bg)"/>
  <rect x="48" y="48" width="1184" height="624" rx="24" fill="#111827" fill-opacity="0.72" stroke="#38bdf8" stroke-opacity="0.35" stroke-width="2"/>
  <rect x="80" y="84" width="240" height="38" rx="19" fill="#0284c7" fill-opacity="0.28"/>
  <text x="104" y="109" fill="#38bdf8" font-size="18" font-weight="600" font-family="-apple-system, sans-serif">LEARNFORGE · {}</text>
  <text x="80" y="186" fill="#f8fafc" font-size="44" font-weight="700" font-family="PingFang TC, -apple-system, sans-serif">{}</text>
  <text x="80" y="246" fill="#38bdf8" font-size="20" font-weight="600" font-family="-apple-system, sans-serif">TL;DR</text>
  {}
  <text x="80" y="446" fill="#a78bfa" font-size="20" font-weight="600" font-family="-apple-system, sans-serif">MENTAL MODEL</text>
  {}
</svg>"##,
        esc(&domain.to_uppercase()),
        esc(&title.chars().take(42).collect::<String>()),
        tldr_tspans,
        model_tspans
    )
}

fn wrap_text(text: &str, max_chars: usize, max_lines: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        cur.push(ch);
        if cur.chars().count() >= max_chars {
            lines.push(std::mem::take(&mut cur));
            if lines.len() >= max_lines {
                break;
            }
        }
    }
    if !cur.is_empty() && lines.len() < max_lines {
        lines.push(cur);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_youtube_deep_link_without_downloading() {
        let cfg = MediaConfig {
            enable_clip_download: false,
            clip_duration_secs: 75,
        };
        let res = prepare_highlight_clip(
            "https://www.youtube.com/watch?v=abc123",
            "test-slug",
            Some(95),
            Path::new("/tmp"),
            &cfg,
            false,
        )
        .unwrap();

        assert_eq!(
            res.deep_link.as_deref(),
            Some("https://www.youtube.com/watch?v=abc123&t=95s")
        );
        assert!(res.local_clip_rel_path.is_none());
    }

    #[test]
    fn builds_valid_slide_svg() {
        let svg = build_slide_svg(
            "Outbox Pattern",
            "system_design",
            "Prevent dual writes.",
            "Single ACID commit.",
        );
        assert!(svg.contains("<svg"));
        assert!(svg.contains("Outbox Pattern"));
        assert!(svg.contains("SYSTEM_DESIGN"));
    }
}
