use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct AuthUser {
    pub id: Uuid,
    pub full_name: String,
    pub email: String,
    pub role_code: String,
    pub csrf_token: String,
}

impl AuthUser {
    pub fn is_super_admin(&self) -> bool {
        self.role_code == "super_admin"
    }
    pub fn can_manage_settings(&self) -> bool {
        matches!(self.role_code.as_str(), "super_admin" | "operator")
    }
    pub fn initials(&self) -> String {
        let mut out = String::new();
        for part in self.full_name.split_whitespace().take(2) {
            if let Some(ch) = part.chars().next() {
                out.push(ch.to_ascii_uppercase());
            }
        }
        if out.is_empty() {
            "AD".to_string()
        } else {
            out
        }
    }
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct SchoolProfile {
    pub school_name: String,
    pub npsn: String,
    pub accreditation: String,
    pub tagline: String,
    pub hero_title: String,
    pub hero_subtitle: String,
    pub hero_image_url: String,
    pub principal_name: String,
    pub principal_photo_url: String,
    pub principal_message: String,
    pub history_html: String,
    pub vision: String,
    pub mission_html: String,
    pub goals_html: String,
    pub org_structure_url: String,
    pub students_count: i32,
    pub teachers_count: i32,
    pub classes_count: i32,
    pub extracurriculars_count: i32,
    pub address: String,
    pub phone: String,
    pub whatsapp: String,
    pub email: String,
    pub maps_embed_url: String,
}

impl SchoolProfile {
    pub fn hero_img(&self) -> &str {
        let s = self.hero_image_url.trim();
        if s.is_empty() || s.starts_with("/static/img/vectors/") {
            "/static/img/illustrations/hero-school.webp"
        } else {
            s
        }
    }
    pub fn principal_img(&self) -> &str {
        let s = self.principal_photo_url.trim();
        if s.is_empty() || s.starts_with("/static/img/vectors/") {
            "/static/img/illustrations/principal-avatar.webp"
        } else {
            s
        }
    }
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct Teacher {
    pub id: Uuid,
    pub full_name: String,
    pub position: String,
    pub subject_or_duty: String,
    pub bio_short: String,
    pub photo_url: String,
    pub sort_order: i32,
    pub is_published: bool,
}

impl Teacher {
    pub fn avatar(&self) -> &str {
        let s = self.photo_url.trim();
        if s.is_empty() || s.starts_with("/static/img/vectors/") {
            "/static/img/illustrations/principal-avatar.webp"
        } else {
            s
        }
    }
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct Facility {
    pub id: Uuid,
    pub name: String,
    pub category: String,
    pub description: String,
    pub condition_label: String,
    pub photo_url: String,
    pub sort_order: i32,
}

impl Facility {
    pub fn img(&self) -> &str {
        let s = self.photo_url.trim();
        if s.is_empty() || s.starts_with("/static/img/vectors/") {
            "/static/img/illustrations/facility-school.webp"
        } else {
            s
        }
    }
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct PageItem {
    pub id: Uuid,
    pub slug: String,
    pub title: String,
    pub subtitle: String,
    pub content_html: String,
    pub meta_title: String,
    pub meta_description: String,
    pub status: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct Program {
    pub id: Uuid,
    pub title: String,
    pub category: String,
    pub summary: String,
    pub schedule_info: String,
    pub sort_order: i32,
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct Extracurricular {
    pub id: Uuid,
    pub name: String,
    pub coach_name: String,
    pub schedule_text: String,
    pub description: String,
    pub photo_url: String,
}

impl Extracurricular {
    pub fn img(&self) -> &str {
        let s = self.photo_url.trim();
        if s.is_empty() || s.starts_with("/static/img/vectors/") {
            "/static/img/illustrations/classroom-activity.webp"
        } else {
            s
        }
    }
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct AcademicCalendar {
    pub id: Uuid,
    pub academic_year: String,
    pub semester: String,
    pub title: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub notes: String,
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct NewsCategory {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct NewsItem {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub content_html: String,
    pub category_id: Option<Uuid>,
    pub category_name: Option<String>,
    pub cover_url: String,
    pub og_image_url: String,
    pub seo_title: String,
    pub seo_description: String,
    pub status: String,
    pub is_featured: bool,
    pub published_at: Option<DateTime<Utc>>,
    pub author_name: String,
    pub created_at: DateTime<Utc>,
}

impl NewsItem {
    pub fn cover(&self) -> &str {
        let s = self.cover_url.trim();
        if s.is_empty() || s.starts_with("/static/img/vectors/") {
            "/static/img/illustrations/news-reporter.webp"
        } else {
            s
        }
    }
    pub fn is_vector_cover(&self) -> bool {
        self.cover().starts_with("/static/img/illustrations/")
    }
    pub fn og_image(&self) -> &str {
        let og = self.og_image_url.trim();
        let og_low = og.to_ascii_lowercase();
        if !og.is_empty() && !og_low.ends_with(".webp") && !og_low.ends_with(".svg") {
            return og;
        }
        let cov = self.cover_url.trim();
        let cov_low = cov.to_ascii_lowercase();
        if (cov_low.ends_with(".jpg") || cov_low.ends_with(".jpeg") || cov_low.ends_with(".png"))
            && (cov.starts_with("/media/") || cov.starts_with("http://") || cov.starts_with("https://"))
        {
            return cov;
        }
        "/static/img/og/berita.jpg?v=27"
    }
    pub fn og_image_abs(&self, base_url: &str) -> String {
        resolve_abs_url(base_url, self.og_image())
    }
    pub fn og_image_mime(&self) -> &'static str {
        if self.og_image().to_ascii_lowercase().contains(".png") {
            "image/png"
        } else {
            "image/jpeg"
        }
    }
    pub fn has_category(&self, id: impl std::borrow::Borrow<Uuid>) -> bool {
        self.category_id.as_ref() == Some(id.borrow())
    }
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct NewsRevision {
    pub id: Uuid,
    pub title: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct Announcement {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub content_html: String,
    pub priority: String,
    pub is_pinned: bool,
    pub status: String,
    pub published_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct EventItem {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub location: String,
    pub category: String,
    pub start_at: DateTime<Utc>,
    pub end_at: DateTime<Utc>,
    pub status: String,
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct Gallery {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub category: String,
    pub description: String,
    pub cover_url: String,
    pub og_image_url: String,
    pub video_embed_url: String,
    pub status: String,
    pub published_at: DateTime<Utc>,
}

impl Gallery {
    pub fn og_image(&self) -> &str {
        let og = self.og_image_url.trim();
        let og_low = og.to_ascii_lowercase();
        if !og.is_empty() && !og_low.ends_with(".webp") && !og_low.ends_with(".svg") {
            return og;
        }
        let cov = self.cover_url.trim();
        let cov_low = cov.to_ascii_lowercase();
        if (cov_low.ends_with(".jpg") || cov_low.ends_with(".jpeg") || cov_low.ends_with(".png"))
            && (cov.starts_with("/media/") || cov.starts_with("http://") || cov.starts_with("https://"))
        {
            return cov;
        }
        "/static/img/og/galeri.jpg?v=27"
    }
    pub fn og_image_abs(&self, base_url: &str) -> String {
        resolve_abs_url(base_url, self.og_image())
    }
    pub fn og_image_mime(&self) -> &'static str {
        if self.og_image().to_ascii_lowercase().contains(".png") {
            "image/png"
        } else {
            "image/jpeg"
        }
    }
    pub fn cover(&self) -> &str {
        let s = self.cover_url.trim();
        if s.is_empty() || s.starts_with("/static/img/vectors/") {
            "/static/img/illustrations/gallery-camera.webp"
        } else {
            s
        }
    }
    pub fn is_vector_cover(&self) -> bool {
        self.cover().starts_with("/static/img/illustrations/")
    }
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct GalleryImage {
    pub id: Uuid,
    pub gallery_id: Uuid,
    pub image_url: String,
    pub thumb_url: String,
    pub caption: String,
    pub alt_text: String,
    pub consent_status: String,
    pub consent_reference: String,
    pub is_published: bool,
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct Achievement {
    pub id: Uuid,
    pub title: String,
    pub recipient_label: String,
    pub category: String,
    pub competition_name: String,
    pub level: String,
    pub year: i32,
    pub result_rank: String,
    pub photo_url: String,
    pub og_image_url: String,
    pub consent_status: String,
    pub consent_reference: String,
    pub status: String,
}

impl Achievement {
    pub fn img(&self) -> &str {
        let s = self.photo_url.trim();
        if s.is_empty() || s.starts_with("/static/img/vectors/") {
            "/static/img/illustrations/achievement-trophy.webp"
        } else {
            s
        }
    }
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct StudentWork {
    pub id: Uuid,
    pub title: String,
    pub category: String,
    pub student_attribution: String,
    pub class_label: String,
    pub description: String,
    pub media_url: String,
    pub og_image_url: String,
    pub consent_status: String,
    pub consent_reference: String,
    pub status: String,
}

impl StudentWork {
    pub fn img(&self) -> &str {
        let s = self.media_url.trim();
        if s.is_empty() || s.starts_with("/static/img/vectors/") {
            "/static/img/illustrations/student-art.webp"
        } else {
            s
        }
    }
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct DocumentItem {
    pub id: Uuid,
    pub title: String,
    pub category: String,
    pub description: String,
    pub doc_year: i32,
    pub file_ext: String,
    pub file_size_bytes: i64,
    pub storage_rel_path: String,
    pub download_count: i64,
    pub status: String,
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct ContactMessage {
    pub id: Uuid,
    pub sender_name: String,
    pub sender_contact: String,
    pub subject: String,
    pub message: String,
    pub moderation_status: String,
    pub admin_reply: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct UserRow {
    pub id: Uuid,
    pub full_name: String,
    pub email: String,
    pub role_code: String,
    pub is_active: bool,
    pub last_login_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct AuditLogRow {
    pub id: Uuid,
    pub actor_label: String,
    pub action: String,
    pub entity_type: String,
    pub summary: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SiteMeta {
    // Identitas Lembaga (sinkron dari school_profile)
    pub school_name: String,
    pub school_address: String,
    // White-Label Brand & Logo
    pub brand_name: String,
    pub brand_tagline: String,
    pub brand_logo_url: String,
    pub school_logo_url: String,
    pub favicon_url: String,
    pub footer_copyright: String,
    pub footer_note: String,
    // Navigasi & Hero CTA
    pub nav_cta_label: String,
    pub nav_cta_url: String,
    pub hero_cta1_label: String,
    pub hero_cta1_url: String,
    pub hero_cta2_label: String,
    pub hero_cta2_url: String,
    pub hero_cta3_label: String,
    pub hero_cta3_url: String,
    pub hero_badge_right_sub: String,
    // Penanda, Sub Judul & Keterangan Bagian Beranda
    pub sec_search_tag: String,
    pub sec_search_title: String,
    pub sec_search_sub: String,
    pub sec_stats_tag: String,
    pub sec_stats_title: String,
    pub sec_stats_sub: String,
    pub sec_info_tag: String,
    pub sec_info_title: String,
    pub sec_info_sub: String,
    pub sec_principal_tag: String,
    pub sec_principal_title: String,
    pub sec_principal_sub: String,
    pub sec_news_tag: String,
    pub sec_news_title: String,
    pub sec_news_sub: String,
    pub sec_prog_tag: String,
    pub sec_prog_title: String,
    pub sec_prog_sub: String,
    pub sec_ach_tag: String,
    pub sec_ach_title: String,
    pub sec_ach_sub: String,
    pub sec_gtk_tag: String,
    pub sec_gtk_title: String,
    pub sec_gtk_sub: String,
    // FAQ Dinamis (3 pasang)
    pub faq_tag: String,
    pub faq_title: String,
    pub faq_sub: String,
    pub faq1_q: String,
    pub faq1_a: String,
    pub faq2_q: String,
    pub faq2_a: String,
    pub faq3_q: String,
    pub faq3_a: String,
    // CTA Banner Bawah
    pub cta_tag: String,
    pub cta_title: String,
    pub cta_desc: String,
    pub cta_btn1_label: String,
    pub cta_btn1_url: String,
    // SEO & Ekosistem
    pub site_meta_title: String,
    pub site_meta_description: String,
    pub simba_url: String,
    pub simba_label: String,
    pub tryout_url: String,
    pub tryout_label: String,
    pub social_youtube: String,
    pub social_instagram: String,
    pub last_backup_at: String,
    pub base_url: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SearchQuery {
    pub q: Option<String>,
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct SearchResultRow {
    pub kind: String,
    pub title: String,
    pub snippet: String,
    pub url: String,
}


#[derive(Clone, Debug, FromRow, Serialize)]
pub struct SchoolService {
    pub id: Uuid,
    pub title: String,
    pub category: String,
    pub description: String,
    pub url: String,
    pub button_label: String,
    pub badge_tone: String,
    pub is_external: bool,
    pub sort_order: i32,
    pub is_published: bool,
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct NewsComment {
    pub id: Uuid,
    pub news_id: Uuid,
    pub author_name: String,
    pub author_role: String,
    pub comment_text: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct NewsCommentAdminRow {
    pub id: Uuid,
    pub news_id: Uuid,
    pub news_title: String,
    pub news_slug: String,
    pub author_name: String,
    pub author_role: String,
    pub comment_text: String,
    pub moderation_status: String,
    pub created_at: DateTime<Utc>,
}


#[derive(Clone, Debug, Serialize)]
pub struct AdminStatItem {
    pub label: String,
    pub value: String,
    pub sub: String,
    pub tone: &'static str,
    pub icon: &'static str,
    pub target_card: &'static str,
    pub filter_val: &'static str,
}

impl AdminStatItem {
    pub fn static_card(
        label: impl Into<String>,
        value: impl Into<String>,
        sub: impl Into<String>,
        tone: &'static str,
        icon: &'static str,
    ) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            sub: sub.into(),
            tone,
            icon,
            target_card: "",
            filter_val: "",
        }
    }

    pub fn filter_card(
        label: impl Into<String>,
        value: impl Into<String>,
        sub: impl Into<String>,
        tone: &'static str,
        icon: &'static str,
        target_card: &'static str,
        filter_val: &'static str,
    ) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            sub: sub.into(),
            tone,
            icon,
            target_card,
            filter_val,
        }
    }
}


pub fn resolve_abs_url(base_url: &str, path: &str) -> String {
    let p = path.trim();
    if p.starts_with("http://") || p.starts_with("https://") {
        return p.to_string();
    }
    let b = base_url.trim().trim_end_matches('/');
    if p.starts_with('/') {
        format!("{b}{p}")
    } else {
        format!("{b}/{p}")
    }
}
