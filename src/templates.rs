use askama::Template;
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};

use crate::models::*;

pub struct HtmlTemplate<T>(pub T);

impl<T: Template> IntoResponse for HtmlTemplate<T> {
    fn into_response(self) -> Response {
        match self.0.render() {
            Ok(html) => Html(html).into_response(),
            Err(err) => {
                tracing::error!(error = %err, "Gagal merender template Askama");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Html("<h1>500 - Gagal merender halaman</h1>".to_string()),
                )
                    .into_response()
            }
        }
    }
}

pub mod filters {
    use chrono::{DateTime, FixedOffset, Utc};

    pub fn wib_date(dt: &DateTime<Utc>) -> askama::Result<String> {
        let wib = FixedOffset::east_opt(7 * 3600).unwrap();
        Ok(dt.with_timezone(&wib).format("%d %b %Y").to_string())
    }

    pub fn wib_datetime(dt: &DateTime<Utc>) -> askama::Result<String> {
        let wib = FixedOffset::east_opt(7 * 3600).unwrap();
        Ok(dt.with_timezone(&wib).format("%d %b %Y, %H:%M WIB").to_string())
    }

    pub fn opt_wib_date(dt: &Option<DateTime<Utc>>) -> askama::Result<String> {
        match dt {
            Some(v) => wib_date(v),
            None => Ok("-".to_string()),
        }
    }

    pub fn kb_size(bytes: &i64) -> askama::Result<String> {
        let kb = (*bytes as f64) / 1024.0;
        if kb >= 1024.0 {
            Ok(format!("{:.1} MB", kb / 1024.0))
        } else {
            Ok(format!("{:.0} KB", kb.max(1.0)))
        }
    }

    pub fn wib_input(dt: &DateTime<Utc>) -> askama::Result<String> {
        let wib = FixedOffset::east_opt(7 * 3600).unwrap();
        Ok(dt.with_timezone(&wib).format("%Y-%m-%dT%H:%M").to_string())
    }

    pub fn opt_wib_input(dt: &Option<DateTime<Utc>>) -> askama::Result<String> {
        match dt {
            Some(v) => wib_input(v),
            None => Ok(String::new()),
        }
    }

    pub fn plain_edit<T: AsRef<str>>(html: T) -> askama::Result<String> {
        Ok(crate::security::html_to_plain_editor(html.as_ref()))
    }

    pub fn urlencode<T: AsRef<str>>(input: T) -> askama::Result<String> {
        let mut out = String::new();
        for b in input.as_ref().bytes() {
            match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
                _ => out.push_str(&format!("%{:02X}", b)),
            }
        }
        Ok(out)
    }
}

// ======================= PUBLIC TEMPLATES =======================

#[derive(Template)]
#[template(path = "public/home.html")]
pub struct HomeTemplate {
    pub active_nav: &'static str,
    pub page_title: String,
    pub meta_description: String,
    pub profile: SchoolProfile,
    pub site: SiteMeta,
    pub latest_news: Vec<NewsItem>,
    pub announcements: Vec<Announcement>,
    pub upcoming_events: Vec<EventItem>,
    pub achievements: Vec<Achievement>,
    pub programs: Vec<Program>,
    pub galleries: Vec<Gallery>,
    pub student_works: Vec<StudentWork>,
    pub teachers: Vec<Teacher>,
}

#[derive(Template)]
#[template(path = "public/profile.html")]
pub struct ProfileTemplate {
    pub active_nav: &'static str,
    pub page_title: String,
    pub meta_description: String,
    pub profile: SchoolProfile,
    pub site: SiteMeta,
    pub teachers: Vec<Teacher>,
    pub facilities: Vec<Facility>,
}

#[derive(Template)]
#[template(path = "public/academic.html")]
pub struct AcademicTemplate {
    pub active_nav: &'static str,
    pub page_title: String,
    pub meta_description: String,
    pub profile: SchoolProfile,
    pub site: SiteMeta,
    pub programs: Vec<Program>,
    pub extracurriculars: Vec<Extracurricular>,
    pub calendars: Vec<AcademicCalendar>,
}

