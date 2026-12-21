use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Algorithm, Argon2, Params, Version,
};
use rand::RngCore;
use sha2::{Digest, Sha256};
use tokio::sync::Semaphore;

use crate::errors::AppError;

pub const SESSION_COOKIE_NAME: &str = "sdn2_sid";

/// Hash password menggunakan Argon2id sesuai standar minimum OWASP (19 MiB, t=2, p=1)
/// Dijalankan di blocking pool dengan semaphore konkurensi agar tidak memicu OOM di HG680P.
pub async fn hash_password(
    password: String,
    sem: &Semaphore,
) -> Result<String, AppError> {
    let _permit = sem
        .acquire()
        .await
        .map_err(|_| AppError::Internal("Semaphore tertutup".into()))?;
    tokio::task::spawn_blocking(move || {
        let params = Params::new(19456, 2, 1, None)
            .map_err(|e| AppError::Internal(format!("Param Argon2 invalid: {e}")))?;
        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        let salt = SaltString::generate(&mut OsRng);
        argon2
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| AppError::Internal(format!("Gagal hash password: {e}")))
    })
    .await
    .map_err(|e| AppError::Internal(format!("Task hash gagal: {e}")))?
}

pub async fn verify_password(
    password: String,
    password_hash: String,
    sem: &Semaphore,
) -> Result<bool, AppError> {
    let _permit = sem
        .acquire()
        .await
        .map_err(|_| AppError::Internal("Semaphore tertutup".into()))?;
    tokio::task::spawn_blocking(move || {
        let parsed = PasswordHash::new(&password_hash)
            .map_err(|e| AppError::Internal(format!("Format hash tidak valid: {e}")))?;
        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok())
    })
    .await
    .map_err(|e| AppError::Internal(format!("Task verifikasi gagal: {e}")))?
}

pub fn generate_random_hex_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

/// Sanitasi HTML rich text dengan whitelist ketat memakai Ammonia
pub fn sanitize_html(dirty: &str) -> String {
    let mut builder = ammonia::Builder::default();
    builder.add_tags(&["figure", "figcaption", "iframe"]);
    builder.add_tag_attributes("iframe", &["src", "title", "allowfullscreen", "loading"]);
    builder.add_generic_attributes(&["class"]);
    builder.clean(dirty).to_string()
}

/// Membuat slug URL bersih dan konsisten
pub fn slugify(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_dash = false;
    for ch in input.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "konten".to_string()
    } else {
        trimmed
    }
}

/// Validasi magic bytes gambar (WebP, JPEG, PNG)
pub fn detect_image_kind(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("jpg");
    }
    if bytes.len() >= 8 && &bytes[0..8] == b"\x89PNG\r\n\x1a\n" {
        return Some("png");
    }
    None
}

/// Validasi magic bytes dokumen (PDF)
pub fn is_valid_pdf(bytes: &[u8]) -> bool {
    bytes.len() >= 5 && &bytes[0..5] == b"%PDF-"
}

/// Menghapus chunk EXIF & XMP dari container RIFF WebP secara langsung tanpa re-encode piksel
/// (Sangat cepat & hemat CPU Cortex-A53 HG680P sekaligus menjaga privasi lokasi GPS foto sekolah)
pub fn strip_webp_metadata(input: &[u8]) -> Vec<u8> {
    if input.len() < 12 || &input[0..4] != b"RIFF" || &input[8..12] != b"WEBP" {
        return input.to_vec();
    }
    let mut out = Vec::with_capacity(input.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&[0u8; 4]); // placeholder ukuran RIFF
    out.extend_from_slice(b"WEBP");

    let mut pos = 12usize;
    let mut vp8x_pos: Option<usize> = None;

    while pos + 8 <= input.len() {
        let fourcc = &input[pos..pos + 4];
        let size = u32::from_le_bytes([
            input[pos + 4],
            input[pos + 5],
            input[pos + 6],
            input[pos + 7],
        ]) as usize;
        let padded = size + (size % 2);
        let end = pos + 8 + padded;
        if end > input.len() {
            // Struktur tak standar, kembalikan input asli agar tidak merusak gambar
            return input.to_vec();
        }
        if fourcc != b"EXIF" && fourcc != b"XMP " {
            if fourcc == b"VP8X" {
                vp8x_pos = Some(out.len());
            }
            out.extend_from_slice(&input[pos..end]);
        }
        pos = end;
    }

    // Jika ada chunk VP8X, matikan bit flag EXIF (0x08) & XMP (0x04)
    if let Some(vp) = vp8x_pos {
        if vp + 9 < out.len() {
            out[vp + 8] &= !(0x08 | 0x04);
        }
    }

    let riff_size = (out.len().saturating_sub(8)) as u32;
    out[4..8].copy_from_slice(&riff_size.to_le_bytes());
    out
}

