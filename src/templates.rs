use askama::Template;
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};

use crate::{
    contact::ContactFormView,
    data::{
        Certification, NavConfig, ProjectCard, ProjectDetail, Stat, TechCategory, TechMarqueeRow,
        TimelineEntry,
    },
    error::AppError,
};

/// Renders an Askama [`Template`] into an HTTP response with the provided status code.
///
/// Rendering happens eagerly while borrowed template fields are still in scope,
/// producing an owned [`Html<String>`] response with no `'static` requirement.
///
/// # Errors
///
/// Returns [`AppError::TemplateRender`] if Askama fails to render the template.
pub fn render_template_with_status(
    status: StatusCode,
    template: &impl Template,
) -> Result<Response, AppError> {
    let html = template.render()?;
    Ok((status, Html(html)).into_response())
}

/// Renders an Askama [`Template`] with `200 OK`.
///
/// # Errors
///
/// Returns [`AppError::TemplateRender`] if Askama fails to render the template.
pub fn render_template(template: &impl Template) -> Result<Response, AppError> {
    render_template_with_status(StatusCode::OK, template)
}

/// Home page template rendered from `templates/index.html`.
#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexTemplate<'a> {
    pub nav: &'a NavConfig,
    pub stats: &'a [Stat],
    pub experiences: &'a [TimelineEntry],
    pub projects: &'a [ProjectCard],
    pub tech_marquee_rows: &'a [TechMarqueeRow],
    pub certifications: &'a [Certification],
    pub education: &'a TimelineEntry,
    pub contact: &'a ContactFormView,
}

/// Shared slideshow detail template rendered from `templates/project_detail.html`.
#[derive(Template)]
#[template(path = "project_detail.html")]
pub struct ProjectDetailTemplate<'a> {
    pub nav: &'a NavConfig,
    pub project: &'a ProjectDetail,
}

/// Categorized tech stack page template rendered from `templates/tech_stack.html`.
#[derive(Template)]
#[template(path = "tech_stack.html")]
pub struct TechStackTemplate<'a> {
    pub nav: &'a NavConfig,
    pub categories: &'a [TechCategory],
}