#[derive(Template)]
#[template(path = "public/spmb.html")]
pub struct SpmbTemplate {
    pub active_nav: &'static str,
    pub page_title: String,
    pub meta_description: String,
    pub profile: SchoolProfile,
    pub site: SiteMeta,
    pub page: PageItem,
}

#[derive(Template)]
#[template(path = "public/news_list.html")]
pub struct NewsListTemplate {
    pub active_nav: &'static str,
    pub page_title: String,
    pub meta_description: String,
    pub profile: SchoolProfile,
    pub site: SiteMeta,
    pub items: Vec<NewsItem>,
    pub categories: Vec<NewsCategory>,
    pub selected_category: String,
    pub page: i64,
    pub total_pages: i64,
}

#[derive(Template)]
#[template(path = "public/news_detail.html")]
pub struct NewsDetailTemplate {
    pub active_nav: &'static str,
    pub page_title: String,
    pub meta_description: String,
    pub profile: SchoolProfile,
    pub site: SiteMeta,
    pub item: NewsItem,
    pub recent: Vec<NewsItem>,
    pub comments: Vec<NewsComment>,
    pub flash_success: Option<String>,
    pub flash_error: Option<String>,
}

#[derive(Template)]
#[template(path = "public/announcements.html")]
pub struct AnnouncementsTemplate {
    pub active_nav: &'static str,
    pub page_title: String,
    pub meta_description: String,
    pub profile: SchoolProfile,
    pub site: SiteMeta,
    pub active_items: Vec<Announcement>,
    pub archived_items: Vec<Announcement>,
}

#[derive(Template)]
#[template(path = "public/events.html")]
pub struct EventsTemplate {
    pub active_nav: &'static str,
    pub page_title: String,
    pub meta_description: String,
    pub profile: SchoolProfile,
    pub site: SiteMeta,
    pub upcoming: Vec<EventItem>,
    pub past: Vec<EventItem>,
}

#[derive(Template)]
#[template(path = "public/achievements.html")]
pub struct AchievementsTemplate {
    pub active_nav: &'static str,
    pub page_title: String,
    pub meta_description: String,
    pub profile: SchoolProfile,
    pub site: SiteMeta,
    pub items: Vec<Achievement>,
    pub selected_category: String,
}

#[derive(Template)]
#[template(path = "public/galleries.html")]
pub struct GalleriesTemplate {
    pub active_nav: &'static str,
    pub page_title: String,
    pub meta_description: String,
    pub profile: SchoolProfile,
    pub site: SiteMeta,
    pub items: Vec<Gallery>,
}

#[derive(Template)]
#[template(path = "public/gallery_detail.html")]
pub struct GalleryDetailTemplate {
    pub active_nav: &'static str,
    pub page_title: String,
    pub meta_description: String,
    pub profile: SchoolProfile,
    pub site: SiteMeta,
    pub gallery: Gallery,
    pub images: Vec<GalleryImage>,
}

#[derive(Template)]
#[template(path = "public/student_works.html")]
pub struct StudentWorksTemplate {
    pub active_nav: &'static str,
    pub page_title: String,
    pub meta_description: String,
    pub profile: SchoolProfile,
    pub site: SiteMeta,
    pub items: Vec<StudentWork>,
}

#[derive(Template)]
#[template(path = "public/documents.html")]
pub struct DocumentsTemplate {
    pub active_nav: &'static str,
    pub page_title: String,
    pub meta_description: String,
    pub profile: SchoolProfile,
    pub site: SiteMeta,
    pub items: Vec<DocumentItem>,
}

#[derive(Template)]
#[template(path = "public/services.html")]
pub struct ServicesTemplate {
    pub active_nav: &'static str,
    pub page_title: String,
    pub meta_description: String,
    pub profile: SchoolProfile,
    pub site: SiteMeta,
    pub docs_count: i64,
    pub services: Vec<SchoolService>,
}

