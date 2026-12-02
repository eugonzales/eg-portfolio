use axum::{extract::Path, http::StatusCode};

use crate::{
    data::{
        CERTIFICATIONS, DETAIL_NAV, EDUCATION, EXPERIENCES, HOME_NAV, PROJECTS, STATS,
        TECH_CATEGORIES, TECH_MARQUEE_ROWS, TECH_STACK_NAV, find_project_detail,
    },
    templates::{HtmlTemplate, IndexTemplate, ProjectDetailTemplate, TechStackTemplate},
};

/// Serves the portfolio home page (`/`).
pub async fn home() -> HtmlTemplate<IndexTemplate> {
    HtmlTemplate(IndexTemplate {
        nav: &HOME_NAV,
        stats: STATS,
        experiences: EXPERIENCES,
        projects: PROJECTS,
        tech_marquee_rows: TECH_MARQUEE_ROWS,
        certifications: CERTIFICATIONS,
        education: &EDUCATION,
    })
}

/// Serves a project slideshow page (`/projects/{slug}`) or returns `404 Not Found`.
pub async fn project_detail(
    Path(slug): Path<String>,
) -> Result<HtmlTemplate<ProjectDetailTemplate>, StatusCode> {
    let project = find_project_detail(&slug).ok_or(StatusCode::NOT_FOUND)?;
    Ok(HtmlTemplate(ProjectDetailTemplate {
        nav: &DETAIL_NAV,
        project,
    }))
}

/// Serves the categorized full tech stack page (`/tech-stack`).
pub async fn tech_stack() -> HtmlTemplate<TechStackTemplate> {
    HtmlTemplate(TechStackTemplate {
        nav: &TECH_STACK_NAV,
        categories: TECH_CATEGORIES,
    })
}