/// Menghapus segmen APP1 (EXIF/XMP) pada JPEG tanpa re-encode piksel
pub fn strip_jpeg_exif(input: &[u8]) -> Vec<u8> {
    if input.len() < 4 || input[0] != 0xFF || input[1] != 0xD8 {
        return input.to_vec();
    }
    let mut out = Vec::with_capacity(input.len());
    out.extend_from_slice(&input[0..2]);
    let mut i = 2usize;
    while i + 3 < input.len() {
        if input[i] != 0xFF {
            out.extend_from_slice(&input[i..]);
            break;
        }
        while i + 1 < input.len() && input[i + 1] == 0xFF {
            i += 1;
        }
        if i + 1 >= input.len() {
            break;
        }
        let marker = input[i + 1];
        if marker == 0x01 || (0xD0..=0xD8).contains(&marker) {
            out.extend_from_slice(&input[i..i + 2]);
            i += 2;
            continue;
        }
        // SOS (Start of Scan) — salin sisa stream gambar utuh
        if marker == 0xDA {
            out.extend_from_slice(&input[i..]);
            break;
        }
        if marker == 0xD9 {
            out.extend_from_slice(&input[i..i + 2]);
            break;
        }
        let seg_len = u16::from_be_bytes([input[i + 2], input[i + 3]]) as usize;
        let next = i + 2 + seg_len;
        if seg_len < 2 || next > input.len() {
            return input.to_vec();
        }
        // Buang segmen APP1 (0xE1: EXIF/XMP) dan COM (0xFE: komentar)
        if marker != 0xE1 && marker != 0xFE {
            out.extend_from_slice(&input[i..next]);
        }
        i = next;
    }
    out
}