#[derive(Template)]
#[template(path = "public/contact.html")]
pub struct ContactTemplate {
    pub active_nav: &'static str,
    pub page_title: String,
    pub meta_description: String,
    pub profile: SchoolProfile,
    pub site: SiteMeta,
    pub approved_messages: Vec<ContactMessage>,
    pub flash_success: Option<String>,
    pub flash_error: Option<String>,
}

#[derive(Template)]
#[template(path = "public/search.html")]
pub struct SearchTemplate {
    pub active_nav: &'static str,
    pub page_title: String,
    pub meta_description: String,
    pub profile: SchoolProfile,
    pub site: SiteMeta,
    pub query: String,
    pub results: Vec<SearchResultRow>,
}

// ======================= ADMIN TEMPLATES =======================

#[derive(Template)]
#[template(path = "admin/login.html")]
pub struct AdminLoginTemplate {
    pub site: SiteMeta,
    pub error: Option<String>,
}

#[derive(Template)]
#[template(path = "admin/dashboard.html")]
pub struct AdminDashboardTemplate {
    pub active_menu: &'static str,
    pub page_title: &'static str,
    pub user: AuthUser,
    pub site: SiteMeta,
    pub news_published: i64,
    pub news_draft: i64,
    pub pending_messages: i64,
    pub pending_comments: i64,
    pub total_downloads: i64,
    pub total_teachers: i64,
    pub total_galleries: i64,
    pub total_achievements: i64,
    pub total_works: i64,
    pub total_announcements: i64,
    pub total_events: i64,
    pub total_users: i64,
    pub publish_pct: i64,
    pub compliance_pct: i64,
    pub last_backup_at: String,
    pub recent_audits: Vec<AuditLogRow>,
    pub upcoming_events: Vec<EventItem>,
}

#[derive(Template)]
#[template(path = "admin/news_list.html")]
pub struct AdminNewsListTemplate {
    pub active_menu: &'static str,
    pub page_title: &'static str,
    pub user: AuthUser,
    pub site: SiteMeta,
    pub stats: Vec<AdminStatItem>,
    pub items: Vec<NewsItem>,
    pub categories: Vec<NewsCategory>,
}

#[derive(Template)]
#[template(path = "admin/news_form.html")]
pub struct AdminNewsFormTemplate {
    pub active_menu: &'static str,
    pub page_title: &'static str,
    pub user: AuthUser,
    pub site: SiteMeta,
    pub stats: Vec<AdminStatItem>,
    pub categories: Vec<NewsCategory>,
    pub item: Option<NewsItem>,
    pub revisions: Vec<NewsRevision>,
    pub error: Option<String>,
}

#[derive(Template)]
#[template(path = "admin/announcements.html")]
pub struct AdminAnnouncementsTemplate {
    pub active_menu: &'static str,
    pub page_title: &'static str,
    pub user: AuthUser,
    pub site: SiteMeta,
    pub stats: Vec<AdminStatItem>,
    pub items: Vec<Announcement>,
}

#[derive(Template)]
#[template(path = "admin/events.html")]
pub struct AdminEventsTemplate {
    pub active_menu: &'static str,
    pub page_title: &'static str,
    pub user: AuthUser,
    pub site: SiteMeta,
    pub stats: Vec<AdminStatItem>,
    pub items: Vec<EventItem>,
}

#[derive(Template)]
#[template(path = "admin/galleries.html")]
pub struct AdminGalleriesTemplate {
    pub active_menu: &'static str,
    pub page_title: &'static str,
    pub user: AuthUser,
    pub site: SiteMeta,
    pub stats: Vec<AdminStatItem>,
    pub items: Vec<Gallery>,
}

