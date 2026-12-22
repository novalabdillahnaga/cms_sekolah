pub mod tabular_ops;
pub mod admin;
pub mod api;
pub mod auth;
pub mod public;

use std::collections::HashMap;
use axum::http::HeaderMap;
use sqlx::PgPool;
use crate::{
    errors::AppError,
    middleware::resolve_public_base_url,
    models::{SchoolProfile, SiteMeta},
    state::AppState,
};

pub async fn load_profile(db: &PgPool) -> Result<SchoolProfile, AppError> {
    sqlx::query_as::<_, SchoolProfile>("SELECT * FROM school_profile WHERE id = 1")
        .fetch_one(db)
        .await
        .map_err(AppError::Database)
}

pub async fn load_profile_cached(state: &AppState) -> Result<SchoolProfile, AppError> {
    if let Some(cached) = state.get_cached_profile() {
        return Ok(cached);
    }
    let profile = load_profile(&state.db).await?;
    state.set_cached_profile(profile.clone());
    Ok(profile)
}

pub async fn load_site_meta(state: &AppState) -> SiteMeta {
    let map: HashMap<String, String> = if let Some(cached) = state.get_cached_settings() {
        cached
    } else {
        let rows: Vec<(String, String)> = sqlx::query_as("SELECT key, value FROM site_settings")
            .fetch_all(&state.db)
            .await
            .unwrap_or_default();
        let fresh: HashMap<String, String> = rows.into_iter().collect();
        state.set_cached_settings(fresh.clone());
        fresh
    };

    let (school_name, school_address): (String, String) = match load_profile_cached(state).await {
        Ok(p) => (p.school_name, p.address),
        Err(_) => (
            "SD Negeri 2 Baderan".into(),
            "Jl. Argopuro No. 50 Tlogosari, Sumbermalang".into(),
        ),
    };

    let g = |k: &str, def: &str| -> String {
        map.get(k)
            .map(|v| v.trim())
            .filter(|v| !v.is_empty())
            .map(String::from)
            .unwrap_or_else(|| def.to_string())
    };
    let g_opt = |k: &str, def: &str| -> String {
        map.get(k).cloned().unwrap_or_else(|| def.to_string())
    };

    SiteMeta {
        school_name,
        school_address,
        brand_name: g("brand_name", "KABAR SDUBA"),
        brand_tagline: g("brand_tagline", "Kanal Aktivitas, Berita, Agenda, dan Rekam Prestasi"),
        brand_logo_url: g("brand_logo_url", "/static/img/logo-kabar-sduba.webp"),
        school_logo_url: g("school_logo_url", "/static/img/logo-sekolah.png"),
        favicon_url: g("favicon_url", "/static/img/favicon-ks.png"),
        footer_copyright: g("footer_copyright", "2026"),
        footer_note: g("footer_note", "Portal Informasi Sekolah"),
        nav_cta_label: g("nav_cta_label", "SPMB"),
        nav_cta_url: g("nav_cta_url", "/spmb"),
        hero_cta1_label: g("hero_cta1_label", "Panduan SPMB"),
        hero_cta1_url: g("hero_cta1_url", "/spmb"),
        hero_cta2_label: g("hero_cta2_label", "Jelajahi Berita"),
        hero_cta2_url: g("hero_cta2_url", "/berita"),
        hero_cta3_label: g("hero_cta3_label", "Layanan Sekolah"),
        hero_cta3_url: g("hero_cta3_url", "/layanan"),
        hero_badge_right_sub: g("hero_badge_right_sub", "SPMB Tanpa Tes Calistung"),
        sec_search_tag: g("sec_search_tag", "Pencarian Cepat"),
        sec_search_title: g("sec_search_title", "Cari Informasi Sekolah"),
        sec_search_sub: g("sec_search_sub", "Temukan berita, pengumuman, agenda, panduan SPMB, atau dokumen resmi dengan satu kata kunci."),
        sec_stats_tag: g("sec_stats_tag", "Sekolah Dalam Angka"),
        sec_stats_title: g("sec_stats_title", "Statistik & Data Warga Sekolah"),
        sec_stats_sub: g("sec_stats_sub", "Gambaran ringkas jumlah peserta didik, guru dan tendik, rombongan belajar, serta ekstrakurikuler."),
        sec_info_tag: g("sec_info_tag", "Papan Informasi"),
        sec_info_title: g("sec_info_title", "Pengumuman & Agenda Terdekat"),
        sec_info_sub: g("sec_info_sub", "Informasi resmi terbaru dan jadwal kegiatan terdekat yang perlu diketahui orang tua dan siswa."),
        sec_principal_tag: g("sec_principal_tag", "Sambutan Pimpinan"),
        sec_principal_title: g("sec_principal_title", "Sambutan Kepala Sekolah"),
        sec_principal_sub: g("sec_principal_sub", "Pesan hangat serta arah visi pendidikan bagi seluruh warga sekolah dan masyarakat."),
        sec_news_tag: g("sec_news_tag", "Kabar Terkini"),
        sec_news_title: g("sec_news_title", "Berita & Aktivitas Sekolah"),
        sec_news_sub: g("sec_news_sub", "Kabar kegiatan dan dokumentasi terbaru di lingkungan sekolah."),
        sec_prog_tag: g("sec_prog_tag", "Program & Pembiasaan"),
        sec_prog_title: g("sec_prog_title", "Program Unggulan & Pembiasaan"),
        sec_prog_sub: g("sec_prog_sub", "Pembiasaan harian yang menumbuhkan karakter santun, literasi, dan semangat belajar."),
        sec_ach_tag: g("sec_ach_tag", "Rekam Prestasi & Karya"),
        sec_ach_title: g("sec_ach_title", "Prestasi & Dokumentasi"),
        sec_ach_sub: g("sec_ach_sub", "Catatan capaian peserta didik, pendidik, dan lembaga."),
        sec_gtk_tag: g("sec_gtk_tag", "Pendidik & Tendik"),
        sec_gtk_title: g("sec_gtk_title", "Guru & Tenaga Kependidikan"),
        sec_gtk_sub: g("sec_gtk_sub", "Pendidik dan tenaga kependidikan yang mendampingi tumbuh kembang peserta didik setiap hari."),
        faq_tag: g("faq_tag", "Pertanyaan Umum"),
        faq_title: g("faq_title", "Pertanyaan yang Sering Diajukan"),
        faq_sub: g("faq_sub", "Jawaban singkat atas pertanyaan yang paling sering diajukan oleh calon wali murid dan masyarakat."),
        faq1_q: g_opt("faq1_q", "Apakah pendaftaran murid baru (SPMB) ada tes calistung?"),
        faq1_a: g_opt("faq1_a", "Tidak ada. Mengacu Permendikdasmen Nomor 3 Tahun 2025, penerimaan murid baru jenjang Sekolah Dasar dilaksanakan secara objektif dan transparan tanpa tes membaca, menulis, maupun berhitung."),
        faq2_q: g_opt("faq2_q", "Apa saja jalur penerimaan pada SPMB di sekolah ini?"),
        faq2_a: g_opt("faq2_a", "Penerimaan dibuka melalui Jalur Domisili, Jalur Afirmasi (keluarga kurang mampu/disabilitas), dan Jalur Mutasi (perpindahan tugas orang tua/anak guru)."),
        faq3_q: g_opt("faq3_q", "Bagaimana cara mengakses layanan persuratan digital sekolah?"),
        faq3_a: g_opt("faq3_a", "Layanan persuratan resmi dan verifikasi QR surat sekolah terhubung langsung melalui menu Layanan Digital pada portal ini."),
        cta_tag: g("cta_tag", "Layanan Sekolah"),
        cta_title: g("cta_title", "Layanan Informasi & Persuratan"),
        cta_desc: g("cta_desc", "Akses persuratan digital, portal evaluasi, pusat unduhan, dan kontak sekolah dari satu halaman."),
        cta_btn1_label: g("cta_btn1_label", "Buka SIMBA Persuratan"),
        cta_btn1_url: g("cta_btn1_url", "https://surat.sdn2baderan.my.id"),
        site_meta_title: g("site_meta_title", "KABAR SDUBA | SD Negeri 2 Baderan"),
        site_meta_description: g("site_meta_description", "Portal resmi informasi sekolah: profil, SPMB, berita, prestasi, galeri, dan layanan digital."),
        simba_url: g("simba_url", "https://surat.sdn2baderan.my.id"),
        simba_label: g("simba_label", "SIMBA (Persuratan Digital)"),
        tryout_url: g("tryout_url", "https://tkasitubondo.my.id"),
        tryout_label: g("tryout_label", "Portal Tryout & Evaluasi"),
        social_youtube: g_opt("social_youtube", ""),
        social_instagram: g_opt("social_instagram", ""),
        last_backup_at: g("last_backup_at", "Belum dijadwalkan"),
        base_url: state.config.base_url.clone(),
    }
}

pub async fn load_site_meta_req(state: &AppState, headers: &HeaderMap) -> SiteMeta {
    let mut meta = load_site_meta(state).await;
    meta.base_url = resolve_public_base_url(&state.config.base_url, headers);
    meta
}