fn escape_html_text(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn format_inline_markup(escaped: &str) -> String {
    // Convert **bold** and *italic* cleanly without regex dependency
    let mut out = String::with_capacity(escaped.len() + 16);
    let chars: Vec<char> = escaped.chars().collect();
    let len = chars.len();
    let mut i = 0;
    let mut in_bold = false;
    let mut in_italic = false;

    while i < len {
        if i + 1 < len && chars[i] == '*' && chars[i + 1] == '*' {
            if in_bold {
                out.push_str("</strong>");
                in_bold = false;
            } else {
                out.push_str("<strong>");
                in_bold = true;
            }
            i += 2;
        } else if chars[i] == '*' {
            if in_italic {
                out.push_str("</em>");
                in_italic = false;
            } else {
                out.push_str("<em>");
                in_italic = true;
            }
            i += 1;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    if in_italic {
        out.push_str("</em>");
    }
    if in_bold {
        out.push_str("</strong>");
    }
    out
}

/// Mengubah teks biasa yang diketik guru (paragraf, ## subjudul, - daftar poin, 1. daftar nomor,
/// **tebal**, *miring*) menjadi HTML bersih yang disanitasi Ammonia.
/// Jika input sudah berupa HTML valid (mis. data lama), langsung disanitasi dengan aman.
pub fn prepare_rich_html(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    let lower = trimmed.to_lowercase();
    let looks_like_html = [
        "<p>", "<p ", "<ul>", "<ol>", "<li>", "<h2>", "<h3>", "<h4>", "<div", "<br", "<table",
    ]
    .iter()
    .any(|tag| lower.contains(tag));

    if looks_like_html {
        return sanitize_html(trimmed);
    }

    let normalized = trimmed.replace("\r\n", "\n").replace('\r', "\n");
    let mut html = String::with_capacity(normalized.len() + 64);
    let mut in_ul = false;
    let mut in_ol = false;
    let mut para_lines: Vec<String> = Vec::new();

    let flush_para = |buf: &mut Vec<String>, out: &mut String| {
        if !buf.is_empty() {
            out.push_str("<p>");
            out.push_str(&buf.join("<br>"));
            out.push_str("</p>");
            buf.clear();
        }
    };
    let close_lists = |ul: &mut bool, ol: &mut bool, out: &mut String| {
        if *ul {
            out.push_str("</ul>");
            *ul = false;
        }
        if *ol {
            out.push_str("</ol>");
            *ol = false;
        }
    };

    for line in normalized.lines() {
        let l = line.trim();
        if l.is_empty() {
            flush_para(&mut para_lines, &mut html);
            close_lists(&mut in_ul, &mut in_ol, &mut html);
            continue;
        }

        if let Some(rest) = l.strip_prefix("### ").or_else(|| l.strip_prefix("## ")) {
            flush_para(&mut para_lines, &mut html);
            close_lists(&mut in_ul, &mut in_ol, &mut html);
            html.push_str("<h3>");
            html.push_str(&format_inline_markup(&escape_html_text(rest.trim())));
            html.push_str("</h3>");
            continue;
        }

        if let Some(rest) = l.strip_prefix("- ").or_else(|| l.strip_prefix("• ")) {
            flush_para(&mut para_lines, &mut html);
            if in_ol {
                html.push_str("</ol>");
                in_ol = false;
            }
            if !in_ul {
                html.push_str("<ul>");
                in_ul = true;
            }
            html.push_str("<li>");
            html.push_str(&format_inline_markup(&escape_html_text(rest.trim())));
            html.push_str("</li>");
            continue;
        }

        // Numbered list: e.g. "1. Item" or "2. Item"
        let mut num_rest: Option<&str> = None;
        if let Some(dot_pos) = l.find(". ") {
            if dot_pos > 0 && dot_pos <= 3 && l[..dot_pos].chars().all(|c| c.is_ascii_digit()) {
                num_rest = Some(l[dot_pos + 2..].trim());
            }
        }
        if let Some(rest) = num_rest {
            flush_para(&mut para_lines, &mut html);
            if in_ul {
                html.push_str("</ul>");
                in_ul = false;
            }
            if !in_ol {
                html.push_str("<ol>");
                in_ol = true;
            }
            html.push_str("<li>");
            html.push_str(&format_inline_markup(&escape_html_text(rest)));
            html.push_str("</li>");
            continue;
        }

        close_lists(&mut in_ul, &mut in_ol, &mut html);
        para_lines.push(format_inline_markup(&escape_html_text(l)));
    }

    flush_para(&mut para_lines, &mut html);
    close_lists(&mut in_ul, &mut in_ol, &mut html);

    sanitize_html(&html)
}

/// Mengubah HTML tersimpan menjadi teks rapi ramah guru saat dibuka kembali di formulir edit
pub fn html_to_plain_editor(html: &str) -> String {
    let trimmed = html.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let mut s = trimmed
        .replace("\r\n", "\n")
        .replace("<strong>", "**")
        .replace("</strong>", "**")
        .replace("<b>", "**")
        .replace("</b>", "**")
        .replace("<em>", "*")
        .replace("</em>", "*")
        .replace("<i>", "*")
        .replace("</i>", "*")
        .replace("<h2>", "\n## ")
        .replace("</h2>", "\n\n")
        .replace("<h3>", "\n## ")
        .replace("</h3>", "\n\n")
        .replace("<h4>", "\n## ")
        .replace("</h4>", "\n\n")
        .replace("<li>", "- ")
        .replace("</li>", "\n")
        .replace("<ul>", "\n")
        .replace("</ul>", "\n")
        .replace("<ol>", "\n")
        .replace("</ol>", "\n")
        .replace("<br/>", "\n")
        .replace("<br />", "\n")
        .replace("<br>", "\n")
        .replace("</p>", "\n\n")
        .replace("<p>", "");

    // Strip any remaining HTML tags safely
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    s = out
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&nbsp;", " ")
        .replace("&#39;", "'");

    // Normalize excessive blank lines
    let mut lines: Vec<&str> = Vec::new();
    let mut prev_blank = false;
    for line in s.lines() {
        let l = line.trim();
        if l.is_empty() {
            if !prev_blank && !lines.is_empty() {
                lines.push("");
                prev_blank = true;
            }
        } else {
            lines.push(l);
            prev_blank = false;
        }
    }
    lines.join("\n").trim().to_string()
}