#[derive(Template)]
#[template(path = "admin/gallery_detail.html")]
pub struct AdminGalleryDetailTemplate {
    pub active_menu: &'static str,
    pub page_title: &'static str,
    pub user: AuthUser,
    pub site: SiteMeta,
    pub stats: Vec<AdminStatItem>,
    pub gallery: Gallery,
    pub images: Vec<GalleryImage>,
}

#[derive(Template)]
#[template(path = "admin/achievements.html")]
pub struct AdminAchievementsTemplate {
    pub active_menu: &'static str,
    pub page_title: &'static str,
    pub user: AuthUser,
    pub site: SiteMeta,
    pub stats: Vec<AdminStatItem>,
    pub items: Vec<Achievement>,
}

#[derive(Template)]
#[template(path = "admin/student_works.html")]
pub struct AdminStudentWorksTemplate {
    pub active_menu: &'static str,
    pub page_title: &'static str,
    pub user: AuthUser,
    pub site: SiteMeta,
    pub stats: Vec<AdminStatItem>,
    pub items: Vec<StudentWork>,
}

#[derive(Template)]
#[template(path = "admin/academic.html")]
pub struct AdminAcademicTemplate {
    pub active_menu: &'static str,
    pub page_title: &'static str,
    pub user: AuthUser,
    pub site: SiteMeta,
    pub stats: Vec<AdminStatItem>,
    pub programs: Vec<Program>,
    pub extracurriculars: Vec<Extracurricular>,
    pub calendars: Vec<AcademicCalendar>,
}

#[derive(Template)]
#[template(path = "admin/spmb_form.html")]
pub struct AdminSpmbTemplate {
    pub active_menu: &'static str,
    pub page_title: &'static str,
    pub user: AuthUser,
    pub site: SiteMeta,
    pub stats: Vec<AdminStatItem>,
    pub page: PageItem,
}

#[derive(Template)]
#[template(path = "admin/profile_form.html")]
pub struct AdminProfileTemplate {
    pub active_menu: &'static str,
    pub page_title: &'static str,
    pub user: AuthUser,
    pub site: SiteMeta,
    pub stats: Vec<AdminStatItem>,
    pub profile: SchoolProfile,
    pub teachers: Vec<Teacher>,
    pub facilities: Vec<Facility>,
}

#[derive(Template)]
#[template(path = "admin/documents.html")]
pub struct AdminDocumentsTemplate {
    pub active_menu: &'static str,
    pub page_title: &'static str,
    pub user: AuthUser,
    pub site: SiteMeta,
    pub stats: Vec<AdminStatItem>,
    pub items: Vec<DocumentItem>,
}

#[derive(Template)]
#[template(path = "admin/messages.html")]
pub struct AdminMessagesTemplate {
    pub active_menu: &'static str,
    pub page_title: &'static str,
    pub user: AuthUser,
    pub site: SiteMeta,
    pub stats: Vec<AdminStatItem>,
    pub items: Vec<ContactMessage>,
    pub comments: Vec<NewsCommentAdminRow>,
}

#[derive(Template)]
#[template(path = "admin/services.html")]
pub struct AdminServicesTemplate {
    pub active_menu: &'static str,
    pub page_title: &'static str,
    pub user: AuthUser,
    pub site: SiteMeta,
    pub stats: Vec<AdminStatItem>,
    pub items: Vec<SchoolService>,
}

#[derive(Template)]
#[template(path = "admin/settings.html")]
pub struct AdminSettingsTemplate {
    pub active_menu: &'static str,
    pub page_title: &'static str,
    pub user: AuthUser,
    pub site: SiteMeta,
    pub stats: Vec<AdminStatItem>,
    pub users: Vec<UserRow>,
}

#[derive(Template)]
#[template(path = "admin/audit.html")]
pub struct AdminAuditTemplate {
    pub active_menu: &'static str,
    pub page_title: &'static str,
    pub user: AuthUser,
    pub site: SiteMeta,
    pub stats: Vec<AdminStatItem>,
    pub logs: Vec<AuditLogRow>,
}
