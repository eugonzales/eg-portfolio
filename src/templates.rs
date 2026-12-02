use askama::Template;
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};

use crate::data::{
    Certification, NavConfig, ProjectCard, ProjectDetail, Stat, TechCategory, TechMarqueeRow,
    TimelineEntry,
};

/// Wraps an Askama [`Template`] so Axum handlers can return it directly as an HTTP response.
pub struct HtmlTemplate<T>(pub T);

impl<T> IntoResponse for HtmlTemplate<T>
where
    T: Template,
{
    fn into_response(self) -> Response {
        match self.0.render() {
            Ok(html) => Html(html).into_response(),
            Err(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to render template: {err}"),
            )
                .into_response(),
        }
    }
}

/// Home page template rendered from `templates/index.html`.
#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexTemplate {
    pub nav: &'static NavConfig,
    pub stats: &'static [Stat],
    pub experiences: &'static [TimelineEntry],
    pub projects: &'static [ProjectCard],
    pub tech_marquee_rows: &'static [TechMarqueeRow],
    pub certifications: &'static [Certification],
    pub education: &'static TimelineEntry,
}

/// Shared slideshow detail template rendered from `templates/project_detail.html`.
#[derive(Template)]
#[template(path = "project_detail.html")]
pub struct ProjectDetailTemplate {
    pub nav: &'static NavConfig,
    pub project: &'static ProjectDetail,
}

/// Categorized tech stack page template rendered from `templates/tech_stack.html`.
#[derive(Template)]
#[template(path = "tech_stack.html")]
pub struct TechStackTemplate {
    pub nav: &'static NavConfig,
    pub categories: &'static [TechCategory],
}
