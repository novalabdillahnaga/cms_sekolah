use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use axum_extra::extract::CookieJar;
use chrono::{NaiveDate, NaiveDateTime, TimeZone, Utc};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::{
    db::write_audit,
    errors::AppError,
    middleware::{require_auth, verify_csrf},
    models::*,
    modules::load_site_meta,
    security::hash_password,
    state::AppState,
    tabular::{csv_download_response, excel_download_response, get_field, parse_csv_rows},
};

#[derive(Deserialize)]
pub struct ExportFormatQuery {
    pub format: Option<String>,
}

#[derive(Deserialize)]
pub struct BulkImportPayload {
    pub csv_text: String,
}

#[derive(Deserialize)]
pub struct BulkDeletePayload {
    pub ids: Vec<Uuid>,
}

fn verify_json_csrf(user: &AuthUser, headers: &HeaderMap) -> Result<(), AppError> {
    let csrf = headers
        .get("x-csrf-token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    verify_csrf(user, csrf)
}

fn export_by_format(
    format: Option<&str>,
    org_header: &str,
    base_name: &str,
    title: &str,
    headers: &[&str],
    rows: &[Vec<String>],
) -> Response {
    if format == Some("csv") {
        csv_download_response(&format!("{base_name}.csv"), headers, rows)
    } else {
        excel_download_response(&format!("{base_name}.xls"), org_header, title, headers, rows)
    }
}

pub async fn download_import_template(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(entity): Path<String>,
) -> Result<Response, AppError> {
    let _user = require_auth(&state.db, &jar).await?;
    let resp = match entity.as_str() {
        "gtk" => csv_download_response(
            "template-impor-gtk-kabar-sduba.csv",
            &["nama_lengkap", "jabatan", "bidang_tugas", "biodata_singkat", "urutan"],
            &[
                vec!["Budi Santoso, S.Pd.".into(), "Guru Kelas".into(), "Wali Kelas V".into(), "Membina pembelajaran aktif dan literasi kelas V.".into(), "10".into()],
                vec!["Siti Aminah, S.Pd.SD.".into(), "Guru Kelas".into(), "Wali Kelas II".into(), "Membina literasi awal dan pembiasaan karakter.".into(), "11".into()],
            ],
        ),
        "fasilitas" => csv_download_response(
            "template-impor-fasilitas-kabar-sduba.csv",
            &["nama_fasilitas", "kategori", "kondisi", "deskripsi"],
            &[
                vec!["Laboratorium Komputer Mini".into(), "Sarana Digital".into(), "Baik".into(), "Perangkat komputer untuk latihan ANBK dan literasi digital.".into()],
                vec!["UKS Ramah Anak".into(), "Penunjang".into(), "Baik".into(), "Ruang kesehatan sekolah dengan kotak P3K lengkap.".into()],
            ],
        ),
        "prestasi" => csv_download_response(
            "template-impor-prestasi-kabar-sduba.csv",
            &["judul", "peraih", "kategori", "nama_lomba", "tingkat", "tahun", "peringkat", "izin_ortu", "referensi_izin", "status"],
            &[
                vec!["Juara 1 Lomba Baca Puisi".into(), "Tim Literasi Kelas IV".into(), "Peserta Didik".into(), "FLS2N Tingkat Kecamatan".into(), "Kecamatan".into(), "2026".into(), "Juara 1".into(), "verified".into(), "Surat Izin Wali #01".into(), "published".into()],
                vec!["Guru Inovatif Pembelajaran Digital".into(), "Ahmad Fauzi, S.Pd.".into(), "Guru".into(), "Apresiasi GTK Kabupaten".into(), "Kabupaten".into(), "2026".into(), "Juara 2".into(), "not_required".into(), "".into(), "published".into()],
            ],
        ),
        "agenda" => csv_download_response(
            "template-impor-agenda-kabar-sduba.csv",
            &["judul", "kategori", "lokasi", "mulai_wib", "selesai_wib", "deskripsi"],
            &[
                vec!["Rapat Wali Murid Awal Semester".into(), "Rapat & Komite".into(), "Aula SDN 2 Baderan".into(), "2026-07-20 08:00".into(), "2026-07-20 11:00".into(), "Sosialisasi program pembelajaran dan tata tertib semester baru.".into()],
            ],
        ),
        "kalender" => csv_download_response(
            "template-impor-kalender-pendidikan.csv",
            &["tahun_ajaran", "semester", "kegiatan", "tanggal_mulai", "tanggal_selesai", "catatan"],
            &[
                vec!["2026/2027".into(), "Ganjil".into(), "Peringatan Hari Kemerdekaan RI".into(), "2026-08-17".into(), "2026-08-17".into(), "Upacara bendera dan lomba edukatif siswa".into()],
            ],
        ),
        "pengguna" => csv_download_response(
            "template-impor-pengguna-kabar-sduba.csv",
            &["nama_lengkap", "email", "role", "password"],
            &[
                vec!["Operator Sekolah".into(), "operator@sdn2baderan.my.id".into(), "operator".into(), "Sekolah2026!".into()],
                vec!["Guru Redaksi".into(), "editor@sdn2baderan.my.id".into(), "editor".into(), "Sekolah2026!".into()],
            ],
        ),
        "karya-siswa" => csv_download_response(
            "template-impor-karya-siswa.csv",
            &["judul", "kategori", "nama_siswa", "kelas", "deskripsi", "izin_ortu", "referensi_izin", "status"],
            &[
                vec!["Puisi: Pagi di Desa Baderan".into(), "Literasi".into(), "Aisyah N.".into(), "Kelas V".into(), "Puisi karya siswa tentang semangat belajar di pagi hari.".into(), "verified".into(), "Izin Wali #KS-01".into(), "published".into()],
                vec!["Poster Hemat Air".into(), "Karya Kreatif".into(), "Kelompok 2".into(), "Kelas IV".into(), "Poster ajakan menjaga kebersihan dan hemat air di sekolah.".into(), "pending".into(), "".into(), "draft".into()],
            ],
        ),
        "ekskul" => csv_download_response(
            "template-impor-ekstrakurikuler.csv",
            &["nama_ekskul", "pembina", "jadwal", "deskripsi"],
            &[
                vec!["Pramuka Siaga & Penggalang".into(), "Ahmad Fauzi, S.Pd.".into(), "Jumat, 14.00 WIB".into(), "Latihan kemandirian, baris-berbaris, dan kepanduan.".into()],
                vec!["Seni Tari Tradisional".into(), "Siti Rahmawati, S.Pd.SD.".into(), "Sabtu, 09.00 WIB".into(), "Pengembangan bakat seni tari daerah Jawa Timur.".into()],
            ],
        ),
        _ => return Err(AppError::NotFound),
    };
    Ok(resp)
}

pub async fn import_entity_bulk(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(entity): Path<String>,
    Json(payload): Json<BulkImportPayload>,
) -> Response {
    let user = match require_auth(&state.db, &jar).await {
        Ok(u) => u,
        Err(e) => return e.into_json_response(),
    };
    if let Err(e) = verify_json_csrf(&user, &headers) {
        return e.into_json_response();
    }

    let rows = parse_csv_rows(&payload.csv_text);
    if rows.is_empty() {
        return AppError::Validation("Data kosong atau format header tidak terbaca. Gunakan template resmi.".into())
            .into_json_response();
    }
    if rows.len() > 500 {
        return AppError::Validation("Maksimal 500 baris per sekali impor massal agar server STB tetap ringan.".into())
            .into_json_response();
    }

    let mut inserted: usize = 0;
    let mut skipped: usize = 0;
    let mut notes: Vec<String> = Vec::new();
    let wib = chrono::FixedOffset::east_opt(7 * 3600).unwrap();

    match entity.as_str() {
        "gtk" => {
            for (idx, r) in rows.iter().enumerate() {
                let name = get_field(r, &["nama_lengkap", "full_name", "nama"]);
                let pos = get_field(r, &["jabatan", "position"]);
                if name.is_empty() || pos.is_empty() {
                    skipped += 1;
                    notes.push(format!("Baris {}: nama_lengkap / jabatan kosong.", idx + 2));
                    continue;
                }
                let duty = get_field(r, &["bidang_tugas", "subject_or_duty", "tugas"]);
                let bio = get_field(r, &["biodata_singkat", "bio_short", "biodata"]);
                let order: i32 = get_field(r, &["urutan", "sort_order"]).parse().unwrap_or(50);
                let res = sqlx::query(
                    "INSERT INTO teachers (id, full_name, position, subject_or_duty, bio_short, photo_url, sort_order, is_published) VALUES ($1, $2, $3, $4, $5, '/static/img/illustrations/teacher-female.webp', $6, TRUE)"
                )
                .bind(Uuid::now_v7())
                .bind(name)
                .bind(pos)
                .bind(duty)
                .bind(bio)
                .bind(order)
                .execute(&state.db)
                .await;
                if res.is_ok() { inserted += 1; } else { skipped += 1; }
            }
        }
        "fasilitas" => {
            for (idx, r) in rows.iter().enumerate() {
                let name = get_field(r, &["nama_fasilitas", "name", "nama"]);
                if name.is_empty() {
                    skipped += 1;
                    notes.push(format!("Baris {}: nama_fasilitas kosong.", idx + 2));
                    continue;
                }
                let cat = { let v = get_field(r, &["kategori", "category"]); if v.is_empty() { "Ruang Belajar" } else { v } };
                let cond = { let v = get_field(r, &["kondisi", "condition_label"]); if v.is_empty() { "Baik" } else { v } };
                let desc = get_field(r, &["deskripsi", "description"]);
                let res = sqlx::query(
                    "INSERT INTO facilities (id, name, category, description, condition_label, photo_url, is_published) VALUES ($1, $2, $3, $4, $5, '/static/img/illustrations/facility-school.webp', TRUE)"
                )
                .bind(Uuid::now_v7())
                .bind(name)
                .bind(cat)
                .bind(desc)
                .bind(cond)
                .execute(&state.db)
                .await;
                if res.is_ok() { inserted += 1; } else { skipped += 1; }
            }
        }
        "prestasi" => {
            for (idx, r) in rows.iter().enumerate() {
                let title = get_field(r, &["judul", "title"]);
                let recipient = get_field(r, &["peraih", "recipient_label", "nama"]);
                let comp = get_field(r, &["nama_lomba", "competition_name", "lomba"]);
                if title.is_empty() || recipient.is_empty() || comp.is_empty() {
                    skipped += 1;
                    notes.push(format!("Baris {}: judul / peraih / nama_lomba kosong.", idx + 2));
                    continue;
                }
                let cat_raw = get_field(r, &["kategori", "category"]);
                let cat = match cat_raw { "Guru" | "Sekolah" => cat_raw, _ => "Peserta Didik" };
                let level = { let v = get_field(r, &["tingkat", "level"]); if v.is_empty() { "Kecamatan" } else { v } };
                let year: i32 = get_field(r, &["tahun", "year"]).parse().unwrap_or(2026);
                let rank = { let v = get_field(r, &["peringkat", "result_rank"]); if v.is_empty() { "Juara 1" } else { v } };
                let consent_raw = get_field(r, &["izin_ortu", "consent_status"]);
                let consent = match consent_raw {
                    "verified" | "not_required" | "pending" | "revoked" => consent_raw,
                    _ => if cat == "Peserta Didik" { "pending" } else { "not_required" },
                };
                let cref = get_field(r, &["referensi_izin", "consent_reference"]);
                let mut status = match get_field(r, &["status"]) {
                    "published" | "draft" | "archived" => get_field(r, &["status"]),
                    _ => "draft",
                };
                if cat == "Peserta Didik" && status == "published" && consent != "verified" {
                    status = "draft";
                    notes.push(format!("Baris {}: diturunkan ke Draf (UU PDP: izin orang tua belum verified).", idx + 2));
                }
                let res = sqlx::query(
                    "INSERT INTO achievements (id, title, recipient_label, category, competition_name, level, year, result_rank, photo_url, consent_status, consent_reference, status) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, '/static/img/illustrations/achievement-trophy.webp', $9, $10, $11)"
                )
                .bind(Uuid::now_v7())
                .bind(title)
                .bind(recipient)
                .bind(cat)
                .bind(comp)
                .bind(level)
                .bind(year)
                .bind(rank)
                .bind(consent)
                .bind(cref)
                .bind(status)
                .execute(&state.db)
                .await;
                if res.is_ok() { inserted += 1; } else { skipped += 1; }
            }
        }
        "agenda" => {
            let parse_dt = |s: &str| -> Option<chrono::DateTime<Utc>> {
                let normalized = s.replace('T', " ");
                NaiveDateTime::parse_from_str(&normalized, "%Y-%m-%d %H:%M")
                    .or_else(|_| NaiveDateTime::parse_from_str(&normalized, "%Y-%m-%d %H:%M:%S"))
                    .ok()
                    .and_then(|ndt| wib.from_local_datetime(&ndt).single().map(|d| d.with_timezone(&Utc)))
            };
            for (idx, r) in rows.iter().enumerate() {
                let title = get_field(r, &["judul", "title", "kegiatan"]);
                let start = parse_dt(get_field(r, &["mulai_wib", "start_at", "mulai"]));
                let end = parse_dt(get_field(r, &["selesai_wib", "end_at", "selesai"]));
                let (Some(s_dt), Some(e_dt)) = (start, end) else {
                    skipped += 1;
                    notes.push(format!("Baris {}: format tanggal YYYY-MM-DD HH:MM tidak valid.", idx + 2));
                    continue;
                };
                if title.is_empty() || s_dt >= e_dt {
                    skipped += 1;
                    continue;
                }
                let cat = { let v = get_field(r, &["kategori", "category"]); if v.is_empty() { "Kegiatan Sekolah" } else { v } };
                let loc = { let v = get_field(r, &["lokasi", "location"]); if v.is_empty() { "SDN 2 Baderan" } else { v } };
                let desc = get_field(r, &["deskripsi", "description"]);
                let res = sqlx::query(
                    "INSERT INTO events (id, title, description, location, category, start_at, end_at, status, created_by) VALUES ($1, $2, $3, $4, $5, $6, $7, 'published', $8)"
                )
                .bind(Uuid::now_v7())
                .bind(title)
                .bind(desc)
                .bind(loc)
                .bind(cat)
                .bind(s_dt)
                .bind(e_dt)
                .bind(user.id)
                .execute(&state.db)
                .await;
                if res.is_ok() { inserted += 1; } else { skipped += 1; }
            }
        }
        "kalender" => {
            for (idx, r) in rows.iter().enumerate() {
                let title = get_field(r, &["kegiatan", "title", "judul"]);
                let s_date = NaiveDate::parse_from_str(get_field(r, &["tanggal_mulai", "start_date"]), "%Y-%m-%d").ok();
                let e_date = NaiveDate::parse_from_str(get_field(r, &["tanggal_selesai", "end_date"]), "%Y-%m-%d").ok();
                let (Some(sd), Some(ed)) = (s_date, e_date) else {
                    skipped += 1;
                    notes.push(format!("Baris {}: format tanggal harus YYYY-MM-DD.", idx + 2));
                    continue;
                };
                if title.is_empty() || sd > ed {
                    skipped += 1;
                    continue;
                }
                let ay = { let v = get_field(r, &["tahun_ajaran", "academic_year"]); if v.is_empty() { "2026/2027" } else { v } };
                let sem = { let v = get_field(r, &["semester"]); if v.is_empty() { "Ganjil" } else { v } };
                let note = get_field(r, &["catatan", "notes"]);
                let res = sqlx::query(
                    "INSERT INTO academic_calendars (id, academic_year, semester, title, start_date, end_date, notes, is_published) VALUES ($1, $2, $3, $4, $5, $6, $7, TRUE)"
                )
                .bind(Uuid::now_v7())
                .bind(ay)
                .bind(sem)
                .bind(title)
                .bind(sd)
                .bind(ed)
                .bind(note)
                .execute(&state.db)
                .await;
                if res.is_ok() { inserted += 1; } else { skipped += 1; }
            }
        }
        "pengguna" => {
            if !user.is_super_admin() {
                return AppError::Forbidden.into_json_response();
            }
            for (idx, r) in rows.iter().enumerate() {
                let name = get_field(r, &["nama_lengkap", "full_name", "nama"]);
                let email = get_field(r, &["email"]).to_lowercase();
                if name.is_empty() || !email.contains('@') {
                    skipped += 1;
                    notes.push(format!("Baris {}: nama atau email tidak valid.", idx + 2));
                    continue;
                }
                let role = match get_field(r, &["role", "role_code"]) {
                    "super_admin" | "operator" | "editor" | "kontributor" => get_field(r, &["role", "role_code"]),
                    _ => "editor",
                };
                let pass = {
                    let p = get_field(r, &["password"]);
                    if p.len() >= 10 { p.to_string() } else { "Sekolah2026!".to_string() }
                };
                let Ok(hash) = hash_password(pass, &state.argon2_semaphore).await else {
                    skipped += 1;
                    continue;
                };
                let res = sqlx::query(
                    "INSERT INTO users (id, full_name, email, password_hash, role_code, is_active) VALUES ($1, $2, $3, $4, $5, TRUE) ON CONFLICT (email) DO NOTHING"
                )
                .bind(Uuid::now_v7())
                .bind(name)
                .bind(&email)
                .bind(&hash)
                .bind(role)
                .execute(&state.db)
                .await;
                if let Ok(done) = res {
                    if done.rows_affected() > 0 { inserted += 1; } else { skipped += 1; }
                } else {
                    skipped += 1;
                }
            }
        }
        "karya-siswa" => {
            for (idx, r) in rows.iter().enumerate() {
                let title = get_field(r, &["judul", "title"]);
                let student = get_field(r, &["nama_siswa", "atribusi", "student_attribution", "nama"]);
                let desc = get_field(r, &["deskripsi", "description"]);
                if title.is_empty() || student.is_empty() {
                    skipped += 1;
                    notes.push(format!("Baris {}: judul / nama_siswa kosong.", idx + 2));
                    continue;
                }
                let cat = { let v = get_field(r, &["kategori", "category"]); if v.is_empty() { "Literasi" } else { v } };
                let cls = { let v = get_field(r, &["kelas", "class_label"]); if v.is_empty() { "Umum" } else { v } };
                let consent_raw = get_field(r, &["izin_ortu", "consent_status"]);
                let consent = match consent_raw {
                    "verified" | "pending" | "revoked" => consent_raw,
                    _ => "pending",
                };
                let cref = get_field(r, &["referensi_izin", "consent_reference"]);
                let mut status = match get_field(r, &["status"]) {
                    "published" | "draft" | "archived" => get_field(r, &["status"]),
                    _ => "draft",
                };
                if status == "published" && consent != "verified" {
                    status = "draft";
                    notes.push(format!("Baris {}: masuk Draf karena izin wali belum terverifikasi.", idx + 2));
                }
                let res = sqlx::query(
                    "INSERT INTO student_works (id, title, category, student_attribution, class_label, description, media_url, consent_status, consent_reference, status) VALUES ($1, $2, $3, $4, $5, $6, '/static/img/illustrations/classroom-activity.webp', $7, $8, $9)"
                )
                .bind(Uuid::now_v7())
                .bind(title)
                .bind(cat)
                .bind(student)
                .bind(cls)
                .bind(desc)
                .bind(consent)
                .bind(cref)
                .bind(status)
                .execute(&state.db)
                .await;
                if res.is_ok() { inserted += 1; } else { skipped += 1; }
            }
        }
        "ekskul" => {
            for (idx, r) in rows.iter().enumerate() {
                let name = get_field(r, &["nama_ekskul", "name", "nama"]);
                let coach = get_field(r, &["pembina", "coach_name"]);
                if name.is_empty() {
                    skipped += 1;
                    notes.push(format!("Baris {}: nama_ekskul kosong.", idx + 2));
                    continue;
                }
                let sched = get_field(r, &["jadwal", "schedule_text"]);
                let desc = get_field(r, &["deskripsi", "description"]);
                let res = sqlx::query(
                    "INSERT INTO extracurriculars (id, name, coach_name, schedule_text, description, photo_url, is_published) VALUES ($1, $2, $3, $4, $5, '/static/img/illustrations/classroom-activity.webp', TRUE)"
                )
                .bind(Uuid::now_v7())
                .bind(name)
                .bind(if coach.is_empty() { "Guru Pembina" } else { coach })
                .bind(sched)
                .bind(desc)
                .execute(&state.db)
                .await;
                if res.is_ok() { inserted += 1; } else { skipped += 1; }
            }
        }
        _ => return AppError::NotFound.into_json_response(),
    }

    write_audit(
        &state.db,
        Some(user.id),
        &user.full_name,
        "IMPORT",
        &entity,
        "bulk",
        &format!("Impor massal {entity}: {inserted} berhasil, {skipped} dilewati"),
    )
    .await;

    (
        StatusCode::OK,
        Json(json!({
            "data": {
                "entity": entity,
                "inserted": inserted,
                "skipped": skipped,
                "notes": notes.into_iter().take(8).collect::<Vec<_>>()
            }
        })),
    )
        .into_response()
}

pub async fn export_entity_data(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(entity): Path<String>,
    Query(q): Query<ExportFormatQuery>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    let fmt = q.format.as_deref();
    let site = load_site_meta(&state).await;
    let org_header = format!("{} — {}", site.brand_name, site.school_name.to_uppercase());
    let wib = chrono::FixedOffset::east_opt(7 * 3600).unwrap();

    let resp = match entity.as_str() {
        "berita" => {
            let items: Vec<NewsItem> = sqlx::query_as(
                "SELECT n.id, n.title, n.slug, n.excerpt, n.content_html, n.category_id, c.name AS category_name, n.cover_url, n.og_image_url, n.seo_title, n.seo_description, n.status, n.is_featured, n.published_at, n.author_name, n.created_at FROM news n LEFT JOIN news_categories c ON c.id = n.category_id ORDER BY n.created_at DESC LIMIT 500"
            ).fetch_all(&state.db).await?;
            let rows: Vec<Vec<String>> = items.iter().map(|i| vec![
                i.title.clone(),
                i.category_name.clone().unwrap_or_else(|| "-".into()),
                i.status.clone(),
                i.author_name.clone(),
                i.published_at.map(|d| d.with_timezone(&wib).format("%Y-%m-%d %H:%M").to_string()).unwrap_or_else(|| "-".into()),
                format!("/berita/{}", i.slug),
            ]).collect();
            export_by_format(fmt, &org_header, "ekspor-berita-kabar-sduba", "Daftar Berita & Artikel Sekolah", &["Judul", "Kategori", "Status", "Penulis", "Tanggal Terbit (WIB)", "URL"], &rows)
        }
        "pengumuman" => {
            let items: Vec<Announcement> = sqlx::query_as(
                "SELECT id, title, slug, content_html, priority, is_pinned, status, published_at, expires_at, created_at FROM announcements ORDER BY created_at DESC LIMIT 300"
            ).fetch_all(&state.db).await?;
            let rows: Vec<Vec<String>> = items.iter().map(|a| vec![
                a.title.clone(),
                a.priority.clone(),
                if a.is_pinned { "Ya".into() } else { "Tidak".into() },
                a.status.clone(),
                a.published_at.map(|d| d.with_timezone(&wib).format("%Y-%m-%d").to_string()).unwrap_or_else(|| "-".into()),
                a.expires_at.map(|d| d.with_timezone(&wib).format("%Y-%m-%d").to_string()).unwrap_or_else(|| "-".into()),
            ]).collect();
            export_by_format(fmt, &org_header, "ekspor-pengumuman-kabar-sduba", "Daftar Pengumuman Resmi", &["Judul", "Prioritas", "Pin", "Status", "Terbit", "Berlaku s.d."], &rows)
        }
        "agenda" => {
            let items: Vec<EventItem> = sqlx::query_as(
                "SELECT id, title, description, location, category, start_at, end_at, status FROM events ORDER BY start_at DESC LIMIT 300"
            ).fetch_all(&state.db).await?;
            let rows: Vec<Vec<String>> = items.iter().map(|e| vec![
                e.title.clone(),
                e.category.clone(),
                e.location.clone(),
                e.start_at.with_timezone(&wib).format("%Y-%m-%d %H:%M").to_string(),
                e.end_at.with_timezone(&wib).format("%Y-%m-%d %H:%M").to_string(),
                e.description.clone(),
            ]).collect();
            export_by_format(fmt, &org_header, "ekspor-agenda-kabar-sduba", "Daftar Agenda Kegiatan Sekolah", &["Kegiatan", "Kategori", "Lokasi", "Mulai (WIB)", "Selesai (WIB)", "Deskripsi"], &rows)
        }
        "prestasi" => {
            let items: Vec<Achievement> = sqlx::query_as(
                "SELECT id, title, recipient_label, category, competition_name, level, year, result_rank, photo_url, og_image_url, consent_status, consent_reference, status FROM achievements ORDER BY year DESC, created_at DESC"
            ).fetch_all(&state.db).await?;
            let rows: Vec<Vec<String>> = items.iter().map(|a| vec![
                a.title.clone(),
                a.recipient_label.clone(),
                a.category.clone(),
                a.competition_name.clone(),
                a.level.clone(),
                a.year.to_string(),
                a.result_rank.clone(),
                a.consent_status.clone(),
                a.status.clone(),
            ]).collect();
            export_by_format(fmt, &org_header, "ekspor-prestasi-kabar-sduba", "Rekam Prestasi Sekolah", &["Judul Prestasi", "Peraih", "Kategori", "Nama Lomba", "Tingkat", "Tahun", "Peringkat", "Izin UU PDP", "Status"], &rows)
        }
        "karya-siswa" => {
            let items: Vec<StudentWork> = sqlx::query_as(
                "SELECT id, title, category, student_attribution, class_label, description, media_url, og_image_url, consent_status, consent_reference, status FROM student_works ORDER BY created_at DESC"
            ).fetch_all(&state.db).await?;
            let rows: Vec<Vec<String>> = items.iter().map(|w| vec![
                w.title.clone(),
                w.category.clone(),
                w.student_attribution.clone(),
                w.class_label.clone(),
                w.consent_status.clone(),
                w.status.clone(),
                w.description.clone(),
            ]).collect();
            export_by_format(fmt, &org_header, "ekspor-karya-siswa-kabar-sduba", "Rekap Karya Peserta Didik", &["Judul Karya", "Kategori", "Atribusi", "Kelas", "Izin UU PDP", "Status", "Deskripsi"], &rows)
        }
        "gtk" => {
            let items: Vec<Teacher> = sqlx::query_as(
                "SELECT id, full_name, position, subject_or_duty, bio_short, photo_url, sort_order, is_published FROM teachers ORDER BY sort_order ASC, full_name ASC"
            ).fetch_all(&state.db).await?;
            let rows: Vec<Vec<String>> = items.iter().map(|t| vec![
                t.full_name.clone(),
                t.position.clone(),
                t.subject_or_duty.clone(),
                t.bio_short.clone(),
                t.sort_order.to_string(),
            ]).collect();
            export_by_format(fmt, &org_header, "ekspor-gtk-kabar-sduba", "Direktori Guru & Tenaga Kependidikan", &["Nama Lengkap", "Jabatan", "Bidang Tugas", "Biodata Singkat", "Urutan"], &rows)
        }
        "fasilitas" => {
            let items: Vec<Facility> = sqlx::query_as(
                "SELECT id, name, category, description, condition_label, photo_url, sort_order FROM facilities ORDER BY sort_order ASC"
            ).fetch_all(&state.db).await?;
            let rows: Vec<Vec<String>> = items.iter().map(|f| vec![
                f.name.clone(),
                f.category.clone(),
                f.condition_label.clone(),
                f.description.clone(),
            ]).collect();
            export_by_format(fmt, &org_header, "ekspor-fasilitas-kabar-sduba", "Daftar Sarana & Prasarana Sekolah", &["Nama Fasilitas", "Kategori", "Kondisi", "Deskripsi"], &rows)
        }
        "kalender" => {
            let items: Vec<AcademicCalendar> = sqlx::query_as(
                "SELECT id, academic_year, semester, title, start_date, end_date, notes FROM academic_calendars ORDER BY start_date ASC"
            ).fetch_all(&state.db).await?;
            let rows: Vec<Vec<String>> = items.iter().map(|c| vec![
                c.academic_year.clone(),
                c.semester.clone(),
                c.title.clone(),
                c.start_date.to_string(),
                c.end_date.to_string(),
                c.notes.clone(),
            ]).collect();
            export_by_format(fmt, &org_header, "ekspor-kalender-pendidikan", "Kalender Pendidikan Sekolah", &["Tahun Ajaran", "Semester", "Kegiatan", "Tanggal Mulai", "Tanggal Selesai", "Catatan"], &rows)
        }
        "unduhan" => {
            let items: Vec<DocumentItem> = sqlx::query_as(
                "SELECT id, title, category, description, doc_year, file_ext, file_size_bytes, storage_rel_path, download_count, status FROM documents ORDER BY created_at DESC"
            ).fetch_all(&state.db).await?;
            let rows: Vec<Vec<String>> = items.iter().map(|d| vec![
                d.title.clone(),
                d.category.clone(),
                d.doc_year.to_string(),
                format!("{} KB", (d.file_size_bytes / 1024).max(1)),
                d.download_count.to_string(),
                d.description.clone(),
            ]).collect();
            export_by_format(fmt, &org_header, "ekspor-unduhan-kabar-sduba", "Rekap Pusat Unduhan Dokumen", &["Judul Dokumen", "Kategori", "Tahun", "Ukuran", "Total Unduhan", "Deskripsi"], &rows)
        }
        "pesan" => {
            let items: Vec<ContactMessage> = sqlx::query_as(
                "SELECT id, sender_name, sender_contact, subject, message, moderation_status, admin_reply, created_at FROM contact_messages ORDER BY created_at DESC LIMIT 300"
            ).fetch_all(&state.db).await?;
            let rows: Vec<Vec<String>> = items.iter().map(|m| vec![
                m.created_at.with_timezone(&wib).format("%Y-%m-%d %H:%M").to_string(),
                m.sender_name.clone(),
                m.sender_contact.clone(),
                m.subject.clone(),
                m.message.clone(),
                m.moderation_status.clone(),
                m.admin_reply.clone(),
            ]).collect();
            export_by_format(fmt, &org_header, "ekspor-pesan-buku-tamu", "Rekap Pesan & Buku Tamu", &["Waktu (WIB)", "Pengirim", "Kontak", "Perihal", "Pesan", "Status", "Balasan Admin"], &rows)
        }
        "pengguna" => {
            if !user.can_manage_settings() {
                return Err(AppError::Forbidden);
            }
            let items: Vec<UserRow> = sqlx::query_as(
                "SELECT id, full_name, email, role_code, is_active, last_login_at FROM users ORDER BY created_at ASC"
            ).fetch_all(&state.db).await?;
            let rows: Vec<Vec<String>> = items.iter().map(|u| vec![
                u.full_name.clone(),
                u.email.clone(),
                u.role_code.clone(),
                if u.is_active { "Aktif".into() } else { "Nonaktif".into() },
                u.last_login_at.map(|d| d.with_timezone(&wib).format("%Y-%m-%d %H:%M").to_string()).unwrap_or_else(|| "-".into()),
            ]).collect();
            export_by_format(fmt, &org_header, "ekspor-pengguna-kabar-sduba", "Daftar Akun Pengelola Portal", &["Nama Lengkap", "Email", "Role", "Status", "Login Terakhir (WIB)"], &rows)
        }
        "audit" => {
            let items: Vec<AuditLogRow> = sqlx::query_as(
                "SELECT id, actor_label, action, entity_type, summary, created_at FROM audit_logs ORDER BY created_at DESC LIMIT 500"
            ).fetch_all(&state.db).await?;
            let rows: Vec<Vec<String>> = items.iter().map(|l| vec![
                l.created_at.with_timezone(&wib).format("%Y-%m-%d %H:%M").to_string(),
                l.actor_label.clone(),
                l.action.clone(),
                l.entity_type.clone(),
                l.summary.clone(),
            ]).collect();
            export_by_format(fmt, &org_header, "ekspor-audit-kabar-sduba", "Laporan Audit Aktivitas Sistem", &["Waktu (WIB)", "Operator", "Aksi", "Modul", "Ringkasan"], &rows)
        }
        "ekskul" => {
            let items: Vec<Extracurricular> = sqlx::query_as(
                "SELECT id, name, coach_name, schedule_text, description, photo_url FROM extracurriculars ORDER BY name ASC"
            ).fetch_all(&state.db).await?;
            let rows: Vec<Vec<String>> = items.iter().map(|e| vec![
                e.name.clone(),
                e.coach_name.clone(),
                e.schedule_text.clone(),
                e.description.clone(),
            ]).collect();
            export_by_format(fmt, &org_header, "ekspor-ekstrakurikuler", "Daftar Ekstrakurikuler Sekolah", &["Nama Ekstrakurikuler", "Pembina", "Jadwal", "Deskripsi"], &rows)
        }
        _ => return Err(AppError::NotFound),
    };

    write_audit(&state.db, Some(user.id), &user.full_name, "EXPORT", &entity, fmt.unwrap_or("xls"), &format!("Mengunduh ekspor {entity}")).await;
    Ok(resp)
}

pub async fn bulk_delete_entity(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(entity): Path<String>,
    Json(payload): Json<BulkDeletePayload>,
) -> Response {
    let user = match require_auth(&state.db, &jar).await {
        Ok(u) => u,
        Err(e) => return e.into_json_response(),
    };
    if let Err(e) = verify_json_csrf(&user, &headers) {
        return e.into_json_response();
    }
    if payload.ids.is_empty() || payload.ids.len() > 200 {
        return AppError::Validation("Pilih 1 hingga 200 baris untuk dihapus massal.".into()).into_json_response();
    }

    let table_sql = match entity.as_str() {
        "berita" => "DELETE FROM news WHERE id = ANY($1)",
        "pengumuman" => "DELETE FROM announcements WHERE id = ANY($1)",
        "agenda" => "DELETE FROM events WHERE id = ANY($1)",
        "galeri" => "DELETE FROM galleries WHERE id = ANY($1)",
        "prestasi" => "DELETE FROM achievements WHERE id = ANY($1)",
        "karya-siswa" => "DELETE FROM student_works WHERE id = ANY($1)",
        "gtk" => "DELETE FROM teachers WHERE id = ANY($1)",
        "fasilitas" => "DELETE FROM facilities WHERE id = ANY($1)",
        "kalender" => "DELETE FROM academic_calendars WHERE id = ANY($1)",
        "ekskul" => "DELETE FROM extracurriculars WHERE id = ANY($1)",
        "unduhan" => "DELETE FROM documents WHERE id = ANY($1)",
        "pesan" => "DELETE FROM contact_messages WHERE id = ANY($1)",
        "layanan" => "DELETE FROM school_services WHERE id = ANY($1)",
        _ => return AppError::NotFound.into_json_response(),
    };

    match sqlx::query(table_sql).bind(&payload.ids).execute(&state.db).await {
        Ok(res) => {
            let deleted = res.rows_affected();
            write_audit(
                &state.db,
                Some(user.id),
                &user.full_name,
                "BULK_DELETE",
                &entity,
                "bulk",
                &format!("Hapus massal {deleted} baris pada {entity}"),
            )
            .await;
            (StatusCode::OK, Json(json!({ "data": { "deleted": deleted } }))).into_response()
        }
        Err(e) => AppError::Database(e).into_json_response(),
    }
}


#[derive(Deserialize)]
pub struct BulkGalleryPhotoItem {
    pub image_url: String,
    pub caption: Option<String>,
    pub alt_text: Option<String>,
}

#[derive(Deserialize)]
pub struct BulkGalleryPhotosPayload {
    pub consent_status: String,
    pub consent_reference: Option<String>,
    pub items: Vec<BulkGalleryPhotoItem>,
}

pub async fn gallery_photos_bulk_add(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(gallery_id): Path<Uuid>,
    Json(payload): Json<BulkGalleryPhotosPayload>,
) -> Response {
    let user = match require_auth(&state.db, &jar).await {
        Ok(u) => u,
        Err(e) => return e.into_json_response(),
    };
    if let Err(e) = verify_json_csrf(&user, &headers) {
        return e.into_json_response();
    }
    if payload.items.is_empty() || payload.items.len() > 40 {
        return AppError::Validation("Pilih 1 hingga 40 foto sekaligus.".into()).into_json_response();
    }

    let consent = match payload.consent_status.as_str() {
        "verified" | "not_required" | "pending" | "revoked" => payload.consent_status.as_str(),
        _ => "pending",
    };
    let is_pub = matches!(consent, "verified" | "not_required");
    let cref = payload.consent_reference.unwrap_or_default();

    let mut inserted: usize = 0;
    for item in payload.items {
        let url = item.image_url.trim();
        if url.is_empty() {
            continue;
        }
        let cap = item.caption.unwrap_or_default();
        let alt = item.alt_text.unwrap_or_else(|| "Dokumentasi kegiatan sekolah".into());
        let res = sqlx::query(
            "INSERT INTO gallery_images (id, gallery_id, image_url, thumb_url, caption, alt_text, consent_status, consent_reference, is_published) VALUES ($1, $2, $3, $3, $4, $5, $6, $7, $8)"
        )
        .bind(Uuid::now_v7())
        .bind(gallery_id)
        .bind(url)
        .bind(cap.trim())
        .bind(alt.trim())
        .bind(consent)
        .bind(cref.trim())
        .bind(is_pub)
        .execute(&state.db)
        .await;
        if res.is_ok() {
            inserted += 1;
        }
    }

    write_audit(
        &state.db,
        Some(user.id),
        &user.full_name,
        "UPLOAD",
        "gallery_image",
        &gallery_id.to_string(),
        &format!("Unggah massal {inserted} foto ke album galeri"),
    )
    .await;

    (StatusCode::OK, Json(json!({ "data": { "inserted": inserted } }))).into_response()
}
